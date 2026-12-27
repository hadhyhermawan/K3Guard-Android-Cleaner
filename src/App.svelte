<script lang="ts">
  import { onMount, tick } from 'svelte';
  import CircleHelp from '@lucide/svelte/icons/circle-help';
  import LayoutDashboard from '@lucide/svelte/icons/layout-dashboard';
  import Boxes from '@lucide/svelte/icons/boxes';
  import MemoryStick from '@lucide/svelte/icons/memory-stick';
  import History from '@lucide/svelte/icons/history';
  import ShieldCheck from '@lucide/svelte/icons/shield-check';
  import ScanLine from '@lucide/svelte/icons/scan-line';
  import ArrowUpRight from '@lucide/svelte/icons/arrow-up-right';
  import Activity from '@lucide/svelte/icons/activity';
  import Smartphone from '@lucide/svelte/icons/smartphone';
  import Usb from '@lucide/svelte/icons/usb';
  import MessageSquareText from '@lucide/svelte/icons/message-square-text';
  import Music2 from '@lucide/svelte/icons/music-2';
  import Image from '@lucide/svelte/icons/image';
  import Meta from '@lucide/svelte/icons/infinity';
  import Palette from '@lucide/svelte/icons/palette';
  import Send from '@lucide/svelte/icons/send';
  import Search from '@lucide/svelte/icons/search';
  import X from '@lucide/svelte/icons/x';
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import LoaderCircle from '@lucide/svelte/icons/loader-circle';
  import AppWindow from '@lucide/svelte/icons/app-window';
  import ArrowRight from '@lucide/svelte/icons/arrow-right';
  import CircleAlert from '@lucide/svelte/icons/circle-alert';
  import LockKeyhole from '@lucide/svelte/icons/lock-keyhole';
  import Info from '@lucide/svelte/icons/info';
  import CheckCheck from '@lucide/svelte/icons/check-check';
  import Timer from '@lucide/svelte/icons/timer';
  import Square from '@lucide/svelte/icons/square';
  import Clock3 from '@lucide/svelte/icons/clock-3';
  import Shield from '@lucide/svelte/icons/shield';
  import ScanSearch from '@lucide/svelte/icons/scan-search';
  import PackageOpen from '@lucide/svelte/icons/package-open';
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal';
  import {
    bridge,
    clock,
    mib,
    num,
    median,
    focus,
    label,
    desc,
    advice,
    type AppInfo,
    type Response,
    type Point,
  } from './data';
  import Flask from '@lucide/svelte/icons/flask-conical';
  import Bell from '@lucide/svelte/icons/bell-ring';
  import Simulate from './Simulate.svelte';
  import Interruption from './Interruption.svelte';
  import Compare from './Compare.svelte';
  import { emptyMarks, mark, notification, risk, type Marks } from './data';
  import Chart from './Chart.svelte';
  const tabs = ['Ringkasan', 'Aplikasi', 'Pemantau RAM', 'Riwayat', 'Simulasi', 'Iklan & SMS'];
  const navIcons = [LayoutDashboard, Boxes, MemoryStick, History, Flask, Bell];
  const icons: Record<string, typeof Music2> = {
    music: Music2,
    picture: Image,
    meta: Meta,
    activity: Activity,
    theme: Palette,
    send: Send,
  };
  const filters = [
    'Semua',
    'Tinjauan',
    'Sistem',
    'Pengguna',
    'Nonaktif',
    'Dilindungi',
    'Wajib berfungsi',
    'Diduga rekomendasi',
    'Bisa disimulasikan',
    'Izin aktif',
    'RAM terukur',
  ];
  let marks = $state.raw<Marks>(emptyMarks()),
    chosen = $state(''),
    working = $state(false),
    markNote = $state('');
  async function annotate(kind: string, value: string, confirmed = false) {
    if (blocked || !d || !saved)
      throw new Error('Selesaikan pengukuran dan pastikan PostgreSQL aktif.');
    working = true;
    try {
      marks = await bridge<Marks>('annotate', { scan: d.ms, kind, value, confirmed });
    } finally {
      working = false;
    }
  }
  async function changeMark(kind: string, id: string) {
    markNote = '';
    try {
      await annotate(kind, id);
      markNote = 'Pilihan disimpan di ASUS.';
    } catch (e) {
      markNote = String(e);
    }
  }
  function review(id: string) {
    chosen = id;
    dialog.close();
    select(4);
  }

  let page = $state(0),
    query = $state(''),
    filter = $state('Semua'),
    order = $state('recommended');
  let busy = $state(false),
    offline = $state(''),
    notice = $state(''),
    auto = $state(false),
    left = $state(0),
    deadline = 0;
  let result = $state.raw<Response>(),
    detail = $state.raw<AppInfo | null>(null),
    dialog: HTMLDialogElement,
    main: HTMLElement;
  let series = $state.raw<Point[]>([]),
    local = $state.raw<Point[]>([]),
    poll = false;
  let timer: ReturnType<typeof setInterval>;
  let blocked = $derived(busy || auto || working);
  let d = $derived(result?.data);
  let saved = $derived(result?.history.status === 'ok');
  let history = $derived(saved ? (result?.history.rows ?? []) : local);
  let apps = $derived(d?.apps || []);
  let ram = $derived(d ? Math.round((100 * d.available) / d.total) : 0);
  let watch = $derived(
    apps
      .filter((a) => a.focus)
      .sort(
        (a, b) =>
          (b.pss ?? -1) - (a.pss ?? -1) ||
          Number(a.disabled) - Number(b.disabled) ||
          Object.keys(focus).indexOf(a.id) - Object.keys(focus).indexOf(b.id),
      ),
  );
  let active = $derived(
    apps.filter((a) => a.pss != null).sort((a, b) => (b.pss ?? 0) - (a.pss ?? 0)),
  );
  let subset = $derived(
    apps
      .filter(
        (a) =>
          (filter === 'Semua' ||
            (filter === 'Sistem' && a.system) ||
            (filter === 'Pengguna' && !a.system) ||
            (filter === 'Tinjauan' && a.focus) ||
            (filter === 'Nonaktif' && a.disabled) ||
            (filter === 'Dilindungi' && (a.protected || marks.keep.includes(a.id))) ||
            (filter === 'Bisa disimulasikan' && risk(a, marks) === filter) ||
            (filter === 'Izin aktif' && a.notification === 'allowed') ||
            (filter === 'RAM terukur' && a.pss != null) ||
            mark(a, marks) === filter) &&
          (a.id + ' ' + label(a) + ' ' + a.role).toLowerCase().includes(query.trim().toLowerCase()),
      )
      .sort(
        (a, b) =>
          (order === 'memory'
            ? (b.pss ?? -1) - (a.pss ?? -1)
            : order === 'recommended'
              ? Number(b.focus) - Number(a.focus)
              : 0) || label(a).localeCompare(label(b)),
      ),
  );
  let chartRows = $derived(series.length ? series : history);
  let handlesms = $derived(apps.find((a) => a.role === 'SMS utama'));
  function point(r: Response): Point {
    const t = r.data;
    return {
      ms: t.ms,
      total: t.total,
      available: t.available,
      selected: t.selected,
      seen: t.seen,
      packages: t.apps.length,
      system: t.system,
      disabled: t.disabled,
    };
  }
  function select(n: number) {
    page = n;
    notice = '';
    if (main) main.scrollTop = 0;
  }
  function browse(f: string = 'Semua', o = 'recommended') {
    filter = f;
    query = '';
    order = o;
    select(1);
  }
  async function show(a: AppInfo) {
    markNote = '';
    detail = a;
    await tick();
    dialog.showModal();
  }
  function stop() {
    auto = false;
    left = 0;
    deadline = 0;
  }
  function lost(msg: string) {
    offline = msg;
    stop();
    local = [];
    series = [];
    marks = emptyMarks();
    chosen = '';
    result = undefined;
    detail = null;
    dialog?.close();
  }
  async function scan() {
    if (busy || working) return;
    busy = true;
    offline = '';
    notice = '';
    if (auto) deadline = Date.now() + 30000;
    else series = [];
    try {
      const r = await bridge<Response>('inspect_phone', {
        sample: auto ? series.length + 1 : null,
      });
      marks = r.history.marks ?? emptyMarks();
      result = r;
      local = [point(r), ...local].slice(0, 100);
      if (detail) {
        detail = r.data.apps.find((a) => a.id === detail?.id) ?? null;
        if (!detail) dialog.close();
      }
      if (auto) {
        series = [point(r), ...series];
        left = Math.max(0, Math.ceil((deadline - Date.now()) / 1000));
        if (series.length === 5) {
          stop();
          notice = 'Lima sampel selesai. Lihat median dan rentang di bawah.';
        }
      }
    } catch (e) {
      lost(String(e));
    } finally {
      busy = false;
    }
  }
  function monitor() {
    if (auto) {
      stop();
      notice = 'Sesi dihentikan. Sampel yang selesai tetap tersedia.';
    } else if (!busy) {
      auto = true;
      series = [];
      scan();
    }
  }
  async function check() {
    if (!result || busy || poll || auto || working) return;
    poll = true;
    const current = result;
    try {
      await bridge('connection');
    } catch (e) {
      if (!working && !busy && result === current) lost(String(e));
    } finally {
      poll = false;
    }
  }
  onMount(() => {
    scan();
    timer = setInterval(() => {
      if (auto) {
        left = Math.max(0, Math.ceil((deadline - Date.now()) / 1000));
        if (!busy && !left) scan();
      }
    }, 500);
    const checkTimer = setInterval(check, 15000);
    return () => {
      clearInterval(timer);
      clearInterval(checkTimer);
    };
  });
