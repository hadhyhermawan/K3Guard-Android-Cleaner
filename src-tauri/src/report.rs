use crate::phone::Snapshot;
use serde::Serialize;
use std::{
    fs::{DirBuilder, OpenOptions},
    io::Write,
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::PathBuf,
};

#[derive(Default)]
pub struct Batches {
    before: Vec<Snapshot>,
    current: Vec<Snapshot>,
}
#[derive(Serialize, Debug)]
pub struct Stats {
    valid: usize,
    median: Option<f64>,
    low: Option<u64>,
    high: Option<u64>,
}
fn summarize(it: impl Iterator<Item = u64>) -> Stats {
    let mut v = it.collect::<Vec<_>>();
    v.sort_unstable();
    let n = v.len();
    Stats {
        valid: n,
        low: v.first().copied(),
        high: v.last().copied(),
        median: (n > 0).then(|| (v[(n - 1) / 2] as f64 + v[n / 2] as f64) / 2.0),
    }
}
#[derive(Serialize)]
struct Group {
    start: i64,
    end: i64,
    n: usize,
    system: Stats,
    package: Stats,
}
#[derive(Serialize)]
pub struct Report {
    groups: Vec<Group>,
    pub path: Option<String>,
    system_delta: Option<f64>,
    pss_drop: Option<f64>,
}
fn delta(a: &Stats, b: &Stats) -> Option<f64> {
    if a.valid != 5 || b.valid != 5 {
        return None;
    }
    Some(b.median? - a.median?)
}
impl Batches {
    pub fn record(&mut self, s: &Snapshot, sample: Option<u8>) {
        let Some(n) = sample else { return };
        if n == 1 {
            if self.current.len() == 5 {
                self.before = std::mem::take(&mut self.current)
            }
            self.current.clear()
        }
        if self.current.len() + 1 == n as usize && n <= 5 {
            self.current.push(s.clone());
        }
    }
    pub fn report(&self, s: &Snapshot, package: &str) -> Result<Report, String> {
        let a = s
            .apps
            .iter()
            .find(|a| a.id == package)
            .ok_or("Pilih satu paket.")?;
        let mut groups = Vec::new();
        let mut batches = vec![self.before.as_slice(), self.current.as_slice()];
        if self.current.is_empty() {
            batches.push(std::slice::from_ref(s))
        }
        for batch in batches.into_iter().filter(|v| !v.is_empty()) {
            let system = summarize(batch.iter().map(|b| b.available));
            let package = summarize(batch.iter().filter_map(|b| {
                b.apps
                    .iter()
                    .find(|p| {
                        p.id == a.id
                            && p.version == a.version
                            && !p.shared
                            && b.patch == s.patch
                            && b.api == s.api
                    })?
                    .pss
            }));
            groups.push(Group {
                start: batch[0].ms,
                end: batch[batch.len() - 1].ms,
                n: batch.len(),
                system,
                package,
            });
        }
        let (system_delta, pss_drop) = match groups.as_slice() {
            [x, y] => (delta(&x.system, &y.system), delta(&y.package, &x.package)),
            _ => (None, None),
        };
        Ok(Report {
            groups,
            path: None,
            system_delta,
            pss_drop,
        })
    }
}
fn timestamp(ms: i64) -> String {
    let Ok(t) = time::OffsetDateTime::from_unix_timestamp(ms / 1000) else {
        return "n/a".into();
    };
    format!(
        "{} {:02}:{:02}:{:02} UTC",
        t.date(),
        t.hour(),
        t.minute(),
        t.second()
    )
}
fn value(n: Option<f64>) -> String {
    n.map(|x| x.to_string()).unwrap_or_else(|| "NA".into())
}
impl Report {
    fn render(&self) -> (String, String) {
        let mut md=String::from("# K3Guard · Pengamatan RAM\n\nAngka dalam KiB. NA berarti data belum lengkap. Pengukuran ini tidak membuktikan penghematan.\n\n| Sesi | Metrik | Mulai | Akhir | Sampel | Valid | Median | Min | Maks | Selisih |\n|---|---|---|---|---:|---:|---:|---:|---:|---:|\n");
        let mut csv = String::from(
            "sesi,metrik,mulai,akhir,sampel,valid,median_kib,min_kib,maks_kib,selisih_kib\n",
        );
        for (i, g) in self.groups.iter().enumerate() {
            for (name, metric, change) in [
                ("RAM tersedia", &g.system, self.system_delta),
                ("PSS paket pilihan", &g.package, self.pss_drop),
            ] {
                let row = [
                    if i == 0 { "A" } else { "B" }.to_owned(),
                    name.into(),
                    timestamp(g.start),
                    timestamp(g.end),
                    g.n.to_string(),
                    metric.valid.to_string(),
                    value(metric.median),
                    value(metric.low.map(|n| n as f64)),
                    value(metric.high.map(|n| n as f64)),
                    value(if i == 1 { change } else { None }),
                ];
                csv.push_str(&format!("{}\n", row.join(",")));
                md.push_str(&format!("| {} |\n", row.join(" | ")));
            }
        }
        md.push_str("\nSelisih RAM tersedia = B − A. Penurunan PSS = A − B. Perbandingan perlu lima pembacaan sah di setiap sesi dengan kondisi yang sama.\n");
        (md, csv)
    }
    pub fn save(&mut self) -> Result<(), String> {
        let dir = PathBuf::from(std::env::var_os("HOME").ok_or("Folder pengguna tidak tersedia.")?)
            .join(".local/share/k3guard-android-cleaner/laporan");
        self.save_at(&dir)
    }
    fn save_at(&mut self, dir: &std::path::Path) -> Result<(), String> {
        let err = "Gagal menyimpan laporan lokal.";
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)
            .map_err(|_| err)?;
        let prefix = dir.join(format!(
            "ram-{}",
            time::OffsetDateTime::now_utc().unix_timestamp_nanos()
        ));
        let (md, csv) = self.render();
        for (ext, data) in [("md", md), ("csv", csv)] {
            let mut f = OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(prefix.with_extension(ext))
                .map_err(|_| err)?;
            f.write_all(data.as_bytes()).map_err(|_| err)?;
        }
        self.path = Some(prefix.to_string_lossy().into_owned());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn u07_paired_export_redacts_package_and_retains_negative_changes() {
        let mut snapshot = crate::policy::example().unwrap();
        let mut batches = Batches::default();
        let pkg = "com.xiaomi.midrop";
        for i in 0..10 {
            snapshot.ms = 1700000000000 + 30000 * i;
            snapshot.available = 1000 - i as u64;
            snapshot.apps.iter_mut().find(|a| a.id == pkg).unwrap().pss = Some(100 + i as u64);
            batches.record(&snapshot, Some((i % 5 + 1) as u8));
        }
        let r = batches.report(&snapshot, pkg).unwrap();
        assert_eq!(r.system_delta, Some(-5.));
        assert_eq!(r.pss_drop, Some(-5.));
        assert_eq!(r.groups[0].package.median, Some(102.));
        assert_eq!(r.groups[1].system.low, Some(991));
        assert_eq!(r.groups[1].system.high, Some(995));
        let (md, csv) = r.render();
        for s in [md, csv] {
            assert!(s.contains("UTC") && s.contains("-5") && s.contains("PSS"));
            for private in [
                pkg,
                "23028RN4DG",
                "Redmi",
                "serial",
                "device_key",
                "SMS",
                "token",
                "http",
            ] {
                assert!(!s.contains(private))
            }
        }
        snapshot
            .apps
            .iter_mut()
            .find(|a| a.id == pkg)
            .unwrap()
            .version = "99".into();
        let changed = batches.report(&snapshot, pkg).unwrap();
        assert!(changed.pss_drop.is_none());
    }
    #[test]
    fn u07_incomplete_series_does_not_estimate_savings() {
        let s = crate::policy::example().unwrap();
        let mut b = Batches::default();
        for i in [1, 2, 3, 4, 5, 1, 2] {
            b.record(&s, Some(i))
        }
        let r = b.report(&s, "com.xiaomi.midrop").unwrap();
        assert!(r.system_delta.is_none() && r.pss_drop.is_none());
        assert!(r.groups[0].package.median.is_none());
        assert_eq!(r.groups[1].n, 2);
        assert!(r.render().1.contains("NA"));
    }
}

#[cfg(test)]
#[test]
fn export_writes_private_markdown_and_csv_for_synthetic_data() {
    use std::os::unix::fs::PermissionsExt;
    let root = std::env::temp_dir().join(format!(
        "k3-report-test-{}-{}",
        std::process::id(),
        time::OffsetDateTime::now_utc().unix_timestamp_nanos()
    ));
    let sample = crate::policy::example().unwrap();
    let mut r = Batches::default()
        .report(&sample, "com.xiaomi.midrop")
        .unwrap();
    let (md, csv) = r.render();
    r.save_at(&root).unwrap();
    let prefix = PathBuf::from(r.path.unwrap());
    assert_eq!(prefix.parent().unwrap(), root);
    for (suffix, expected) in [("md", md), ("csv", csv)] {
        let f = prefix.with_extension(suffix);
        assert_eq!(
            std::fs::metadata(&f).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(std::fs::read_to_string(&f).unwrap(), expected);
        std::fs::remove_file(f).unwrap();
    }
    std::fs::remove_dir(root).unwrap();
}
