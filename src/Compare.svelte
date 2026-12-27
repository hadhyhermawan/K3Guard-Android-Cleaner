<script lang="ts">
  import Download from '@lucide/svelte/icons/download';
  import { bridge, mib, clock, label, type Phone } from './data';
  type Stats = { median: number | null; valid: number; low: number | null; high: number | null };
  type Report = {
    groups: { start: number; end: number; n: number; system: Stats; package: Stats }[];
    system_delta: number | null;
    pss_drop: number | null;
    path: string | null;
  };
  let {
    d,
    blocked,
    working = $bindable(),
  }: { d: Phone; blocked: boolean; working: boolean } = $props();
  let id = $state(''),
    report = $state.raw<Report>(),
    error = $state(''),
    timestamp = $state(0);
  let items = $derived(
    d.apps
      .slice()
      .sort((a, b) => Number(b.focus) - Number(a.focus) || label(a).localeCompare(label(b))),
  );
  let target = $derived(items.find((a) => a.id === id) ?? items[0]);
  async function show(save: boolean) {
    if (blocked || !target) return;
    working = true;
    error = '';
    report = undefined;
    try {
      timestamp = d.ms;
      report = await bridge<Report>('ram_report', { scan: d.ms, package: target.id, export: save });
    } catch (e) {
      error = String(e);
    } finally {
      working = false;
    }
  }
</script>

<article class="phase ph-card compare">
  <div class="line">
    <h3>Perbandingan per paket</h3>
    <span class="tag">Dua sesi terakhir</span>
  </div>
  <p>
    Ukur 5 sampel dua kali dalam kondisi setara. Jeda 30 detik per sampel. Sesi aktif tersimpan di
    memori selama HP yang sama tersambung. Tanpa sesi, laporan memakai pemindaian terakhir.
  </p>
  <div class="ph-actions">
    <select
      aria-label="Paket laporan"
      value={target?.id}
      disabled={blocked}
      onchange={(e) => {
        id = e.currentTarget.value;
        report = undefined;
      }}
    >
      {#each items as item}<option value={item.id}>{label(item)}</option>{/each}
    </select>
    <button class="btn ghost" disabled={blocked} onclick={() => show(false)}>Lihat laporan</button>
    <button class="btn ghost" disabled={blocked} onclick={() => show(true)}
      ><Download size={15} />Ekspor MD + CSV</button
    >
  </div>
  {#if report && timestamp === d.ms}
    {#each report.groups as group, i}
      <h4>Sesi {i === 0 ? 'A' : 'B'} · {clock(group.start, true)} – {clock(group.end, true)}</h4>
      {#each [group.system, group.package] as metric, j}
        <div class="statline">
          <span>{j === 0 ? 'RAM tersedia' : 'PSS paket'}</span><span
            >{metric.valid}/{group.n} valid</span
          ><span>Median {mib(metric.median)}</span><span
            >{mib(metric.low)} – {mib(metric.high)}</span
          >
        </div>
      {/each}
    {/each}
    {#if report.groups.length === 2}<p>
        Perubahan RAM (B − A) <b>{mib(report.system_delta)}</b> · Penurunan PSS (A − B)
        <b>{mib(report.pss_drop)}</b>
      </p>{/if}
    <p>
      Selisih memerlukan lima sampel valid per sisi. Angka negatif tetap ditampilkan. Pengamatan ini
      belum membuktikan penghematan.
    </p>
    {#if report.path}<div class="noticebox mono" role="status">
        Disimpan di {report.path}.md dan .csv tanpa identitas HP atau nama paket.
      </div>{/if}
  {/if}
  {#if error}<p role="alert">{error}</p>{/if}
</article>
