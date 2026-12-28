<script lang="ts">
  import { VIEWS, type View } from './layout'
  import wheel from './wheel.svg'
  import { store } from './store.svelte'

  type Props = {
    view?: View
    angle?: number
    pressed?: string[]
    linked?: string[]
    onopen?: () => void
    onpick?: (id: string) => void
    ondropkey?: (id: string, code: string) => void
  }
  let { view = 'wheel', angle = 0, pressed = [], linked = [], onopen, onpick, ondropkey }: Props = $props()

  const spots = $derived(VIEWS[view].spots)
  const points = $derived(linked.map((id) => spots[id]).filter(Boolean))
</script>

<!-- As etiquetas também oferecem acesso aos botões pelo teclado. -->
<svg viewBox="0 0 400 400" aria-hidden="true">
  <defs>
    <linearGradient id="button" x2="0" y2="1">
      <stop stop-color="#343941" /><stop offset=".4" stop-color="#141619" /><stop offset="1" stop-color="#050609" />
    </linearGradient>
    <linearGradient id="bevel" x2=".25" y2="1">
      <stop stop-color="#a5aebc" /><stop offset=".5" stop-color="#3d414a" /><stop offset="1" stop-color="#1e222b" />
    </linearGradient>
  </defs>
  <g transform="rotate({angle} 200 200)">
    {#if view === 'wheel'}
      {#if onopen}
        <!-- O botão "Configurar botões" oferece a mesma navegação pelo teclado. -->
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
        <circle cx="200" cy="200" r="186" fill="transparent" class="pickable" onclick={onopen}>
          <title>Configurar botões</title>
        </circle>
      {/if}
      <image href={wheel} width="400" height="400" pointer-events="none" />
    {:else}
      <rect x="70" y="50" width="260" height="300" rx="44" fill="url(#button)" stroke="url(#bevel)" stroke-width="2" />
      <rect x="92" y="82" width="216" height="226" rx="20" fill="#191c22" stroke="#3c424d" />
      {#each ['#454e5a', '#07090e'] as stroke, i}
        <path fill="none" {stroke} stroke-width={18 - i * 2} stroke-linecap="round" stroke-linejoin="round"
          d="M125 125 V265 M175 125 V265 M225 125 V265 M125 195 H275 V265" />
      {/each}
    {/if}

    {#if points.length > 1}
      <polyline class="link" points={points.map((s) => `${s.x},${s.y}`).join(' ')} />
    {/if}
    {#each Object.entries(spots) as [id, s] (id)}
      {const bare = $derived(id.includes('dpad') || id.includes('paddle'))}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <g class={['spot', { bare, pickable: !!onpick, on: pressed.includes(id), linked: linked.includes(id) }]}
        onclick={() => onpick?.(id)}
        ondragover={(e) => ondropkey && e.preventDefault()}
        ondrop={(e) => {
          e.preventDefault()
          const code = e.dataTransfer?.getData('text/key')
          if (code) ondropkey?.(id, code)
        }}>
        {#if onpick}<title>{store.label(id)}</title>{/if}
        {#if !bare}
          <circle cx={s.x} cy={s.y} r={s.r + 1.6} fill="#030405" />
        {/if}
        <circle class="top" cx={s.x} cy={s.y} r={s.r} />
        {#if id === 'g920/xbox'}
          <path fill="#eee" d="M192 295Q200 308 208 295A9.5 9.5 0 0 1 207 306Q200 292 193 306A9.5 9.5 0 0 1 192 295Z" />
          <path fill="#eee" d="M193 294q7-7 14 0l-7 3zm1 13 6-6 6 6q-6 5-12 0Z" />
        {:else if id === 'g920/view'}
          <path class="glyph" d="M124 209 h5.5 v5.5 h-5.5 Z M129.5 211.5 h2.5 v5.5 h-5.5 v-2.5" />
        {:else if id === 'g920/menu'}
          <path class="glyph" d="M268 210 h8 M268 213 h8 M268 216 h8" />
        {/if}
        <text x={s.x} y={s.y} fill={s.color ?? '#e6e6e6'} style:font-size="{s.text.length > 2 ? 8 : s.r * (bare ? .84 : 1.18)}px">{s.text}</text>
      </g>
    {/each}
  </g>
</svg>

<style>
  svg { width: 100%; height: 100%; }
  .top { fill: url(#button); stroke: url(#bevel); stroke-width: 1; }
  .bare .top { fill: transparent; stroke: transparent; }
  .spot text { text-anchor: middle; dominant-baseline: central; font-weight: 640; pointer-events: none; }
  .spot path { pointer-events: none; }
  .glyph { fill: none; stroke: #e6e6e6; stroke-width: 1.2; stroke-linecap: round; }
  .pickable { cursor: pointer; }
  .pickable:hover .top { stroke: #fff; stroke-width: 2; }
  .linked .top { stroke: var(--accent); stroke-width: 3; }
  .on .top { fill: var(--accent); stroke: var(--accent); }
  .on text { fill: #001822; }
  .on .glyph { stroke: #001822; }
  .link { fill: none; stroke: var(--accent); stroke-width: 3; stroke-linejoin: round; pointer-events: none; }
</style>
