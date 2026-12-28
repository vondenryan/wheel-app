<script lang="ts">
  import Icon from '../lib/Icon.svelte'
  import { pedals } from '../lib/pedals'
  import { store } from '../lib/store.svelte'
  import Title from '../lib/Title.svelte'

  const connected = $derived(store.status!.connected)
  const input = $derived(store.input.state)
  const holes = [[-19, 21], [19, 21], [0, 43], [-19, 65], [19, 65], [0, 87], [-19, 109], [19, 109]]
  // O teste é local a esta tela. Não altera a calibração nem grava o histórico.
  let peaks = $state({ clutch: 0, brake: 0, throttle: 0 })
  $effect(() => {
    for (const { key } of pedals) {
      peaks[key] = connected ? Math.max(peaks[key], input[key]) : 0
    }
  })

  function reset() {
    for (const { key } of pedals) peaks[key] = input[key]
  }
</script>

<div class="workspace">
  <section class="visual">
    <Title title="Pedais" />
    <div class="stage">
      <svg viewBox="0 0 600 480" role="img" aria-label="Posição dos pedais">
        <defs>
          <linearGradient id="steel" x2=".9" y2=".45">
            <stop stop-color="#919ca9" /><stop offset=".32" stop-color="#eef3f8" />
            <stop offset=".62" stop-color="#c0c8d2" /><stop offset=".86" stop-color="#8b919c" />
            <stop offset="1" stop-color="#bac2cf" />
          </linearGradient>
          <linearGradient id="tray" x2="0" y2="1">
            <stop stop-color="#383f4b" /><stop offset=".18" stop-color="#20252d" /><stop offset=".84" stop-color="#11141a" /><stop offset="1" stop-color="#0a0b10" />
          </linearGradient>
          <pattern id="ridges" width="5" height="4" patternUnits="userSpaceOnUse">
            <path stroke="#000" stroke-width="1.5" d="M0 1H5" />
          </pattern>
        </defs>
        <path fill="url(#tray)" stroke="#444b57" stroke-width="2" d="M68 302H532l36 142q2 16-16 16H48q-18 0-16-16Z" />
        <rect x="66" y="363" width="468" height="75" rx="12" fill="#191c22" stroke="#070a0e" stroke-width="3"/>
        <rect x="66" y="363" width="468" height="75" rx="12" fill="url(#ridges)" opacity=".6" />
        {#each pedals as p, i (p.key)}
          {const value = $derived(connected ? input[p.key] : 0)}
          {const w = $derived(p.key === 'throttle' ? 78 : 88)}
          <g transform="translate({135 + 165 * i} 0)">
            <text y="35" fill={p.color}>{p.name}</text>
            {#each { length: 20 } as _, j}
              <path stroke={j < value * 20 ? p.color : '#343e4d'} stroke-width="3.5" d="M-34 {148 - j * 5}h68" />
            {/each}
            <rect x="-45" y="309" width="90" height="33" rx="8" fill="#07090b" stroke="#4a5362" />
            <rect x="-15" y="235" width="30" height="98" fill="url(#steel)" stroke="#07080c" stroke-width="4" />
            <g transform="translate(0 {170 + value * 26})">
              <rect x={-w/2} y="5" width={w} height="132" rx="13" fill="#10141b" stroke="#090a0c" stroke-width="5" />
              <rect x={-w/2} width={w} height="132" rx="13" fill="url(#steel)" stroke={value > .02 ? p.color : '#dee4eb'} stroke-width="2" />
              <rect x={-w/2} width={w} height="132" rx="13" fill="url(#ridges)" opacity=".07" />
              {#each holes as [hx, hy]}
                <circle cx={hx} cy={hy} r="7.5" fill="#141820" stroke="#f0f2f4" stroke-width="1.4" />
                <circle cx={hx} cy={hy} r="5" fill="#06080a" />
              {/each}
            </g>
          </g>
        {/each}
      </svg>
    </div>
  </section>
  <section class="surface stack">
    <h2 class="section-title"><Icon name="pedals" />Teste dos pedais</h2>
    <p class="hint">Pressione e solte cada pedal. Confira se chega a 100% e volta a 0%.</p>
    <table>
      <thead><tr><th>Pedal</th><th>Atual</th><th>Máximo</th></tr></thead>
      <tbody>
        {#each pedals as p (p.key)}
          <tr>
            <th scope="row">{p.name}</th>
            <td>{connected ? Math.round(input[p.key] * 100) + '%' : '—'}</td>
            <td class={{ complete: peaks[p.key] === 1 }}>
              {connected ? Math.round(peaks[p.key] * 100) + '%' : '—'}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
    <button class="btn" disabled={!connected || !Object.values(peaks).some(Boolean)} onclick={reset}>Zerar máximos</button>
  </section>
</div>

<style>
  .stage { position: relative; min-height: 0; flex: 1; background: radial-gradient(ellipse closest-side, #1c2c46, transparent); }
  .stage svg { position: absolute; inset: 0; width: 100%; height: 100%; padding: 1rem; }
  text { font-size: 18px; font-weight: 500; text-anchor: middle; }
  .surface { align-self: center; padding: var(--inset); }
  table { width: 100%; border-collapse: collapse; text-align: right; font-variant-numeric: tabular-nums; }
  th, td { padding-block: .8rem; font-weight: 480; }
  th:first-child { text-align: left; }
  thead { color: var(--soft); font-size: .89rem; }
  tr { border-bottom: 1px solid var(--line); }
  .complete { color: var(--green); }
  @media (max-width: 880px) {
    .stage { flex: auto; aspect-ratio: 600 / 480; }
    .stage svg { padding: 0; }
    text { font-size: 23px; }
  }
</style>
