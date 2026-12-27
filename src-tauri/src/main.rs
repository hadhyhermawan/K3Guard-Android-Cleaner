mod phone;
mod policy;
mod report;
mod session;
mod sms;
use hmac::{Hmac, KeyInit, Mac};
use phone::Snapshot;
use serde::Serialize;
use sqlx::{
    postgres::{PgConnectOptions, PgSslMode},
    Connection, PgConnection,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::{path::PathBuf, time::Duration};
use tokio::time::timeout;
static RUNNING: AtomicBool = AtomicBool::new(false);
struct Permit;
impl Permit {
    fn take() -> Result<Self, String> {
        if RUNNING.swap(true, Ordering::AcqRel) {
            return Err("Operasi lain sedang berjalan.".into());
        }
        Ok(Self)
    }
}
impl Drop for Permit {
    fn drop(&mut self) {
        RUNNING.store(false, Ordering::Release)
    }
}

#[derive(Serialize, Default)]
struct History {
    #[serde(skip)]
    key: Option<String>,
    marks: session::Marks,
    rows: Vec<serde_json::Value>,
    status: String,
}
#[derive(Serialize)]
struct ResultData {
    data: Snapshot,
    history: History,
}
async fn history(serial: &str, s: &Snapshot) -> Result<History, &'static str> {
    let path =
        PathBuf::from(std::env::var_os("CLEANER_BASE").ok_or("Lokasi aplikasi tidak tersedia")?);
    let key = tokio::process::Command::new("/usr/bin/python3")
        .env_remove("LD_LIBRARY_PATH")
        .arg(path.join("scripts/keyring.py"))
        .arg("--pipe")
        .kill_on_drop(true)
        .output()
        .await
        .map_err(|_| "Penyimpanan kunci tidak tersedia")?;
    if !key.status.success() || key.stdout.len() != 64 {
        return Err("Penyimpanan kunci terkunci");
    }
    let mut mac = Hmac::<sha2::Sha256>::new_from_slice(&key.stdout)
        .map_err(|_| "Pembuatan ID lokal gagal")?;
    mac.update(serial.as_bytes());
    let id = mac
        .finalize()
        .into_bytes()
        .iter()
        .map(|v| format!("{:02x}", v))
        .collect::<String>();
    let mut db = database().await?;
    let marks = session::marks(&mut db, &id).await?;
    let mut tx = db.begin().await.map_err(|_| "Transaksi lokal gagal")?;
    sqlx::query("INSERT INTO cleaner.scans(device_key,captured_at,model,android,packages,system_count,disabled,mem_kib,available_kib,selected_pss_kib,selected_count) VALUES ($1,to_timestamp($2::double precision/1000),$3,$4,$5,$6,$7,$8,$9,$10,$11)")
   .bind(&id).bind(s.ms as f64).bind(&s.model).bind(&s.os).bind(s.apps.len() as i32).bind(s.system as i32)
   .bind(s.disabled as i32).bind(s.total as i64).bind(s.available as i64).bind(s.selected.map(|x|x as i64)).bind(s.seen as i32)
   .execute(&mut *tx).await.map_err(|_|"Riwayat tidak tersimpan")?;
    let rows=sqlx::query_scalar::<_,serde_json::Value>("SELECT jsonb_build_object('ms',round(extract(epoch FROM captured_at)*1000),'available',available_kib,'total',mem_kib,'selected',selected_pss_kib,'seen',selected_count,'packages',packages,'system',system_count,'disabled',disabled) FROM cleaner.scans WHERE device_key=$1 ORDER BY captured_at DESC,id DESC LIMIT 100")
   .bind(&id).fetch_all(&mut *tx).await.map_err(|_|"Riwayat tidak dapat dibaca")?;
    tx.commit()
        .await
        .map_err(|_| "Penyimpanan belum terverifikasi")?;
    Ok(History {
        key: Some(id),
        marks,
        status: "ok".into(),
        rows,
    })
}
async fn database() -> Result<PgConnection, &'static str> {
    let host = std::env::var("PGHOST").map_err(|_| "Soket lokal tidak tersedia")?;
    let opt = PgConnectOptions::new()
        .socket(host)
        .port(55439)
        .username("k3clean_app")
        .database("k3cleaner")
        .ssl_mode(PgSslMode::Disable);
    PgConnection::connect_with(&opt)
        .await
        .map_err(|_| "PostgreSQL lokal offline")
}
#[tauri::command]
async fn inspect_phone(sample: Option<u8>) -> Result<ResultData, String> {
    let _permit = Permit::take()?;
    let (d, data) = phone::scan().await.inspect_err(|_| session::reset())?;
    session::same(&d)?;
    let history = timeout(Duration::from_secs(7), history(&d.serial, &data))
        .await
        .unwrap_or(Err("Penyimpanan lokal tidak merespons"))
        .unwrap_or_else(|status| History {
            status: status.into(),
            ..History::default()
        });
    session::register(d, &data, &history, sample)?;
    Ok(ResultData { data, history })
}
#[tauri::command]
async fn connection() -> Result<(), String> {
    if RUNNING.load(Ordering::Acquire) {
        return Ok(());
    }
    let d = phone::device().await.inspect_err(|_| session::reset())?;
    let info = d.info().await.inspect_err(|_| session::reset())?;
    phone::validate(&info).inspect_err(|_| session::reset())?;
    session::same(&d)
}
fn main() {
    if std::env::args().any(|s| s == "--diagnose") {
        match tauri::async_runtime::block_on(inspect_phone(None)) {
            Ok(v) => {
                let d = v.data;
                println!(
                    "eligible={} protected={} fixed={}",
                    d.apps.iter().filter(|a| a.eligible).count(),
                    d.apps.iter().filter(|a| a.protected).count(),
                    d.apps.iter().filter(|a| a.notification == "fixed").count()
                );
                println!("model={} android={} packages={} system={} disabled={} pss={} memory_kib={} available_kib={} selected={} history={} rows={}",d.model,d.os,d.apps.len(),d.system,d.disabled,d.pss_ok,d.total,d.available,d.seen,v.history.status,v.history.rows.len());
                if !d.pss_ok || v.history.status != "ok" {
                    std::process::exit(2)
                }
            }
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1)
            }
        }
        return;
    }
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            inspect_phone,
            connection,
            session::annotate,
            session::prepare,
            session::decide,
            session::ram_report,
            policy::demo_simulation,
            sms::demo_sms
        ])
        .run(tauri::generate_context!())
        .expect("Peluncuran Cleaner gagal");
}
