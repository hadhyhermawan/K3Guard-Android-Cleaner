<script lang="ts">
  import { tick } from 'svelte';
  import Bell from '@lucide/svelte/icons/bell-ring';
  import Lock from '@lucide/svelte/icons/lock-keyhole';
  import Message from '@lucide/svelte/icons/message-square-lock';
  import { bridge, notification, label, type Phone, type Marks, type Update } from './data';
  let {
    d,
    marks,
    saved,
    annotate,
    blocked,
    working = $bindable(),
  }: {
    d?: Phone;
    marks: Marks;
    saved: boolean;
    annotate: Update;
    blocked: boolean;
    working: boolean;
  } = $props();
  const sources = [
    [
      'notification',
      'Notifikasi',
      'Tekan lama notifikasi di HP. Periksa aplikasi dan kategori yang ditampilkan. Buka setelan notifikasi aplikasi tersebut. Jika ada kanal khusus promosi, Anda bisa mematikannya sendiri. Pertahankan kanal campuran, terkunci, atau berisi pesan penting.',
    ],
    [
      'lock',
      'Layar kunci',
      'Periksa setelan wallpaper bergulir dan rekomendasi di layar kunci. Catat apakah gangguan hanya terlihat sebelum HP dibuka.',
    ],
    [
      'browser',
      'Situs web',
      'Tekan lama notifikasi untuk memeriksa nama browser dan situs. Periksa Setelan situs → Notifikasi di browser. Tinjau izin per situs yang Anda kenali.',
    ],
    [
      'inside',
      'Di dalam aplikasi',
      'Periksa rekomendasi dan personalisasi di setelan aplikasi. Iklan yang menjadi bagian dari konten bisa tetap terlihat saat izin notifikasi dimatikan.',
    ],
    [
      'unknown',
      'Belum tahu',
      'Perhatikan lokasi dan waktu muncul. Jangan buka tautan dari iklan. Catat sebagai sumber belum pasti sampai aplikasi asal bisa dikenali.',
    ],
  ];
  const categories = [
    ['protected', 'Prioritas perlindungan', 'OTP, pesan layanan atau peringatan'],
    ['strong', 'Dugaan kuat promosi judi', 'Istilah spesifik dengan ajakan atau transaksi'],
    ['ambiguous', 'Perlu diperiksa', 'Sinyal tunggal atau konteks belum jelas'],
    ['offers', 'Penawaran lain', 'Bahasa promosi umum'],
    ['unknown', 'Belum terklasifikasi', 'Belum ada petunjuk yang cukup'],
  ];
  let sms = $state(false),
    source = $state(0),
    confirmed = $state(false),
    message = $state(''),
    days = $state(7),
    demo = $state(true),
    unsure = $state(false);
  let counts = $state.raw<Record<string, number>>(),
    prompt = $state.raw<{ start: number; end: number; ticket: number }>(),
    modal: HTMLDialogElement;
  let manager = $derived(d?.apps.find((a) => a.role === 'SMS utama'));
  let focus = $derived(
    d?.apps
      .filter((a) => a.focus)
      .sort((a, b) => Number(b.notification === 'fixed') - Number(a.notification === 'fixed')) ||
      [],
  );
  let num = $derived(
    marks.incidents
      .filter((x) => x[0] === sources[source][0])
      .reduce((total, x) => total + x[2], 0),
  );
  let sure = $derived(
    marks.incidents
      .filter((x) => x[0] === sources[source][0] && x[1])
      .reduce((total, x) => total + x[2], 0),
  );
  function reset() {
    counts = undefined;
    unsure = false;
    message = '';
  }
  function stamp(ms: number) {
    return new Date(ms).toLocaleString('id-ID');
  }
  async function record() {
    message = '';
    try {
      await annotate('incident', sources[source][0], confirmed);
      message = 'Satu kejadian ditambahkan ke catatan lokal.';
      confirmed = false;
    } catch (e) {
      message = String(e);
    }
  }
  async function example() {
    if (blocked) return;
    reset();
    working = true;
    try {
      counts = await bridge<Record<string, number>>('demo_sms');
      demo = true;
    } catch (e) {
      message = String(e);
    } finally {
      working = false;
    }
  }
  async function request() {
    if (!d || blocked) return;
    reset();
    working = true;
    try {
      prompt = await bridge('prepare', { scan: d.ms, package: null, days, unused: false });
      await tick();
      modal.showModal();
    } catch (e) {
      message = String(e);
      working = false;
    }
  }
  async function decide(accept: boolean) {
    if (!prompt) return;
    const ticket = prompt.ticket;
    prompt = undefined;
    modal.close();
    message = accept ? 'Menganalisis sekali di perangkat lokal…' : '';
    try {
      const result = await bridge<{ kind: string; data: Record<string, number> }>('decide', {
        ticket,
        accept,
      });
      if (result.kind === 'Counts') {
        demo = false;
        counts = result.data;
        message = '';
      } else message = 'Izin dibatalkan. Tidak ada SMS yang dibaca.';
    } catch (e) {
      message = String(e);
    } finally {
      working = false;
    }
  }
