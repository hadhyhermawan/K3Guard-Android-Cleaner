// No sender, dates per message, text or links are returned from this module.
use crate::phone::Phone;
use serde::Serialize;
use std::collections::HashSet;

#[derive(Default, Serialize, PartialEq, Debug)]
pub struct Summary {
    protected: usize,
    strong: usize,
    ambiguous: usize,
    offers: usize,
    unknown: usize,
    specific: usize,
    payment: usize,
    inducement: usize,
    total: usize,
}

impl Summary {
    fn add(&mut self, message: &str) {
        let text = message.to_lowercase();
        // Strip URL words before scoring. Do not dereference them.
        let mut plain = String::new();
        for word in text.split_whitespace() {
            if word.contains("://") || word.starts_with("www.") {
                continue;
            }
            plain.push_str(word);
            plain.push(' ');
        }
        let normalized: String = plain
            .chars()
            .map(|c| match c {
                '0' => 'o',
                '1' => 'i',
                '3' => 'e',
                '4' => 'a',
                '5' => 's',
                '7' => 't',
                _ => c,
            })
            .filter(|c| c.is_alphabetic())
            .collect();
        let any = |words: &[&str]| words.iter().any(|w| normalized.contains(w));
        self.total += 1;
        if any(&[
            "otp",
            "verifikasi",
            "autentikasi",
            "sekalipakai",
            "kodeakses",
            "kodeaman",
            "kodekonfirmasi",
            "kodesekali",
            "janganberikan",
            "janganbagikan",
            "janganberitahu",
            "akunanda",
            "keamanan",
            "peringatan",
            "password",
            "sandi",
            "pinanda",
            "login",
            "masukakun",
            "tagihan",
            "transaksi",
            "transfer",
            "pembayaran",
            "jatuhtempo",
            "saldo",
            "rekening",
            "penipuan",
            "waspada",
            "hindari",
            "bahaya",
            "antijudi",
            "larangan",
            "dilarang",
            "jauhi",
            "janganmain",
            "janganbermain",
            "jangantergiur",
            "tolakjudi",
            "berantas",
            "satgas",
            "stopjudi",
            "keluarga",
            "kantor",
            "kerja",
            "jadwal",
            "rapat",
            "absensi",
            "pengiriman",
            "pesanan",
            "darurat",
            "panggilan",
            "sekolah",
            "pengingat",
            "dokter",
            "gaji",
            "anakku",
            "ayah",
            "ibuku",
        ]) || text
            .split(|c: char| !c.is_ascii_digit())
            .any(|s| (4..=8).contains(&s.len()) && any(&["kode", "token", "code", "pin"]))
        {
            self.protected += 1;
            return;
        }
        let specific = any(&[
            "slot",
            "gacor",
            "judionline",
            "togel",
            "jackpot",
            "maxwin",
            "bandarjudi",
            "kasino",
            "casino",
        ]);
        let payment = any(&[
            "deposit",
            "mindepo",
            "deposekarang",
            "tarikdana",
            "withdraw",
        ]);
        let offer = any(&[
            "bonus", "daftar", "promo", "hadiah", "klaim", "diskon", "cashback", "spesial",
            "voucher", "gratis", "menang",
        ]);
        self.specific += usize::from(specific);
        self.payment += usize::from(payment);
        self.inducement += usize::from(offer);
        if specific && (payment || offer) {
            self.strong += 1
        } else if specific || payment {
            self.ambiguous += 1
        } else if offer {
            self.offers += 1
        } else {
            self.unknown += 1
        }
    }
}

#[tauri::command]
pub fn demo_sms() -> Summary {
    let mut summary = Summary::default();
    for text in [
        "Kode OTP contoh 000000, bonus akun",
        "Pengingat tagihan listrik",
        "Waspada bahaya judi online, hindari bonus deposit",
        "Rapat kerja besok",
        "S.l.0.t, klaim bonus",
        "Promo diskon sepatu",
        "Gacor",
        "Bisakah kita bertemu?",
    ] {
        summary.add(text)
    }
    summary
}

