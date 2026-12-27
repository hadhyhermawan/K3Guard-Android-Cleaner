<script lang="ts">
  import { tick } from 'svelte';
  import { untrack } from 'svelte';
  import Lock from '@lucide/svelte/icons/lock-keyhole';
  import Flask from '@lucide/svelte/icons/flask-conical';
  import Check from '@lucide/svelte/icons/shield-check';
  import Arrow from '@lucide/svelte/icons/arrow-right';
  import { bridge, label, notification, mark, risk, mib, type Phone, type Marks } from './data';
  let {
    d,
    marks,
    saved,
    blocked,
    chosen,
    working = $bindable(),
  }: {
    d: Phone;
    marks: Marks;
    saved: boolean;
    blocked: boolean;
    chosen: string;
    working: boolean;
  } = $props();
  let list = $derived(
    d.apps
      .filter((a) => a.focus || marks.suggested.includes(a.id) || a.id === chosen)
      .sort(
        (a, b) =>
          Number(b.eligible) - Number(a.eligible) ||
          Number(b.notification === 'fixed') - Number(a.notification === 'fixed') ||
          Number(a.disabled) - Number(b.disabled),
      ),
  );
  let selected = $state(untrack(() => chosen)),
    unused = $state(false),
    result = $state(''),
    error = $state(''),
    ticket = $state(0),
    modal: HTMLDialogElement;
  let a = $derived(list.find((x) => x.id === selected) ?? list[0]);
  let eligible = $derived(list.filter((x) => risk(x, marks) === 'Bisa disimulasikan'));
  let possible = $derived(a && eligible.includes(a) && saved);
  let initial = $derived(
    a?.initial === 0
      ? 'Bawaan'
      : a?.initial === 1
        ? 'Aktif eksplisit'
        : a?.disabled
          ? 'Nonaktif'
          : 'Belum terbaca',
  );
  function pick(id: string) {
    selected = id;
    unused = false;
    result = '';
    error = '';
  }
  async function prepare() {
    if (!possible || !unused || blocked) return;
    working = true;
    error = result = '';
    try {
      const t = await bridge<{ ticket: number }>('prepare', {
        scan: d.ms,
        package: a.id,
        days: 0,
        unused,
      });
      ticket = t.ticket;
      await tick();
      modal.showModal();
    } catch (e) {
      error = String(e);
      working = false;
    }
  }
  async function decide(accept: boolean) {
    const n = ticket;
    if (!n) return;
    ticket = 0;
    modal.close();
    try {
      const response = await bridge<{ kind: string; data: string }>('decide', {
        ticket: n,
        accept,
      });
      if (response.kind === 'Simulation') result = response.data;
    } catch (e) {
      error = String(e);
    } finally {
      working = false;
      unused = false;
    }
  }
  async function example() {
    working = true;
    error = result = '';
    unused = false;
    try {
      result = 'Contoh sintetis · ' + (await bridge<string>('demo_simulation'));
    } catch (e) {
      error = String(e);
    } finally {
      working = false;
    }
  }
</script>

<div class="phase">
  <article class="phasebar">
    <Flask size={24} />
    <div>
      <h3>Katalog risiko <span class="tag">v2 · Redmi A2</span></h3>
      <p>Aturan lokal K3G-ACN-001 · Android 13 · pengguna 0</p>
    </div>
    <div class="bigcount">{eligible.length}<small>layak disimulasikan</small></div>
  </article>
  <div class="phasegrid">
    <article class="ph-card">
      <div class="line">
        <h3>Paket tinjauan</h3>
        <span class="tag">{list.length}</span>
      </div>
      <p>Pilih paket di bawah atau buka detail di menu Aplikasi.</p>
      <div class="picklist">
        {#each list as item (item.id)}
          <button
            class={{ chosen: a.id === item.id }}
            disabled={blocked}
            onclick={() => pick(item.id)}
          >
            <span class="cut"
              >{label(item)}<small>{mark(item, marks) || risk(item, marks)}</small></span
            >
            {#if item.protected || marks.keep.includes(item.id)}<Lock size={15} />{:else}<Arrow
                size={15}
              />{/if}
          </button>
        {:else}<p>Tidak ada paket katalog pada perangkat ini.</p>{/each}
      </div>
    </article>
    <article class="ph-card">
      {#if a}
        <div class="line">
          <h3>{label(a)}</h3>
          <span class={['tag', { g: a.protected, warn: !a.disabled && !possible && !a.protected }]}
            >{risk(a, marks)}</span
          >
        </div>
        <p class="mono">{a.id} · v{a.version || '?'}</p>
        <div class="specgrid">
          <div>Perangkat<b>{d.model} · {d.code}</b></div>
          <div>Status awal<b>{initial}</b></div>
          <div>Izin notifikasi<b>{notification(a)}</b></div>
          <div>PSS sekarang<b>{mib(a.pss)}</b></div>
        </div>
        <div class="noticebox">
          <Check size={17} /><span
            >{marks.keep.includes(a.id)
              ? 'Pemilik mewajibkan aplikasi ini tetap berfungsi.'
              : a.reason}</span
          >
        </div>
        <h4>Dampak yang perlu dipertimbangkan</h4>
        <p>{a.impact}</p>
        <h4>Rencana pemulihan</h4>
        <p>
          {possible
            ? 'Kembalikan ke status ' +
              initial.toLowerCase() +
              ', baca ulang versi dan status, lalu uji fungsi utama.'
            : 'Pertahankan kondisi awal. Tidak ada perubahan yang harus dipulihkan.'}
        </p>
        {#if possible}
          <label class="consent"
            ><input type="checkbox" bind:checked={unused} disabled={blocked} />Saya tidak
            menggunakan fitur ini.</label
          >
          <button class="btn" disabled={blocked || !unused} onclick={prepare}
            ><Flask size={16} />Tinjau simulasi</button
          >
        {:else if !saved}<p>Riwayat lokal belum tersedia. Simulasi perangkat ditahan.</p>{/if}
      {/if}
      <div class="ph-foot">
        <p>Uji alur dengan data buatan, tanpa mengakses HP.</p>
        <button class="btn ghost" disabled={blocked} onclick={example}>Coba contoh sintetis</button>
      </div>
      {#if result}<div class="noticebox" role="status">{result}</div>{/if}
      {#if error}<div class="note alert" role="alert">{error}</div>{/if}
    </article>
  </div>
  <dialog
    bind:this={modal}
    oncancel={(e) => {
      e.preventDefault();
      decide(false);
    }}
  >
    {#if a}<div class="ph-card">
        <h3>Simulasi satu paket</h3>
        <p>{d.model} · pengguna 0 · {a.id} · versi {a.version}</p>
        <p>{initial} → nonaktif → {initial.toLowerCase()}. {a.impact}</p>
        <div class="noticebox">Hanya simulasi. Permintaan berlaku satu kali selama 90 detik.</div>
        <div class="ph-actions">
          <button class="btn ghost" onclick={() => decide(false)}>Batal</button><button
            class="btn"
            onclick={() => decide(true)}>Jalankan simulasi</button
          >
        </div>
      </div>{/if}
  </dialog>
</div>