</script>

<div class="phase">
  <div class="chips switcher">
    <button
      class={{ chosen: !sms }}
      onclick={() => {
        sms = false;
        reset();
      }}
      disabled={working}><Bell size={16} /> Sumber iklan</button
    >
    <button
      class={{ chosen: sms }}
      onclick={() => {
        sms = true;
        reset();
      }}
      disabled={working}><Message size={16} /> Perlindungan SMS</button
    >
  </div>
  {#if !sms}
    <div class="phasegrid">
      <article class="ph-card">
        <h3>Di mana iklan muncul?</h3>
        <p>Pisahkan gangguan berdasarkan tempat munculnya.</p>
        <div class="picklist">
          {#each sources as s, i}
            <button
              class={{ chosen: i === source }}
              disabled={working}
              onclick={() => {
                source = i;
                confirmed = false;
                message = '';
              }}
              >{s[1]}<span
                >{marks.incidents.filter((x) => x[0] === s[0]).reduce((t, x) => t + x[2], 0)}</span
              ></button
            >
          {/each}
        </div>
      </article>
      <article class="ph-card">
        <div class="line">
          <h3>{sources[source][1]}</h3>
          <span class="tag">{confirmed ? 'Dikonfirmasi pemilik' : 'Belum pasti'}</span>
        </div>
        <p>{sources[source][2]}</p>
        {#if d}
          <div class="specgrid">
            <div>Kejadian hari ini<b>{num}</b></div>
            <div>Sumber terkonfirmasi<b>{sure}</b></div>
          </div>
          {#if source !== 4}<label class="consent"
              ><input type="checkbox" bind:checked={confirmed} disabled={working} />Saya sudah
              memeriksa asal gangguan di HP.</label
            >{/if}
          <button class="btn ghost" disabled={blocked || !saved} onclick={record}
            >Catat satu kejadian</button
          >
          <p>Hanya tanggal, lokasi gangguan dan status konfirmasi disimpan di ASUS.</p>
        {:else}<p>Hubungkan HP untuk mencatat kejadian lokal.</p>{/if}
        {#if message}<p role="status">{message}</p>{/if}
      </article>
    </div>
    {#if d}
      <article class="ph-card">
        <div class="line">
          <h3>Izin notifikasi paket tinjauan</h3>
          <span class="tag">Kanal belum diverifikasi</span>
        </div>
        <p>
          Izin aktif atau terkunci tidak membuktikan sumber iklan. Periksa kategori pada notifikasi
          yang benar-benar muncul. Pertahankan izin penting untuk pesan, pengemudi dan pembayaran.
        </p>
        <div class="channels">
          {#each focus as app}
            <div class="line">
              <span>{label(app)}</span><b class={{ fixed: app.notification === 'fixed' }}
                >{notification(app)}</b
              >
            </div>
          {/each}
        </div>
      </article>
    {/if}
  {:else}
    <article class="phasebar">
      <Message size={24} />
      <div>
        <h3>{manager ? label(manager) : 'Aplikasi SMS belum teridentifikasi'}</h3>
        <p>Perlindungan spam bawaan · Belum diverifikasi</p>
      </div>
      <span class="tag g">Lokal</span>
    </article>
    <div class="phasegrid sms">
      <article class="ph-card">
        <h3>Panduan di HP</h3>
        <h4>1 · Periksa perlindungan</h4>
        <p>
          Di Google Messages, buka profil → Setelan Pesan. Cari perlindungan spam atau deteksi scam
          jika tersedia. Nama menu dapat berbeda. DNS Pribadi tidak memfilter isi SMS.
        </p>
        <h4>2 · Tinjau pengirim</h4>
        <p>
          Jangan balas pesan mencurigakan atau buka tautannya. Periksa apakah pengirim juga mengirim
          OTP atau pesan penting. Pilih Blokir secara manual hanya jika yakin. Pelaporan opsional
          dapat membagikan pesan atau nomor ke Google dan operator.
        </p>
        <h4>3 · Koreksi jika salah</h4>
        <p>
          Periksa Spam &amp; diblokir. Pilih Bukan spam atau buka blokir bila keliru. Untuk
          percakapan bisnis RCS tepercaya, gunakan Berhenti berlangganan jika tersedia. Tinjau
          Messenger dan notifikasi situs di aplikasinya masing-masing.
        </p>
      </article>
      <article class="ph-card">
        <div class="line">
          <h3>Analisis opsional</h3>
          <Lock size={16} />
        </div>
        <p>
          Coba delapan contoh buatan tanpa izin SMS. Analisis pada HP memerlukan izin terpisah
          setiap kali.
        </p>
        <div class="ph-actions">
          <button class="btn ghost" disabled={blocked} onclick={example}>Uji 8 contoh</button>
          {#if d}<select
              aria-label="Rentang SMS"
              disabled={blocked}
              bind:value={days}
              onchange={reset}
              >{#each [1, 7, 30] as n}<option value={n}>{n} hari terakhir</option>{/each}</select
            >
            <button class="btn" disabled={blocked} onclick={request}>Tinjau izin</button>{/if}
        </div>
        {#if message}<div role="status" class="noticebox">{message}</div>{/if}
        {#if counts}
          <div class="ph-foot">
            <div class="line">
              <h3>{demo ? 'Contoh sintetis' : 'Ringkasan sesi'} · {counts.total} SMS</h3>
              <button class="link" onclick={reset}>Tutup hasil</button>
            </div>
            {#each categories as c}
              <div class="score">
                <div class="line"><b>{c[1]}</b><b>{counts[c[0]]}</b></div>
                <small>{c[2]}</small><span class="track"
                  ><i style:width={(100 * counts[c[0]]) / Math.max(1, counts.total) + '%'}
                  ></i></span
                >
              </div>
            {/each}
            <p>
              Sinyal di luar kategori terlindungi bisa beririsan. Istilah spesifik {counts.specific} ·
              transaksi {counts.payment} · ajakan {counts.inducement}.
            </p>
            <p>
              Periksa percakapan asli di HP. Klasifikasi ini bisa keliru. Tidak ada pemblokiran,
              pelaporan, atau penghapusan.
            </p>
            <button class="btn ghost" onclick={() => (unsure = !unsure)}
              >{unsure ? 'Batalkan tanda ragu' : 'Saya ragu'}</button
            >
            {#if unsure}<p>
                Pertahankan pesan yang meragukan. Tanda ragu hanya berlaku untuk ringkasan sesi ini.
              </p>{/if}
          </div>
        {/if}
      </article>
    </div>
  {/if}
  <dialog
    bind:this={modal}
    oncancel={(e) => {
      e.preventDefault();
      decide(false);
    }}
  >
    {#if prompt && d}<div class="ph-card">
        <h3>Izinkan satu kali analisis SMS?</h3>
        <p>{d.model} · {d.code} · pengguna 0</p>
        <div class="noticebox">{stamp(prompt.start)} – {stamp(prompt.end)} · waktu ASUS</div>
        <p>
          Untuk mengelompokkan dugaan spam, aplikasi membaca ID sementara dan isi SMS masuk pada
          rentang ini melalui USB. Maksimal 200 pesan. Tidak mencakup RCS, MMS atau pesan terkirim.
        </p>
        <p>
          Teks diproses di memori, tanpa membuka tautan atau menyimpan pesan. Hanya hitungan yang
          tampil selama sesi. Jika akses ditolak, panduan tetap tersedia.
        </p>
        <p>Izin kedaluwarsa setelah 90 detik.</p>
        <div class="ph-actions">
          <button class="btn ghost" onclick={() => decide(false)}>Batal</button><button
            class="btn"
            onclick={() => decide(true)}>Izinkan sekali</button
          >
        </div>
      </div>{/if}
  </dialog>
</div>
