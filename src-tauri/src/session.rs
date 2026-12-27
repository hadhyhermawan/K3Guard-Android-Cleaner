use crate::{
    phone::{self, Phone, Snapshot},
    policy, report, sms, Permit,
};
use serde::Serialize;
use std::{
    sync::{
        atomic::{AtomicU64, Ordering},
        Mutex,
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio::time::timeout;
type R<T> = Result<T, String>;
static SESSION: Mutex<Option<Session>> = Mutex::new(None);
static NEXT: AtomicU64 = AtomicU64::new(1);
const EXPIRED: &str = "Permintaan kedaluwarsa atau sudah dipakai. Tinjau kembali.";
const RESET: &str = "Sambungan atau pemindaian berubah. Pindai ulang.";
pub struct Window {
    pub start: u64,
    pub end: u64,
}
enum Purpose {
    Simulate(String),
    Sms(Window),
}
struct Ticket {
    id: u64,
    issued: Instant,
    purpose: Purpose,
}
fn consume(slot: &mut Option<Ticket>, id: u64, accepted: bool) -> R<Option<Purpose>> {
    if slot.as_ref().map(|t| t.id) != Some(id) {
        return Err(EXPIRED.into());
    }
    let t = slot.take().ok_or(EXPIRED)?;
    if !accepted {
        return Ok(None);
    }
    if t.issued.elapsed() >= Duration::from_secs(90) {
        return Err(EXPIRED.into());
    }
    Ok(Some(t.purpose))
}
struct Session {
    phone: Phone,
    snapshot: Snapshot,
    key: Option<String>,
    marks: Marks,
    ticket: Option<Ticket>,
    samples: report::Batches,
}
#[derive(Clone, Default, Serialize)]
pub struct Marks {
    pub keep: Vec<String>,
    pub suggested: Vec<String>,
    pub incidents: Vec<(String, bool, i64)>,
}
pub async fn marks(db: &mut sqlx::PgConnection, key: &str) -> Result<Marks, &'static str> {
    let mut out = Marks::default();
    for (name,suggestion) in sqlx::query_as::<_,(String,bool)>("SELECT package_id,suggested FROM cleaner.essentials WHERE device_key=$1 ORDER BY package_id").bind(key).fetch_all(&mut *db).await.map_err(|_|"Pilihan pemilik tidak terbaca")?{
        if suggestion {out.suggested.push(name)} else {out.keep.push(name)}
    }
    out.incidents=sqlx::query_as("SELECT location,confirmed,count(*) FROM cleaner.disturbances WHERE device_key=$1 AND day=current_date GROUP BY location,confirmed ORDER BY location,confirmed")
        .bind(key).fetch_all(&mut *db).await.map_err(|_|"Catatan gangguan tidak terbaca")?;
    Ok(out)
}
fn access<T>(action: impl FnOnce(&mut Session) -> R<T>) -> R<T> {
    let mut guard = SESSION.lock().map_err(|_| RESET)?;
    action(guard.as_mut().ok_or(RESET)?)
}
pub fn reset() {
    if let Ok(mut active) = SESSION.lock() {
        *active = None
    }
}
pub fn same(d: &Phone) -> R<()> {
    let mut guard = SESSION.lock().map_err(|_| RESET)?;
    if guard.as_ref().is_some_and(|s| s.phone != *d) {
        *guard = None;
        return Err(RESET.into());
    }
    Ok(())
}
pub fn register(
    phone: Phone,
    snapshot: &Snapshot,
    h: &crate::History,
    sample: Option<u8>,
) -> R<()> {
    let mut guard = SESSION.lock().map_err(|_| RESET)?;
    let mut samples = guard
        .take()
        .filter(|s| s.phone == phone)
        .map(|s| s.samples)
        .unwrap_or_default();
    samples.record(snapshot, sample);
    *guard = Some(Session {
        phone,
        snapshot: snapshot.clone(),
        key: h.key.clone(),
        marks: h.marks.clone(),
        ticket: None,
        samples,
    });
    Ok(())
}
async fn verify() -> R<Phone> {
    let d = phone::device().await?;
    let info = d.info().await?;
    phone::validate(&info)?;
    access(|s| {
        if s.phone == d
            && info.lines().nth(3) == Some(s.snapshot.os.as_str())
            && info.lines().nth(4) == Some(s.snapshot.api.as_str())
            && info.lines().nth(5) == Some(s.snapshot.patch.as_str())
        {
            Ok(())
        } else {
            Err(RESET.into())
        }
    })?;
    Ok(d)
}
async fn verified() -> R<Phone> {
    let result = verify().await;
    if result.is_err() {
        reset()
    }
    result
}
fn id(s: &Session, scan: i64) -> R<&str> {
    if s.snapshot.ms != scan {
        return Err(RESET.into());
    }
    s.key
        .as_deref()
        .ok_or("Riwayat lokal tidak tersedia. Pindai ulang setelah PostgreSQL aktif.".into())
}
#[tauri::command]
pub async fn annotate(scan: i64, kind: String, value: String, confirmed: bool) -> R<Marks> {
    let _one = Permit::take()?;
    verified().await?;
    let key = access(|s| {
        s.ticket = None;
        if kind == "incident" {
            if !["lock", "notification", "browser", "inside", "unknown"].contains(&value.as_str())
                || (value == "unknown" && confirmed)
            {
                return Err("Lokasi tidak valid.".into());
            }
        } else if !["keep", "suggested", "clear"].contains(&kind.as_str())
            || !s.snapshot.apps.iter().any(|a| a.id == value)
        {
            return Err("Pilihan tidak valid.".into());
        }
        Ok(id(s, scan)?.to_owned())
    })?;
    let mut db = crate::database().await?;
    let write=match kind.as_str(){
        "incident"=>sqlx::query("INSERT INTO cleaner.disturbances(device_key,location,confirmed) VALUES($1,$2,$3)").bind(&key).bind(&value).bind(confirmed),
        "clear"=>sqlx::query("DELETE FROM cleaner.essentials WHERE device_key=$1 AND package_id=$2").bind(&key).bind(&value),
        _=>sqlx::query("INSERT INTO cleaner.essentials (device_key,package_id,suggested) VALUES($1,$2,$3) ON CONFLICT(device_key,package_id) DO UPDATE SET suggested=excluded.suggested").bind(&key).bind(&value).bind(kind=="suggested")
    };
    write
        .execute(&mut db)
        .await
        .map_err(|_| "Catatan lokal gagal disimpan.")?;
    let refreshed = marks(&mut db, &key).await?;
    access(|s| {
        id(s, scan)?;
        s.marks = refreshed.clone();
        Ok(refreshed)
    })
}
#[derive(Serialize)]
pub struct Prompt {
    ticket: u64,
    start: u64,
    end: u64,
}
#[tauri::command]
pub async fn prepare(scan: i64, package: Option<String>, unused: bool, days: u8) -> R<Prompt> {
    let _one = Permit::take()?;
    verified().await?;
    access(|s| {
        s.ticket = None;
        if scan != s.snapshot.ms {
            return Err(RESET.into());
        }
        let end = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| "Periksa jam laptop.")?
            .as_millis() as u64;
        let mut start = end;
        let purpose = match package {
            Some(app) if days == 0 => {
                id(s, scan)?;
                policy::candidate(&s.snapshot, &app, &s.marks.keep, unused)?;
                Purpose::Simulate(app)
            }
            None if matches!(days, 1 | 7 | 30) => {
                start = end.saturating_sub(days as u64 * 86400000);
                Purpose::Sms(Window { start, end })
            }
            _ => return Err("Pilihan tidak didukung.".into()),
        };
        let ticket = NEXT.fetch_add(1, Ordering::Relaxed);
        s.ticket = Some(Ticket {
            id: ticket,
            issued: Instant::now(),
            purpose,
        });
        Ok(Prompt { ticket, start, end })
    })
}
#[derive(Serialize)]
#[serde(tag = "kind", content = "data")]
pub enum Outcome {
    Cancelled,
    Simulation(String),
    Counts(sms::Summary),
}
#[tauri::command]
pub async fn decide(ticket: u64, accept: bool) -> R<Outcome> {
    let _one = Permit::take()?;
    let Some(purpose) = access(|s| consume(&mut s.ticket, ticket, accept))? else {
        return Ok(Outcome::Cancelled);
    };
    let d = verified().await?;
    let result = match purpose {
        Purpose::Sms(window) => {
            let summary = timeout(Duration::from_secs(90), sms::inbox(&d, window))
                .await
                .map_err(|_| "Batas waktu terlewati. Coba rentang yang lebih pendek.")??;
            Outcome::Counts(summary)
        }
        Purpose::Simulate(name) => {
            let key = access(|s| Ok(id(s, s.snapshot.ms)?.to_owned()))?;
            let mut db = crate::database().await?;
            let current = marks(&mut db, &key).await?;
            drop(db);
            let packs = phone::inventory(&d).await?;
            let mem = d
                .read("grep -E '^(MemTotal|MemAvailable):' /proc/meminfo", 5)
                .await?;
            let fresh = phone::parse(&d.info().await?, &packs, &mem)?;
            let message = access(|s| {
                policy::candidate(&s.snapshot, &name, &s.marks.keep, true)?;
                policy::simulate(&s.snapshot, &fresh, &name, &current.keep)
            })?;
            Outcome::Simulation(message)
        }
    };
    verified().await?;
    Ok(result)
}
#[tauri::command]
pub async fn ram_report(scan: i64, package: String, export: bool) -> R<report::Report> {
    let _one = Permit::take()?;
    verified().await?;
    let mut report = access(|s| {
        if s.snapshot.ms != scan {
            return Err(RESET.into());
        }
        s.samples.report(&s.snapshot, &package)
    })?;
    if export {
        report.save()?
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_one_explicit_confirmation() {
        let make = |age| {
            Some(Ticket {
                id: 1,
                issued: Instant::now() - Duration::from_secs(age),
                purpose: Purpose::Sms(Window { start: 1, end: 2 }),
            })
        };
        let mut allowed = make(0);
        assert!(consume(&mut allowed, 1, true).unwrap().is_some());
        assert!(consume(&mut allowed, 1, true).is_err());
        let mut expired = make(100);
        assert!(consume(&mut expired, 1, true).is_err());
        let mut denied = make(0);
        assert!(consume(&mut denied, 1, false).unwrap().is_none());
        assert!(consume(&mut denied, 1, true).is_err());
    }

    #[tokio::test]
    async fn u08_sms_denied_never_queries_inbox_and_one_approval_is_single_use() {
        let s = policy::example().unwrap();
        let d = phone::device().await.unwrap();
        register(d, &s, &crate::History::default(), None).unwrap();
        assert!(prepare(s.ms, None, false, 99).await.is_err());
        let ticket = prepare(s.ms, None, false, 7).await.unwrap().ticket;
        assert!(matches!(
            decide(ticket, false).await,
            Ok(Outcome::Cancelled)
        ));
        assert!(decide(ticket, true).await.is_err());
        assert_eq!(phone::READS.load(Ordering::SeqCst), 0);
        let old = prepare(s.ms, None, false, 1).await.unwrap().ticket;
        let new = prepare(s.ms, None, false, 30).await.unwrap().ticket;
        assert!(decide(old, true).await.is_err());
        let changed = phone::devices("DIFFERENT device usb:1 transport_id:10").unwrap();
        assert!(same(&changed).is_err());
        assert!(decide(new, true).await.is_err());
        assert_eq!(phone::READS.load(Ordering::SeqCst), 0);
        register(
            phone::device().await.unwrap(),
            &s,
            &crate::History::default(),
            None,
        )
        .unwrap();
        let accepted = prepare(s.ms, None, false, 1).await.unwrap().ticket;
        let result = decide(accepted, true).await.unwrap();
        let json = serde_json::to_value(result).unwrap();
        assert_eq!(json["data"]["total"], 2);
        assert_eq!(json["data"]["protected"], 1);
        assert_eq!(json["data"]["strong"], 1);
        assert!(decide(accepted, true).await.is_err());
        assert_eq!(phone::READS.load(Ordering::SeqCst), 3);
        let busy = Permit::take().unwrap();
        assert!(prepare(s.ms, None, false, 7).await.is_err());
        drop(busy);
        reset();
    }
}