const FALLBACK: &str =
    "SMS tidak dapat dibaca secara utuh. Gunakan panduan di HP. Tidak ada izin yang diubah.";
fn ids(raw: &str) -> Result<Vec<u64>, String> {
    if raw.trim() == "No result found." {
        return Ok(vec![]);
    }
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for (i, row) in raw.lines().enumerate() {
        let n = row
            .strip_prefix(&format!("Row: {i} _id="))
            .and_then(|s| s.trim().parse::<u64>().ok())
            .ok_or(FALLBACK)?;
        if !seen.insert(n) {
            return Err(FALLBACK.into());
        }
        out.push(n);
        if out.len() > 200 {
            return Err(
                "Lebih dari 200 SMS. Pilih rentang lebih singkat atau gunakan panduan.".into(),
            );
        }
    }
    if out.is_empty() {
        return Err(FALLBACK.into());
    }
    Ok(out)
}

// Only a consumed, approved ticket yields a Window. All interpolated values are integers.
pub(super) async fn inbox(d: &Phone, window: crate::session::Window) -> Result<Summary, String> {
    let range = format!("type=1 AND date>={} AND date<={}", window.start, window.end);
    let query = |projection: &str, condition: &str| {
        format!(
            r#"if [ "$(am get-current-user)" = 0 ]; then content query --uri content://sms/inbox --user 0 --projection {projection} --where "{condition}"; fi"#
        )
    };
    let input = d
        .read(&query("_id", &range), 7)
        .await
        .map_err(|_| FALLBACK)?;
    let mut result = Summary::default();
    // Fetch one row at a time so a multiline body cannot forge an additional message.
    for n in ids(&input)? {
        let raw = d
            .read(&query("body", &format!("{range} AND _id={n}")), 5)
            .await
            .map_err(|_| FALLBACK)?;
        let body = raw.strip_prefix("Row: 0 body=").ok_or(FALLBACK)?;
        result.add(body);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn important_messages_win_over_promotions() {
        for text in [
            "Kode OTP deposit bonus slot",
            "Anti-judi online. Deposit dan bonus",
            "Tagihan jackpot",
            "Transaksi deposit slot",
            "Rapat kerja soal bonus",
            "Peringatan penipuan",
            "Kode verifikasi akun",
            "Jadwal dokter",
            "Konfirmasi login, promo togel",
            "Jangan tergiur bonus judi online",
        ] {
            let mut s = Summary::default();
            s.add(text);
            assert_eq!(s.protected, 1);
            assert_eq!(s.strong, 0);
        }
    }
    #[test]
    fn labels_are_exclusive_and_reasons_do_not_leak_messages() {
        let s = demo_sms();
        assert_eq!(
            (
                s.total,
                s.protected,
                s.strong,
                s.ambiguous,
                s.offers,
                s.unknown
            ),
            (8, 4, 1, 1, 1, 1)
        );
        let mut t = Summary::default();
        for msg in [
            "BONUS",
            "JACKPOT",
            "g.a.c.0.r + deposit",
            "https://example.invalid/sloT/bonus",
        ] {
            t.add(msg)
        }
        assert_eq!((t.strong, t.ambiguous, t.offers, t.unknown), (1, 1, 1, 1));
        assert!(serde_json::to_value(t)
            .unwrap()
            .as_object()
            .unwrap()
            .values()
            .all(|v| v.is_u64()));
    }
    #[test]
    fn untrusted_provider_errors_fail_closed() {
        assert_eq!(ids("Row: 0 _id=14\nRow: 1 _id=20\n").unwrap(), [14, 20]);
        assert!(ids("No result found.").unwrap().is_empty());
        for bad in [
            "",
            "Permission denied",
            "Row: 0 _id=3;cmd",
            "Row: 0 _id=3\nRow: 1 _id=3",
        ] {
            assert_eq!(ids(bad).unwrap_err(), FALLBACK);
        }
    }
}
