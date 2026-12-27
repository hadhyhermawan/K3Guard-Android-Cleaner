use regex::Regex;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
#[cfg(not(test))]
use std::time::Duration;
#[cfg(not(test))]
use tokio::{process::Command, time::timeout};

type R<T> = Result<T, String>;
pub const FOCUS: [&str; 8] = [
    "com.miui.player",
    "com.miui.android.fashiongallery",
    "com.miui.analytics.go",
    "com.facebook.services",
    "com.facebook.appmanager",
    "com.facebook.system",
    "com.xiaomi.midrop",
    "com.miui.theme.lite",
];
#[derive(Clone, PartialEq)]
pub struct Phone {
    pub serial: String,
    pub(super) transport: String,
}
#[derive(Serialize, Debug, Clone)]
pub struct App {
    pub id: String,
    pub version: String,
    pub system: bool,
    pub disabled: bool,
    pub shared: bool,
    pub role: String,
    pub pss: Option<u64>,
    pub processes: usize,
    pub focus: bool,
    pub protected: bool,
    pub initial: Option<u8>,
    pub notification: &'static str,
    pub reason: &'static str,
    pub impact: &'static str,
    pub eligible: bool,
}
#[derive(Serialize, Debug, Clone)]
pub struct Snapshot {
    pub model: String,
    pub code: String,
    pub os: String,
    pub api: String,
    pub patch: String,
    pub dns: String,
    pub total: u64,
    pub available: u64,
    pub apps: Vec<App>,
    pub system: usize,
    pub disabled: usize,
    pub seen: usize,
    pub selected: Option<u64>,
    pub pss_ok: bool,
    pub ms: i64,
}
pub fn devices(s: &str) -> R<Phone> {
    let mut rows = s.lines().filter(|l| {
        !l.trim().is_empty() && !l.starts_with("List of devices") && !l.starts_with('*')
    });
    let d = rows
        .next()
        .ok_or("Hubungkan HP melalui kabel data USB dan aktifkan Debugging USB.")?;
    if rows.next().is_some() {
        return Err("Ada beberapa perangkat ADB. Sisakan satu HP melalui USB.".into());
    }
    let mut words = d.split_whitespace();
    let serial = words
        .next()
        .ok_or("Identitas perangkat tidak tersedia.")?
        .to_string();
    match words.next() {
        Some("unauthorized") => {
            return Err("Buka kunci HP dan setujui dialog Izinkan debugging USB di HP.".into())
        }
        Some("offline") => return Err("HP offline. Sambungkan ulang kabel data.".into()),
        Some("device") => (),
        _ => return Err("Perangkat belum siap. Periksa izin USB.".into()),
    }
    if !d.split_whitespace().any(|p| p.starts_with("usb:")) {
        return Err("Gunakan kabel USB langsung. ADB nirkabel tidak didukung.".into());
    }
    let tr = d
        .split_whitespace()
        .find_map(|s| s.strip_prefix("transport_id:"))
        .filter(|s| s.parse::<u32>().is_ok())
        .ok_or("Identitas koneksi USB tidak tersedia.")?;
    Ok(Phone {
        serial,
        transport: tr.to_string(),
    })
}
// Unit tests cannot spawn ADB. Validate transport and the bounded inbox query in memory.
#[cfg(test)]
pub(super) static READS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
#[cfg(test)]
async fn adb(args: &[&str], _: u64) -> R<String> {
    match args {
        ["devices", "-l"] => Ok("EXAMPLE device usb:2 transport_id:4".into()),
        ["-t", "4", "shell", cmd] if *cmd == INFO => {
            Ok("23028RN4DG\n0\nRedmi A2\n13\n33\nsample\noff\n".into())
        }
        ["-t", "4", "shell", cmd]
            if cmd.contains("content query --uri content://sms/inbox --user 0") =>
        {
            assert!(cmd.contains("type=1 AND date>=") && cmd.contains(" AND date<="));
            assert!(!cmd.contains("address"));
            READS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if cmd.contains("--projection _id ") {
                Ok("Row: 0 _id=4\nRow: 1 _id=8\n".into())
            } else if cmd.contains("AND _id=4\"") {
                Ok("Row: 0 body=Kode OTP contoh 000000\nRow: 1 body=pesan berikut".into())
            } else if cmd.contains("AND _id=8\"") {
                Ok("Row: 0 body=s.l.o.t bonus".into())
            } else {
                Err("Unexpected message query".into())
            }
        }
        _ => Err("Unexpected mock ADB command".into()),
    }
}
#[cfg(not(test))]
async fn adb(args: &[&str], duration: u64) -> R<String> {
    let path = std::env::var_os("CLEANER_ADB").ok_or("Lokasi ADB belum disetel.")?;
    let proc = Command::new(path)
        .env_remove("LD_LIBRARY_PATH")
        .args(args)
        .kill_on_drop(true)
        .output();
    let out = timeout(Duration::from_secs(duration), proc)
        .await
        .map_err(|_| "Waktu baca ADB habis. Periksa sambungan USB.")?
        .map_err(|_| "ADB belum tersedia di komputer ini.")?;
    if !out.status.success() {
        return Err("ADB tidak dapat membaca perangkat. Periksa sambungan dan izin di HP.".into());
    }
    Ok(String::from_utf8_lossy(&out.stdout).replace('\r', ""))
}
pub async fn device() -> R<Phone> {
    devices(&adb(&["devices", "-l"], 6).await?)
}
// No caller-supplied shell arguments. Use the transport identifier, never a USB serial on the command line.
impl Phone {
    pub async fn info(&self) -> R<String> {
        self.read(INFO, 8).await
    }
    pub(super) async fn read(&self, cmd: &str, secs: u64) -> R<String> {
        adb(&["-t", &self.transport, "shell", cmd], secs).await
    }
}
const INFO:&str="getprop ro.product.model; am get-current-user; getprop ro.product.marketname; getprop ro.build.version.release; getprop ro.build.version.sdk; getprop ro.build.version.security_patch; settings get global private_dns_mode";
const PACK:&str="echo ====ALL; pm list packages -U --show-versioncode --user 0; echo ====SYSTEM; pm list packages -s --user 0; echo ====DISABLED; pm list packages -d --user 0; echo ====HOME; cmd role get-role-holders --user 0 android.app.role.HOME; echo ====DIAL; cmd role get-role-holders --user 0 android.app.role.DIALER; echo ====SMS; cmd role get-role-holders --user 0 android.app.role.SMS; echo ====IME; settings --user 0 get secure default_input_method | cut -d/ -f1";
const RAM:&str="grep -E '^(MemTotal|MemAvailable):' /proc/meminfo; dumpsys meminfo | sed -n '/^Total PSS by process:/,/^Total PSS by OOM/p'";
pub fn validate(info: &str) -> R<()> {
    let mut f = info.lines();
    if f.next() != Some("23028RN4DG") || f.next() != Some("0") {
        return Err(
            "Pilot khusus Redmi A2 23028RN4DG, pengguna utama 0. Ponsel lain tidak dipindai."
                .into(),
        );
    }
    Ok(())
}
fn pss_by_package(text: &str) -> Option<HashMap<String, (u64, usize)>> {
    let (_, s) = text.split_once("Total PSS by process:")?;
    let (s, _) = s.split_once("Total PSS by OOM")?;
    let pattern =
        Regex::new(r"(?m)^[ \t]*([0-9,]+)K:\s+([^\s:]+)(?::[^\s]*)?\s+\(pid (\d+)").ok()?;
    let mut pids = HashSet::new();
    let mut map: HashMap<String, (u64, usize)> = HashMap::new();
    for m in pattern.captures_iter(s) {
        if !pids.insert(m[3].to_string()) {
            continue;
        }
        let n = m[1].replace(',', "").parse::<u64>().ok()?;
        let e = map.entry(m[2].to_owned()).or_insert((0, 0));
        e.0 = e.0.checked_add(n)?;
        e.1 += 1;
    }
    if map.is_empty() {
        None
    } else {
        Some(map)
    }
}
pub(super) fn parse(info: &str, pack: &str, ram: &str) -> R<Snapshot> {
    validate(info)?;
    let props: Vec<_> = info.lines().collect();
    if props.len() < 7 {
        return Err("Profil Android belum lengkap.".into());
    }
    let mut data = HashMap::new();
    for block in pack.split("====").skip(1) {
        if let Some((s, v)) = block.split_once('\n') {
            data.insert(s, v.trim());
        }
    }
    let subset = |label: &str| -> R<HashSet<&str>> {
        Ok(data
            .get(label)
            .ok_or("Daftar paket belum lengkap.")?
            .lines()
            .filter_map(|s| s.strip_prefix("package:"))
            .collect())
    };
    if ["ALL", "SYSTEM", "DISABLED"].iter().any(|key| {
        data.get(key)
            .is_some_and(|s| s.lines().any(|line| !line.starts_with("package:")))
    }) {
        return Err("Daftar paket tidak terbaca utuh.".into());
    }
    let system = subset("SYSTEM")?;
    let disabled = subset("DISABLED")?;
    let mut list = Vec::new();
    let mut uid_count = HashMap::new();
    let mut ids = HashSet::new();
    for line in data.get("ALL").ok_or("Inventaris tidak tersedia.")?.lines() {
        let Some(pkg) = line.strip_prefix("package:") else {
            continue;
        };
        let mut fields = pkg.split_whitespace();
        let id = fields.next().ok_or("ID paket kosong.")?;
        let mut version = "";
        let mut uid = "";
        for f in fields {
            if let Some(v) = f.strip_prefix("versionCode:") {
                version = v
            }
            if let Some(u) = f.strip_prefix("uid:") {
                uid = u
            }
        }
        if !ids.insert(id) || uid.is_empty() {
            return Err("Inventaris paket tidak konsisten. Pindai ulang.".into());
        }
        *uid_count.entry(uid).or_insert(0) += 1;
        list.push((id, version, uid));
    }
    if system.is_empty() || !system.is_subset(&ids) || !disabled.is_subset(&ids) {
        return Err("Daftar paket berubah saat pemindaian. Coba lagi.".into());
    }
    let mem = |id: &str| -> R<u64> {
        ram.lines()
            .find_map(|s| s.strip_prefix(id))
            .and_then(|s| s.split_whitespace().next()?.parse().ok())
            .ok_or_else(|| "Data RAM tidak terbaca.".to_string())
    };
    let total = mem("MemTotal:")?;
    let available = mem("MemAvailable:")?;
    if total == 0 || available > total {
        return Err("Data RAM tidak valid.".into());
    }
    let pss_map = pss_by_package(ram);
    let pss_ok = pss_map.is_some();
    let pss_map = pss_map.unwrap_or_default();
    let mut seen = 0;
    let mut sum = 0u64;
    let mut apps = Vec::new();
    for (id, version, uid) in list {
        let shared = uid_count[uid] > 1;
        let role = [
            ("HOME", "Layar utama"),
            ("DIAL", "Telepon"),
            ("SMS", "SMS utama"),
            ("IME", "Keyboard"),
        ]
        .into_iter()
        .find_map(|(k, r)| {
            if data.get(k).is_some_and(|v| v.lines().any(|s| s == id)) {
                Some(r)
            } else {
                None
            }
        })
        .unwrap_or("");
        let focus = FOCUS.contains(&id);
        let protected =
            shared || !role.is_empty() || id.contains("overlay") || (!focus && system.contains(id));
        let pss = if shared {
            None
        } else {
            pss_map.get(id).map(|a| a.0)
        };
        if focus {
            if let Some(q) = pss {
                seen += 1;
                sum = sum.checked_add(q).ok_or("Data PSS tidak valid.")?;
            }
        }
        apps.push(App {
            id: id.to_owned(),
            version: version.to_owned(),
            system: system.contains(id),
            disabled: disabled.contains(id),
            shared,
            role: role.into(),
            focus,
            protected,
            initial: None,
            notification: "unknown",
            reason: "",
            impact: "",
            eligible: false,
            pss,
            processes: pss_map.get(id).map(|s| s.1).unwrap_or_default(),
        });
    }
    for app in &mut apps {
        crate::policy::evaluate(app, &data, props[3] == "13" && props[4] == "33");
    }
    apps.sort_by(|a, b| a.id.cmp(&b.id));
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;
    Ok(Snapshot {
        model: props[2].to_string(),
        code: props[0].into(),
        os: props[3].into(),
        api: props[4].into(),
        patch: props[5].into(),
        dns: match props[6] {
            "hostname" | "off" | "opportunistic" => props[6].to_owned(),
            _ => "unknown".into(),
        },
        total,
        available,
        system: system.len(),
        disabled: disabled.len(),
        apps,
        seen,
        selected: (seen > 0).then_some(sum),
        pss_ok,
        ms,
    })
}
// Only constant catalogue identifiers enter the shell. No names supplied by the UI.
const GUARDS: &str = r#"echo ====ACCESS
settings --user 0 get secure enabled_accessibility_services && echo END
echo ====ADMINS
dumpsys device_policy | sed -n '/Enabled Device Admins (User 0,/,/mPasswordOwner=/p' | grep -E 'Enabled Device Admins|/|mPasswordOwner=' | sed 's/mPasswordOwner=.*/END/'"#;
pub(super) async fn inventory(d: &Phone) -> R<String> {
    let mut cmd = format!("{PACK}\n{GUARDS}\n");
    for name in FOCUS {
        cmd.push_str(&format!(r#"echo ====pkg.{name}
dumpsys package {name} | grep -E '^[ ]*Package \[|^    versionCode=|^    User [0-9]+: .*enabled=|android.permission.POST_NOTIFICATIONS: granted='
"#));
    }
    d.read(&cmd, 22).await
}
pub async fn scan() -> R<(Phone, Snapshot)> {
    let d = device().await?;
    let info = d.read(INFO, 8).await?;
    validate(&info)?;
    let packs = inventory(&d).await?;
    let ram = d.read(RAM, 32).await?;
    if device().await? != d || d.read(INFO, 8).await? != info {
        return Err("Sambungan atau profil HP berubah. Hasil dibatalkan.".into());
    }
    Ok((d, parse(&info, &packs, &ram)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    const USB: &str = "TESTONLY device usb:3-1 product:fixture transport_id:8";
    const PROFILE: &str = "23028RN4DG\n0\nRedmi A2\n13\n33\n2025-01-01\noff\n";
    const PACKAGES: &str = "====ALL
package:com.miui.player versionCode:1 uid:101
package:org.example.home versionCode:2 uid:102
package:org.example.sharedA uid:103
package:org.example.sharedB uid:103
package:org.example.overlay uid:104
====SYSTEM
package:com.miui.player
package:org.example.home
====DISABLED
package:org.example.sharedB
====HOME
org.example.home
====IME
org.example.sharedA
";
    const MEMORY: &str = "MemTotal: 1000000 kB
MemAvailable: 550000 kB
Total PSS by process:
     1,024K: com.miui.player (pid 20 / activities)
     1,024K: com.miui.player (pid 20)
        20K: com.miui.player:audio (pid 21)
       110K: org.example.sharedA (pid 50)
Total PSS by OOM adjustment:
  99K: com.miui.player (pid 60)";
    #[test]
    fn only_single_authorized_usb() {
        let d = devices(&format!("List of devices attached\n{USB}\n")).unwrap();
        assert_eq!(d.transport, "8");
        for s in [
            "List of devices attached\n",
            "TESTONLY unauthorized usb:1",
            "TESTONLY offline usb:1",
            "TESTONLY device transport_id:2",
            "TESTONLY device usb:1 transport_id:bad",
            &format!("{USB}\n{USB}"),
        ] {
            let msg = devices(s).err().unwrap();
            assert!(!msg.contains("TESTONLY"));
        }
    }
    #[test]
    fn reject_wrong_model_user_or_partial_profile() {
        for s in ["", "23028RN4DG\n0\n", "other\n0\n", "23028RN4DG\n10\n"] {
            assert!(parse(s, PACKAGES, MEMORY).is_err());
        }
    }
    #[test]
    fn aggregate_processes_without_duplicate_or_shared_charge() {
        let s = parse(PROFILE, PACKAGES, MEMORY).unwrap();
        assert_eq!((s.apps.len(), s.system, s.disabled), (5, 2, 1));
        assert_eq!((s.selected, s.seen, s.pss_ok), (Some(1044), 1, true));
        assert_eq!(s.apps[0].processes, 2);
        assert_eq!((s.available, s.total), (550000, 1000000));
        assert_eq!(s.dns, "off");
        assert_eq!(s.apps[1].role, "Layar utama");
        assert!(s.apps.iter().skip(1).all(|a| a.protected));
        assert!(s.apps.iter().filter(|a| a.shared).all(|a| a.pss.is_none()));
    }
    #[test]
    fn missing_pss_is_not_zero() {
        let s = parse(
            PROFILE,
            PACKAGES,
            MEMORY.split("Total PSS by OOM").next().unwrap(),
        )
        .unwrap();
        assert_eq!((s.pss_ok, s.selected, s.seen), (false, None, 0));
    }
    #[test]
    fn reject_inconsistent_inventory() {
        for p in [
            PACKAGES.replace("====DISABLED", "====MISSING"),
            PACKAGES.replace("package:org.example.sharedB\n", "package:unknown\n"),
            PACKAGES.replace("uid:101", ""),
            PACKAGES.replace("package:org.example.sharedB\n", "Error: access denied\n"),
            PACKAGES.replace("org.example.sharedA", "org.example.sharedB"),
        ] {
            assert!(parse(PROFILE, &p, MEMORY).is_err());
        }
    }
    #[test]
    fn reject_bad_memory_readings() {
        assert!(parse(PROFILE, PACKAGES, "").is_err());
        assert!(parse(PROFILE, PACKAGES, &MEMORY.replace("550000", "2000000")).is_err());
    }
    #[test]
    fn commands_are_read_only_and_no_message_content() {
        for cmd in [INFO, PACK, RAM] {
            for part in cmd.split(';').flat_map(|s| s.split(" | ")) {
                let part = part.trim();
                assert!([
                    "getprop ",
                    "am get-current-user",
                    "settings get ",
                    "settings --user 0 get ",
                    "echo ====",
                    "pm list packages ",
                    "cmd role get-role-holders ",
                    "cut ",
                    "grep ",
                    "dumpsys meminfo",
                    "sed -n "
                ]
                .iter()
                .any(|prefix| part.starts_with(prefix)));
            }
            assert!(!cmd.contains("content://"));
        }
    }
}
