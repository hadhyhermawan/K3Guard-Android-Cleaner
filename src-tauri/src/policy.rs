// K3G-ACN-001 §2, §7. Local catalogue v2 for Redmi A2, Android 13.
// An allowlist here means eligible for a paper simulation only.
use crate::phone::{App, Snapshot, FOCUS};
use std::collections::HashMap;
type Sections<'a> = HashMap<&'a str, &'a str>;

fn details(app: &mut App, text: &str) {
    let mut lines = text.lines().map(str::trim);
    if !lines
        .next()
        .is_some_and(|l| l.starts_with(&format!("Package [{}]", app.id)))
    {
        return;
    }
    let mut matched = false;
    let mut primary = false;
    for l in lines {
        if l.starts_with("Package [") {
            break;
        }
        if let Some(rest) = l.strip_prefix("versionCode=") {
            matched = rest.split_whitespace().next() == Some(app.version.as_str())
                && !app.version.is_empty();
        }
        if l.starts_with("User ") {
            if primary {
                break;
            }
            primary = l.starts_with("User 0:");
            let has = |v: &str| l.split_whitespace().any(|t| t == v);
            if primary
                && matched
                && has("installed=true")
                && has("hidden=false")
                && has("suspended=false")
            {
                app.initial = l
                    .split_whitespace()
                    .find_map(|s| s.strip_prefix("enabled=")?.parse::<u8>().ok());
            }
        }
        if primary && l.starts_with("android.permission.POST_NOTIFICATIONS:") {
            app.notification = if l.contains("SYSTEM_FIXED") || l.contains("POLICY_FIXED") {
                "fixed"
            } else if l.contains("granted=true") {
                "allowed"
            } else if l.contains("granted=false") {
                "denied"
            } else {
                "unknown"
            };
        }
    }
}
fn critical(id: &str) -> bool {
    [
        "launcher",
        "dialer",
        "telecom",
        "telephony",
        "emergency",
        "systemui",
        "permissioncontroller",
        "packageinstaller",
        "webview",
        "camera",
        "deskclock",
        "alarm",
        "keyboard",
        "inputmethod",
        "accessibility",
        "devicepolicy",
        "network",
        "cellbroadcast",
        "com.android.phone",
        "com.android.stk",
        "com.android.sim",
        "com.google.android.gms",
        "com.android.vending",
        "messaging",
        "com.android.mms",
        "overlay",
    ]
    .iter()
    .any(|s| id.contains(s))
}
pub fn evaluate(a: &mut App, blocks: &Sections, supported: bool) {
    a.eligible = false;
    let id = a.id.as_str();
    let access = blocks.get("ACCESS").copied().unwrap_or("");
    let admins = blocks.get("ADMINS").copied().unwrap_or("");
    let owner_app = !a.system
        || matches!(
            id,
            "com.whatsapp"
                | "com.whatsapp.w4b"
                | "com.facebook.katana"
                | "com.facebook.lite"
                | "com.facebook.orca"
                | "com.grabtaxi.passenger"
                | "com.grabtaxi.driver2"
                | "com.gojek.app"
                | "com.gojek.driver"
                | "com.taxsee.driver"
                | "id.dana"
                | "ovo.id"
                | "com.shopee.id"
                | "com.gojek.gopay"
        );
    if owner_app
        || access.contains(&format!("{id}/"))
        || admins.contains(&format!("{id}/"))
        || critical(id)
    {
        a.protected = true;
    }
    let roles_ok = ["HOME", "SMS", "IME", "DIAL"].iter().all(|r| {
        blocks
            .get(r)
            .is_some_and(|v| v.lines().any(|x| x.contains('.') && !x.contains(' ')))
    });
    let verified = roles_ok
        && access.ends_with("END")
        && admins.contains("Enabled Device Admins (User 0,")
        && admins.ends_with("END");
    a.impact=match id {
        "com.miui.player"=>"Pemutaran musik lokal dan kontrol media bawaan bisa hilang. Tinjau kanal promosi terlebih dahulu.",
        "com.miui.android.fashiongallery"=>"Pergantian wallpaper dan rekomendasi layar kunci bisa berhenti.",
        "com.xiaomi.midrop"=>"Pengiriman atau penerimaan berkas melalui ShareMe bisa berhenti.",
        "com.miui.analytics.go"=>"Pelaporan diagnostik vendor bisa terganggu. Ketergantungan belum terverifikasi.",
        "com.facebook.services"|"com.facebook.system"|"com.facebook.appmanager"=>"Layanan latar dan pembaruan aplikasi Meta bisa terganggu. Ketergantungan belum terverifikasi.",
        "com.miui.theme.lite"=>"Tema dan tampilan bawaan bisa terpengaruh.",
        _=>"Dampak belum dapat dipastikan. Pertahankan keadaan saat ini.",
    };
    if let Some(text) = blocks.get(format!("pkg.{id}").as_str()) {
        details(a, text);
    }
    a.reason = if a.disabled {
        "Paket sudah nonaktif. Biarkan keadaan awal."
    } else if a.shared {
        "UID bersama. Dampak pada paket lain belum dapat dipisahkan."
    } else if owner_app {
        "Aplikasi pengguna atau layanan penting pilihan pemilik. Tetap dilindungi."
    } else if a.protected || !a.role.is_empty() {
        "Peran penting atau komponen sistem dilindungi."
    } else if !FOCUS.contains(&a.id.as_str()) || !a.system {
        "Paket di luar katalog pilot."
    } else if !supported || !verified {
        "Profil, peran, administrator atau aksesibilitas belum terverifikasi."
    } else if a.notification == "fixed" {
        "Izin notifikasi dikunci oleh sistem atau kebijakan. Periksa kanal promosi secara manual."
    } else if !matches!(a.initial, Some(0 | 1)) {
        "Keadaan awal paket belum dapat dipastikan."
    } else if !matches!(
        a.id.as_str(),
        "com.miui.player" | "com.miui.android.fashiongallery" | "com.xiaomi.midrop"
    ) {
        "Ketergantungan vendor perlu ditinjau."
    } else if a.notification == "unknown" {
        "Izin notifikasi tidak terbaca."
    } else {
        a.eligible = true;
        "Profil cocok dan status awal terbaca. Pastikan fitur ini memang tidak diperlukan."
    };
}
pub fn candidate<'a>(
    s: &'a Snapshot,
    id: &str,
    keep: &[String],
    unused: bool,
) -> Result<&'a App, String> {
    let a = s
        .apps
        .iter()
        .find(|a| a.id == id)
        .ok_or("Paket tidak ditemukan.")?;
    if keep.iter().any(|p| p == id) {
        return Err("Pilihan pemilik dilindungi.".into());
    }
    if !a.eligible
        || !a.focus
        || !FOCUS.contains(&id)
        || a.protected
        || a.disabled
        || a.shared
        || !a.role.is_empty()
        || !matches!(a.initial, Some(0 | 1))
        || a.notification == "fixed"
    {
        return Err(a.reason.into());
    }
    if !unused {
        return Err("Konfirmasikan bahwa fitur tidak dipakai.".into());
    }
    Ok(a)
}