</script>

{#snippet icon(a: AppInfo)}
  {@render glyph(
    focus[a.id]?.[1] || '',
    icons[focus[a.id]?.[1]] || (a.role === 'SMS utama' ? MessageSquareText : AppWindow),
  )}
{/snippet}
{#snippet glyph(k: string, Icon: typeof Music2)}
  <span class={'appicon ' + k}><Icon size={18} strokeWidth={2} /></span>
{/snippet}
{#snippet tag(a: AppInfo)}
  <span
    class={[
      'tag',
      {
        warn: a.focus && !a.disabled && !a.protected,
        muted: a.disabled,
        g: a.protected && !a.disabled,
      },
    ]}>{marks.keep.includes(a.id) ? 'Wajib berfungsi' : a.eligible ? 'Simulasi' : advice(a)}</span
  >
{/snippet}
{#snippet ramList(list: AppInfo[])}
  <div class="pssList">
    {#each list as a (a.id)}
      <button class="ramrow" onclick={() => show(a)} title={a.id}>
        <span class="line"><span class="cut">{label(a)}</span><strong>{mib(a.pss)}</strong></span>
        <span class="track"
          ><i style:width={((a.pss ?? 0) * 100) / Math.max(list[0]?.pss || 1, 1) + '%'}></i></span
        >
      </button>
    {:else}
      <p class="empty">Belum ada proses yang bisa dikaitkan dengan satu paket.</p>
    {/each}
  </div>
{/snippet}
<div class="shell">
  <aside>
    <div class="brand">
      <img src="/mark.svg" alt="" width="39" />
      <div><b>K3Guard</b><span>Android Cleaner</span></div>
    </div>
    <div class="sectioncap">PERANGKAT</div>
    <nav>
      {#each [0, 1, 4, 5, 2, 3] as i}
        {#each [navIcons[i]] as Icon}
          <button
            disabled={working}
            class={{ current: page === i }}
            title={tabs[i]}
            aria-label={tabs[i]}
            onclick={() => select(i)}
            aria-current={page === i ? 'page' : undefined}
            ><Icon size={18} />{tabs[i]}{#if i === 1 && d}<small>{apps.length}</small>{/if}</button
          >
        {/each}
      {/each}
    </nav>
    <div class="spacer"></div>
    <div class="guard">
      <ShieldCheck size={21} />
      <div>
        <b>Mode baca saja</b>
        <p>Tanpa perubahan pada HP.</p>
      </div>
    </div>
    <div class="sidebottom">
      <span class={['dot', { on: saved }]}></span>{saved
        ? 'PostgreSQL lokal'
        : result
          ? 'Sesi lokal'
          : 'Ubuntu lokal'}<span class="version">0.2</span>
    </div>
  </aside>
  <main bind:this={main}>
    <header>
      <div>
        <h1>{tabs[page]}</h1>
        <div class="sub" aria-live="polite">
          {#if busy}<LoaderCircle size={14} class="spin" /> Membaca perangkat melalui USB…{:else if auto}<Timer
              size={14}
            /> Sampel {series.length}/5 · berikutnya {left} dtk{:else if d}<Clock3 size={14} /> Dipindai
            {clock(d.ms, true)}{:else}Pilot Redmi A2 · USB{/if}
        </div>
      </div>
      {#if auto}<button class="btn ghost" onclick={monitor}
          ><Square size={15} /> Hentikan sesi</button
        >{:else}<button class="btn" disabled={busy || working} onclick={scan}
          >{#if busy}<LoaderCircle size={17} class="spin" /> Memindai{:else}<ScanLine size={18} />
            {d ? 'Pindai ulang' : 'Pindai HP'}{/if}</button
        >{/if}
    </header>
    {#if page === 5}
      {#key d?.ms}
        <Interruption {d} {marks} {saved} {annotate} {blocked} bind:working />
      {/key}
    {:else if d}
      {#if !saved}<div class="note alert">
          <CircleAlert size={17} />{result?.history.status}. Data pemindaian ini hanya tersedia
          selama sesi.
        </div>{/if}
      {#if !d.pss_ok}<div class="note alert">
          <CircleAlert size={17} />Rincian PSS tidak tersedia. Coba pindai ulang saat HP tidak
          sibuk.
        </div>{/if}
      {#if page === 0}
        <div class="overview">
          <article class="hero">
            <div class="device">
              <span class="connected"><i class="dot on"></i> Terhubung</span>
              <h2>{d.model}</h2>
              <p>Android {d.os} <span>·</span> API {d.api}</p>
              <div class="usbid"><Usb size={15} /> USB <span>·</span> {d.code}</div>
            </div>
            <img class="phone" src="/phone.svg" alt="" />
          </article>
          <button class="panel memory" onclick={() => select(2)}>
            <span class="line"><strong>RAM tersedia</strong><ArrowUpRight size={16} /></span>
            <span class="meterbody"
              ><span class="dial" style:--fill={ram + '%'}><b>{ram}%</b></span><span
                ><b class="stat">{num(d.available / 1048576, 2)} <small>GiB</small></b><span
                  class="small">dari {num(d.total / 1048576, 2)} GiB</span
                ></span
              ></span
            >
          </button>
          <button class="panel count" onclick={() => browse()}>
            <span class="line"><strong>Paket aplikasi</strong><ArrowUpRight size={16} /></span>
            <b class="stat">{apps.length}</b>
            <span class="mix"><i style:width={(100 * d.system) / apps.length + '%'}></i></span>
            <span class="legend"
              ><span><i></i>{d.system} sistem</span><span
                ><i></i>{apps.length - d.system} pengguna</span
              ></span
            >
          </button>
        </div>
        <div class="columns">
          <article class="review">
            <div class="paneltitle">
              <h3>Tinjauan bawaan <small>{watch.length}</small></h3>
              <button class="link" onclick={() => browse('Tinjauan')}
                >Lihat semua <ArrowRight size={14} /></button
              >
            </div>
            <div class="labels"><span>Aplikasi</span><span>RAM · PSS</span></div>
            {#each watch.slice(0, 5) as a (a.id)}
              <button class="reviewrow" onclick={() => show(a)}>
                {@render icon(a)}<span class="appname"
                  ><b class="cut">{label(a)}</b><span class="cut">{a.id}</span></span
                ><span class="measure">{mib(a.pss)}</span><ChevronRight size={15} />
              </button>
            {/each}
            <div class="caption"><Info size={14} /> Tanda — berarti RAM belum dapat diukur.</div>
          </article>
          <div class="stack">
            <article class="memtop">
              <div class="paneltitle">
                <h3>RAM per aplikasi</h3>
                <button
                  class="iconbtn"
                  title="Urutkan menurut RAM"
                  aria-label="Urutkan menurut RAM"
                  onclick={() => browse('Semua', 'memory')}><ArrowUpRight size={17} /></button
                >
              </div>
              {@render ramList(active.slice(0, 4))}
            </article>
            <article class="statuspanel">
              <div class="line">
                <span><MessageSquareText size={17} /> SMS utama</span><b
                  >{handlesms ? label(handlesms) : '—'}</b
                >
              </div>
              <div class="line">
                <span><Shield size={17} />DNS Pribadi</span><b
                  >{d.dns === 'hostname'
                    ? 'Penyedia khusus'
                    : d.dns === 'off'
                      ? 'Nonaktif'
                      : d.dns === 'opportunistic'
                        ? 'Otomatis'
                        : 'Belum diketahui'}</b
                >
              </div>
              <div class="line">
                <span><PackageOpen size={17} />Paket nonaktif</span><button
                  class="link"
                  onclick={() => browse('Nonaktif')}
                  >{d.disabled} paket <ChevronRight size={14} /></button
                >
              </div>
            </article>
          </div>
        </div>
      {:else if page === 1}
        <section class="filters">
          <label class="search"
            ><Search size={17} /><input
              type="search"
              placeholder="Cari aplikasi atau ID paket"
              aria-label="Cari aplikasi"
              bind:value={query}
            /></label
          >
          <label class="sorting"
            ><SlidersHorizontal size={16} /><select aria-label="Urutkan" bind:value={order}
              ><option value="recommended">Tinjauan dulu</option><option value="name"
                >Nama A–Z</option
              ><option value="memory">RAM tertinggi</option></select
            ></label
          >
        </section>
        <div class="chips">
          {#each filters as f}<button class={{ chosen: filter === f }} onclick={() => (filter = f)}
              >{f}</button
            >{/each}<span>{subset.length} paket</span>
        </div>
        <article class="inventory">
          <div class="tabhead">
            <span>Nama / ID paket</span><span>Asal</span><span>Status</span><span>RAM · PSS</span
            ><span></span>
          </div>
          {#each subset as a (a.id)}
            <button class="tabrow" onclick={() => show(a)}>
              <span class="flex items-center gap-3 min-w-0"
                >{@render icon(a)}<span class="appname"
                  ><b class="cut">{label(a)}</b><span class="cut"
                    >{mark(a, marks) || (label(a) === a.id ? 'Versi ' + a.version : a.id)}</span
                  ></span
                ></span
              >
              <span>{a.system ? 'Sistem' : 'Pengguna'}</span><span>{@render tag(a)}</span><span
                class="measure">{mib(a.pss)}</span
              ><ChevronRight size={15} />
            </button>
          {:else}<div class="empty">
              Tidak ada paket yang cocok. <button class="link" onclick={() => browse()}
                >Reset filter</button
              >
            </div>
          {/each}
        </article>
      {:else if page === 4}
        {#key d.ms}
          <Simulate {d} {saved} {marks} {blocked} {chosen} bind:working />
        {/key}
      {:else if page === 2}
        <article class="graph">
          <div class="paneltitle">
            <h3>RAM tersedia <small>MiB</small></h3>
            <button class="btn ghost" onclick={monitor} disabled={(busy && !auto) || working}
              >{#if auto}<Square size={14} /> Hentikan{:else}<Timer size={16} /> Ukur 5 sampel{/if}</button
            >
          </div>
          <div class="metrics">
            <div><span>Saat ini</span><b>{mib(d.available)}</b></div>
            <div>
              <span>Median · {chartRows.slice(0, 20).length} sampel</span><b
                >{mib(median(chartRows.slice(0, 20).map((r) => r.available)))}</b
              >
            </div>
            <div>
              <span>PSS tinjauan · {d.seen}/{watch.length} terlihat</span><b>{mib(d.selected)}</b>
            </div>
          </div>
          <Chart rows={chartRows} />
          <div class="caption">
            {#if series.length}{series.length}/5 sampel · 30 detik · {mib(
                Math.min(...series.map((r) => r.available)),
              )} – {mib(Math.max(...series.map((r) => r.available)))}{#if !auto}<button
                  class="link"
                  onclick={() => {
                    series = [];
                    notice = '';
                  }}>Lihat riwayat grafik</button
                >{/if}{:else}Maksimal 20 pembacaan terakhir, berdasarkan urutan pindai.{/if}
          </div>
        </article>
        {#if !auto}<Compare {d} {blocked} bind:working />{/if}
        {#if notice}<div class="note"><CheckCheck size={16} />{notice}</div>{/if}
        <div class="columns equal">
          <article class="memtop">
            <div class="paneltitle">
              <h3>Proses terukur</h3>
              <button class="link" onclick={() => browse('Semua', 'memory')}
                >Semua <ArrowRight size={15} /></button
              >
            </div>
            {@render ramList(active.slice(0, 5))}
          </article>
          <article class="insight">
            <h3><CircleHelp size={18} /> Membaca hasil</h3>
            <p>
              <b>RAM tersedia</b> adalah perkiraan memori yang bisa dipakai aplikasi, termasuk sebagian
              cache yang bisa dilepas.
            </p>
            <p>
              <b>PSS</b> membagi pemakaian memori bersama secara proporsional. Proses yang tidak terlihat
              atau berbagi UID tidak diberi angka nol.
            </p>
            <p>
              Perubahan memori selama pemantauan belum menunjukkan penghematan. Aplikasi di HP tidak
              diubah.
            </p>
          </article>
        </div>
      {:else}
        <div class="line histintro">
          <b>{d.model} · {history.length} pemindaian</b><span
            >{saved ? '100 terbaru · PostgreSQL lokal' : 'Selama sesi ini'}</span
          >
        </div>
        <article class="inventory hist">
          <div class="tabhead">
            <span>Waktu</span><span>Paket</span><span>Nonaktif</span><span>RAM tersedia</span><span
              >PSS tinjauan</span
            >
          </div>
          {#each history as row}
            <div class="tabrow">
              <b>{clock(row.ms, true)}</b><span>{row.packages}</span><span>{row.disabled}</span
              ><span>{mib(row.available)}</span><span>{mib(row.selected)}</span>
            </div>
          {/each}
        </article>
        <div class="caption">
          <LockKeyhole size={15} /> Riwayat berisi angka ringkasan. Identitas perangkat disamarkan dan
          isi SMS tidak disimpan.
        </div>
      {/if}
    {:else}
      <article class="waiting">
        <div class="usbicon">
          {#if busy}<ScanSearch size={38} />{:else}<Smartphone size={38} />{/if}
        </div>
        <h2>{busy ? 'Memeriksa Redmi A2' : 'Periksa sambungan HP'}</h2>
        <p>
          {busy ? 'Membaca daftar paket dan mengukur RAM. Biarkan kabel USB terhubung.' : offline}
        </p>
        {#if busy}<div class="loading"><i></i></div>{:else}<button class="btn" onclick={scan}
            ><RefreshCw size={16} /> Coba lagi</button
          >{/if}
      </article>
    {/if}
  </main>
</div>

<dialog bind:this={dialog} onclose={() => (detail = null)}>
  {#if detail}
    <div class="paneltitle">
      <h3>Detail paket</h3>
      <button class="iconbtn" aria-label="Tutup" onclick={() => dialog.close()}
        ><X size={18} /></button
      >
    </div>
    <div class="dialogapp">
      {@render icon(detail)}
      <div>
        <h2>{label(detail)}</h2>
        <p>{detail.id}</p>
      </div>
    </div>
    <div class="statuspanel">
      <div class="line"><span>Peran dan tinjauan</span>{@render tag(detail)}</div>
      <div class="line">
        <span>Status paket</span><b>{detail.disabled ? 'Nonaktif' : 'Diaktifkan'}</b>
      </div>
      <div class="line"><span>Asal</span><b>{detail.system ? 'Sistem' : 'Pengguna'}</b></div>
      <div class="line"><span>Kode versi</span><b>{detail.version || '—'}</b></div>
      <div class="line">
        <span>RAM · PSS</span><b
          >{detail.shared
            ? 'UID bersama'
            : detail.pss == null
              ? 'Tidak teramati'
              : mib(detail.pss)}</b
        >
      </div>
    </div>
    <div class="note"><Info size={17} />{detail.reason || desc(detail)}</div>
    <div class="phase detailoptions">
      <div class="line"><span>Izin notifikasi</span><b>{notification(detail)}</b></div>
      <label
        >Penanda pribadi
        <select
          aria-label="Penanda pribadi"
          disabled={blocked || !saved}
          value={marks.keep.includes(detail.id)
            ? 'keep'
            : marks.suggested.includes(detail.id)
              ? 'suggested'
              : 'clear'}
          onchange={(e) => detail && changeMark(e.currentTarget.value, detail.id)}
        >
          <option value="clear">Ikuti aturan katalog</option><option value="keep"
            >Wajib berfungsi</option
          ><option value="suggested">Diduga rekomendasi</option>
        </select>
      </label>
      <p>
        Diduga rekomendasi hanya penanda untuk pemeriksaan manual. Perlindungan aplikasi pengguna
        tetap berlaku.
      </p>
      {#if markNote}<p role="status">{markNote}</p>{/if}
      <button class="btn ghost" disabled={blocked} onclick={() => detail && review(detail.id)}
        >Lihat risiko dan simulasi</button
      >
    </div>
    <div class="caption">
      <LockKeyhole size={14} /> Hanya baca · tidak ada tindakan pada perangkat.
    </div>
  {/if}
</dialog>
