export type AppInfo = {
  id: string;
  version: string;
  system: boolean;
  disabled: boolean;
  shared: boolean;
  role: string;
  pss: number | null;
  processes: number;
  focus: boolean;
  protected: boolean;
  eligible: boolean;
  reason: string;
  notification: string;
  impact: string;
  initial: number | null;
};
export type Point = {
  ms: number;
  available: number;
  total: number;
  selected: number | null;
  seen: number;
  packages: number;
  system: number;
  disabled: number;
};
export type Phone = Omit<Point, 'packages'> & {
  model: string;
  code: string;
  os: string;
  api: string;
  patch: string;
  dns: string;
  pss_ok: boolean;
  apps: AppInfo[];
};
export type Marks = { keep: string[]; suggested: string[]; incidents: [string, boolean, number][] };
export const emptyMarks = (): Marks => ({ keep: [], suggested: [], incidents: [] });
export const notification = (a: AppInfo) =>
  ({ fixed: 'Dikunci sistem', allowed: 'Izin aktif', denied: 'Izin tidak diberikan' })[
    a.notification
  ] || 'Belum diverifikasi';
export function mark(a: AppInfo, m: Marks) {
  return m.keep.includes(a.id)
    ? 'Wajib berfungsi'
    : m.suggested.includes(a.id)
      ? 'Diduga rekomendasi'
      : '';
}
export const risk = (a: AppInfo, m: Marks) =>
  a.disabled
    ? 'Nonaktif'
    : m.keep.includes(a.id) || a.protected
      ? 'Dilindungi'
      : a.eligible
        ? 'Bisa disimulasikan'
        : 'Perlu tinjauan';
export type Update = (kind: string, value: string, confirmed?: boolean) => Promise<void>;
export type Response = { data: Phone; history: { status: string; rows: Point[]; marks: Marks } };
export const bridge = <T>(method: string, args?: Record<string, unknown>): Promise<T> => {
  const tauri = (window as any).__TAURI__;
  return tauri
    ? tauri.core.invoke(method, args)
    : Promise.reject('Buka aplikasi desktop untuk menghubungkan ADB.');
};
export function num(x: number, precision = 1) {
  return x.toLocaleString('id-ID', {
    minimumFractionDigits: precision,
    maximumFractionDigits: precision,
  });
}
export function mib(x: number | null | undefined) {
  return x == null ? '—' : num(x / 1024) + ' MiB';
}
export function clock(ms: number, day = false) {
  const d = new Date(ms);
  return (
    (day ? d.toLocaleDateString('id-ID', { day: 'numeric', month: 'short' }) + ' · ' : '') +
    d
      .toLocaleTimeString('id-ID', {
        hour: '2-digit',
        minute: '2-digit',
        second: '2-digit',
        hour12: false,
      })
      .replaceAll('.', ':')
  );
}
export const focus: Record<string, [string, string, string]> = {
  'com.miui.player': ['Mi Music', 'music', 'Periksa kanal notifikasi promosi secara terpisah.'],
  'com.miui.android.fashiongallery': [
    'Mi Wallpaper Carousel',
    'picture',
    'Jika ada promosi di layar kunci, periksa pengaturan wallpaper bergulir di HP.',
  ],
  'com.miui.analytics.go': [
    'Xiaomi Analytics Go',
    'activity',
    'Lihat apakah proses muncul berulang kali saat HP tidak digunakan.',
  ],
  'com.facebook.services': [
    'Meta Services',
    'meta',
    'Tinjau penggunaan RAM selama beberapa sampel, terutama jika aplikasi Meta masih dipakai.',
  ],
  'com.facebook.appmanager': [
    'Meta App Manager',
    'meta',
    'Periksa pengelolaan pembaruan aplikasi Meta sebelum mempertimbangkan perubahan.',
  ],
  'com.facebook.system': [
    'Meta App Installer',
    'meta',
    'Komponen pendukung Meta. Periksa ketergantungan aplikasi sebelum mengambil keputusan.',
  ],
  'com.xiaomi.midrop': [
    'ShareMe',
    'send',
    'Pastikan apakah fitur berbagi berkas masih diperlukan.',
  ],
  'com.miui.theme.lite': [
    'Mi Themes Lite',
    'theme',
    'Jika sudah nonaktif sejak awal, pertahankan keadaannya.',
  ],
};
const common: Record<string, string> = {
  'com.google.android.apps.messaging': 'Google Messages',
  'com.android.systemui': 'System UI',
  'com.google.android.inputmethod.latin': 'Gboard',
  'com.android.chrome': 'Chrome',
  'com.google.android.dialer': 'Telepon Google',
  'com.teslacoilsw.launcher': 'Nova Launcher',
  'com.google.android.gms': 'Google Play Services',
  'com.android.vending': 'Google Play Store',
  'com.google.android.youtube': 'YouTube',
  'com.google.android.apps.youtube.music': 'YouTube Music',
  'com.google.android.apps.maps': 'Google Maps',
  'com.android.settings': 'Setelan',
  'com.android.camera': 'Kamera',
  'com.google.android.gm': 'Gmail',
  'com.android.phone': 'Layanan telepon',
  'com.google.android.webview': 'Android System WebView',
  'com.gogo.launcher': 'Peluncur bawaan',
  android: 'Android',
  'com.google.android.contacts': 'Kontak',
  'com.android.bluetooth': 'Bluetooth',
  'com.miui.videoplayer.overlay': 'Mi Video · Overlay',
  'com.android.providers.downloads': 'Pengelola unduhan',
};
export const label = (a: AppInfo) => focus[a.id]?.[0] || common[a.id] || a.id;
export const desc = (a: AppInfo) =>
  a.shared
    ? 'UID dipakai bersama. RAM tidak dibebankan ke satu paket.'
    : a.protected
      ? 'Paket sistem atau aplikasi dengan peran penting. Tetap dipertahankan selama pilot.'
      : focus[a.id]?.[2] || 'Aplikasi pengguna. Fase ini hanya memeriksa paket dan memori.';
export const advice = (a: AppInfo) =>
  a.disabled
    ? 'Nonaktif'
    : a.role || (a.protected ? 'Dilindungi' : a.focus ? 'Tinjau' : 'Pengguna');
export const median = (v: number[]) => {
  const s = v.slice().sort((a, b) => a - b);
  return s.length ? (s[Math.floor((s.length - 1) / 2)] + s[Math.floor(s.length / 2)]) / 2 : null;
};