// Fixed synthetic profile. This cannot accept real package identifiers or run ADB.
pub(super) fn example() -> Result<Snapshot, String> {
    crate::phone::parse(
        "23028RN4DG\n0\nRedmi A2\n13\n33\nsample\noff\n",
        "====ALL
package:com.xiaomi.midrop versionCode:1 uid:122
package:org.example.unknown versionCode:2 uid:123
package:com.whatsapp versionCode:3 uid:124
====SYSTEM
package:com.xiaomi.midrop
package:org.example.unknown
====DISABLED
====HOME
org.example.home
====DIAL
org.example.dialer
====SMS
org.example.sms
====IME
org.example.input
====ACCESS
END
====ADMINS
Enabled Device Admins (User 0, provisioningState: 0):
END
====pkg.com.xiaomi.midrop
Package [com.xiaomi.midrop] (test):
versionCode=1
User 0: installed=true hidden=false suspended=false enabled=0
android.permission.POST_NOTIFICATIONS: granted=false, flags=[]
",
        "MemTotal: 2048000 kB\nMemAvailable: 1100000 kB",
    )
}

pub fn simulate(
    before: &Snapshot,
    after: &Snapshot,
    name: &str,
    keep: &[String],
) -> Result<String, String> {
    let a = candidate(before, name, keep, true)?;
    let b = candidate(after, name, keep, true)?;
    if a.version != b.version
        || a.initial != b.initial
        || a.notification != b.notification
        || before.code != after.code
        || before.api != after.api
        || before.patch != after.patch
        || before.os != after.os
    {
        return Err("Profil atau paket berubah. Pindai ulang.".into());
    }
    let state = if a.initial == Some(0) {
        "status bawaan"
    } else {
        "aktif eksplisit"
    };
    Ok(format!("{} · versi {}. Dalam simulasi, paket menjadi nonaktif untuk pengguna 0. Pulihkan ke {state} lalu uji fungsi. HP tidak diubah.",a.id,a.version))
}

