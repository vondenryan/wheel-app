<script lang="ts">
  import DeviceArt from './DeviceArt.svelte'
  import { store } from './store.svelte'

  let { onopen, onpick }: { onopen?: () => void; onpick?: (id: string) => void } = $props()
  const connected = $derived(store.status!.connected)
  const range = $derived(store.status!.range ?? store.profile!.wheel.range)
  const steering = $derived(connected ? store.input.state.steering : 0)
  const angle = $derived(Math.round((steering * range) / 2))

  // Cada extremo representa um batente, mesmo em perfis com mais de uma volta.
  const sweep = 126
  const ticks = Array.from({ length: 101 }, (_, i) => i - 50)
  const lit = (n: number) => connected && (steering >= 0 ? n >= 0 && n <= steering * 50 : n <= 0 && n >= steering * 50)
</script>

<div class={['gauge', { offline: !connected }]}>
  <svg viewBox="0 0 600 540" role="img" aria-label={connected ? `Ângulo do volante, ${angle} graus` : 'Volante desconectado'}>
    <g transform="translate(300 255)">
      {#each ticks as n}
        <path class={{ major: n % 5 === 0, lit: lit(n) }}
          transform="rotate({n * sweep / 50})" d="M0 -225V{n % 5 === 0 ? -240 : -232}" />
      {/each}
      <path class="pointer" transform="rotate({steering * sweep})" d="M-5 -249h10l-5 7Z" />
    </g>
    <text x="101" y="421">−{range / 2}°</text>
    <text x="499" y="421">+{range / 2}°</text>
    <svg x="78" y="33" width="444" height="444">
      <DeviceArt {onopen} {onpick} {angle} pressed={connected ? store.input.state.pressed : []} />
    </svg>
    <text class="angle" x="300" y="506">{connected ? angle + '°' : '—'}</text>
    <text class="caption" x="300" y="531">Ângulo atual</text>
  </svg>
</div>

<style>
  .gauge { flex: 1; position: relative; min-height: 0; margin-top: .75rem; isolation: isolate; }
  .gauge::before, .gauge::after { content: ''; position: absolute; inset: 0; z-index: -1; }
  .gauge::before { background: radial-gradient(ellipse 49% 46% at 50% 47%, #20334d 0%, #162337 48%, transparent); }
  .gauge::after { background: radial-gradient(#799acc36 .8px, transparent 1px) center / 18px 18px; mask-image: radial-gradient(ellipse closest-side, black 40%, transparent); }
  .gauge > svg { position: absolute; width: 100%; height: 100%; }
  path { stroke: #4b576c; stroke-width: 1.45; }
  .major { stroke: #7e8fa7; stroke-width: 2; }
  .lit { stroke: var(--accent); stroke-width: 3.5; }
  .pointer { stroke: none; fill: var(--accent); }
  text { fill: #a5b2c6; text-anchor: middle; font-size: 14px; font-variant-numeric: tabular-nums; }
  .angle { fill: var(--text); font-weight: 600; font-size: 40px; letter-spacing: -.02em; }
  .caption { font-size: 16px; }
  .offline { opacity: .6; filter: grayscale(.8); }
  @media (max-width: 880px) {
    .gauge { flex: auto; aspect-ratio: 600 / 540; }
    .caption, text { font-size: 21px; }
    .angle { font-size: 44px; }
  }
</style>