#[tauri::command]
pub fn demo_simulation() -> Result<String, String> {
    let sample = example()?;
    simulate(&sample, &sample, "com.xiaomi.midrop", &[])
}

#[cfg(test)]
mod tests {
    use super::*;
    const APP: &str = "com.xiaomi.midrop";
    #[test]
    fn u03_only_catalogued_unused_application() {
        let s = example().unwrap();
        assert!(candidate(&s, APP, &[], true).is_ok());
        for id in [
            "org.example.unknown",
            "com.whatsapp",
            "com.android.phone",
            "com.xiaomi.midrop;ignored",
        ] {
            assert!(candidate(&s, id, &[], true).is_err())
        }
        assert!(
            s.apps
                .iter()
                .find(|a| a.id == "com.whatsapp")
                .unwrap()
                .protected
        );
        assert!(candidate(&s, APP, &[], false).is_err());
        assert!(candidate(&s, APP, &[APP.into()], true).is_err());
        assert!(demo_simulation().unwrap().contains("status bawaan"));
    }
    #[test]
    fn u03_refuse_stale_or_protected_state() {
        let s = example().unwrap();
        for change in 0..9 {
            let mut next = s.clone();
            let a = next.apps.iter_mut().find(|a| a.id == APP).unwrap();
            match change {
                0 => a.version = "2".into(),
                1 => a.initial = Some(1),
                2 => a.notification = "fixed",
                3 => a.shared = true,
                4 => a.disabled = true,
                5 => a.protected = true,
                6 => a.role = "SMS utama".into(),
                7 => next.api = "34".into(),
                _ => a.initial = None,
            }
            assert!(simulate(&s, &next, APP, &[]).is_err());
        }
    }
    #[test]
    fn u03_locked_permissions_and_admin_roles() {
        let mut a = example()
            .unwrap()
            .apps
            .into_iter()
            .find(|a| a.id == APP)
            .unwrap();
        for guard in ["ACCESS", "ADMINS"] {
            let mut data = Sections::new();
            data.insert(guard, "com.xiaomi.midrop/.Service");
            a.protected = false;
            evaluate(&mut a, &data, true);
            assert!(a.protected && !a.eligible);
        }
        details(&mut a,"Package [com.xiaomi.midrop] (a):\nversionCode=1\nUser 0: installed=true hidden=false suspended=false enabled=0\nandroid.permission.POST_NOTIFICATIONS: granted=true, flags=[ SYSTEM_FIXED ]");
        assert_eq!(a.notification, "fixed");
    }
}
