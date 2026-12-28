<script lang="ts">
  import DeviceArt from './DeviceArt.svelte'
  import Icon from './Icon.svelte'
  import { keyLabel } from './keys'
  import { VIEWS, type View } from './layout'
  import { store } from './store.svelte'

  type Props = {
    linked: string[]
    onpick: (id: string) => void
    ondropkey: (id: string, code: string) => void
  }
  let { linked, onpick, ondropkey }: Props = $props()
  let view = $state<View>('wheel')
  let hover = $state<string | null>(null)
  const layout = $derived(VIEWS[view])
  const pressed = $derived(store.input.state.pressed)
  const active = (id: string) => id === hover || pressed.includes(id) || linked.includes(id)
  const short: Record<string, string> = {
    'g920/dpad-up': '↑  Cima', 'g920/dpad-down': '↓  Baixo',
    'g920/dpad-left': '←  Esquerda', 'g920/dpad-right': '→  Direita',
    'g920/paddle-left': 'LB', 'g920/paddle-right': 'RB',
  }

  // Mostra o desenho em que está o botão recém-escolhido no volante ou no câmbio.
  $effect(() => {
    const last = store.tab === 'buttons' ? store.selected : store.draft?.controls.at(-1)
    if (last) view = last in VIEWS.shifter.spots ? 'shifter' : 'wheel'
  })

  // As linhas ligam elementos de tamanhos variáveis, então saem da posição real na tela.
  let stage = $state<HTMLElement>()
  let art = $state<HTMLElement>()
  let width = $state(0)
  let height = $state(0)
  let lines = $state<{ id: string; d: string }[]>([])
  /** Botões do desenho: as linhas passam por trás deles. */
  let holes = $state<{ x: number; y: number; r: number }[]>([])
  $effect(() => {
    void [width, height]
    if (!stage || !art) return
    const box = stage.getBoundingClientRect()
    const a = art.getBoundingClientRect()
    const side = Math.min(a.width, a.height)
    const ox = a.left - box.left + (a.width - side) / 2
    const oy = a.top - box.top + (a.height - side) / 2
    const spots = layout.spots
    holes = Object.values(spots).map((s) => ({ x: ox + (s.x * side) / 400, y: oy + (s.y * side) / 400, r: (s.r * side) / 400 }))
    lines = [...stage.querySelectorAll<HTMLElement>('[data-control]')].map((el) => {
      const id = el.dataset.control!
      const r = el.getBoundingClientRect()
      const left = el.closest('.left') !== null
      const x = (left ? r.right : r.left) - box.left
      const y = r.top + r.height / 2 - box.top
      const s = spots[id]
      const tx = ox + (s.x * side) / 400
      const ty = oy + (s.y * side) / 400
      const reach = (s.r * side) / 400 / Math.max(1, Math.hypot(tx - x, ty - y))
      return { id, d: `M${x} ${y} H${x + (left ? 10 : -10)} L${tx - (tx - x) * reach} ${ty - (ty - y) * reach}` }
    })
  })
</script>

<div class="stage" bind:this={stage} bind:clientWidth={width} bind:clientHeight={height}>
  <svg class="lines" aria-hidden="true">
    <mask id="behind" maskUnits="userSpaceOnUse" x="0" y="0" {width} {height}>
      <rect {width} {height} fill="#fff" />
      {#each holes as h, i (i)}<circle cx={h.x} cy={h.y} r={h.r} fill="#000" />{/each}
    </mask>
    <g mask="url(#behind)">
      {#each lines as l (l.id)}
        {#if active(l.id)}
          <path class={{ hot: active(l.id) }} d={l.d} />
        {/if}
      {/each}
    </g>
  </svg>
  {@render callouts('left')}
  <div class="art" bind:this={art}>
    <DeviceArt {view} {pressed} {linked} {onpick} ondropkey={store.tab === 'buttons' ? ondropkey : undefined} />
  </div>
  {@render callouts('right')}
</div>

<div class="segmented views" role="group" aria-label="Dispositivo">
  {#each Object.entries(VIEWS) as [id, v] (id)}
    <button aria-pressed={view === id} onclick={() => (view = id as View)}>
      <Icon name={id === 'wheel' ? 'steering' : 'shifter'} size={18} />{v.name}
    </button>
  {/each}
</div>

{#snippet callouts(side: 'left' | 'right')}
  <ul class={['callouts', side]}>
    {#each layout[side] as id (id)}
      {const binding = $derived(store.single(id))}
      {const key = $derived(binding?.action.keys.map(keyLabel).join(' + '))}
      {const description = $derived(binding ? [binding.name, key].filter(Boolean).join(' · ') : 'Sem função')}
      <li>
        <button
          data-control={id}
          title="{store.label(id)} · {description}"
          aria-label="{store.label(id)}, {description}"
          aria-pressed={linked.includes(id)}
          class={{ hot: pressed.includes(id), linked: active(id), assigned: !!binding }}
          onmouseenter={() => (hover = id)} onmouseleave={() => (hover = null)}
          onfocus={() => (hover = id)} onblur={() => (hover = null)}
          onclick={() => onpick(id)}
          ondragover={(e) => store.tab === 'buttons' && e.preventDefault()}
          ondrop={(e) => {
            e.preventDefault()
            const code = e.dataTransfer?.getData('text/key')
            if (code) ondropkey(id, code)
          }}
        >
          <span class="control">{short[id] ?? store.label(id)}</span>
          {#if binding}
            <span class="key">{key}</span>
            {#if binding.name}<span class="name">{binding.name}</span>{/if}
          {:else}
            <Icon name="plus" size={15} />
          {/if}
        </button>
      </li>
    {/each}
  </ul>
{/snippet}

<style>
  .stage {
    position: relative; display: grid; flex: 1; min-height: 0;
    grid-template: minmax(0, 1fr) / 20% minmax(0, 1fr) 20%; gap: 12px;
    margin-block: 1rem; background: radial-gradient(ellipse closest-side, #1d314e, transparent);
  }
  .lines { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; z-index: 1; }
  .lines path { fill: none; stroke: #5780aacc; stroke-width: 1.3; }
  .lines .hot { stroke: var(--accent); stroke-width: 1.8; }
  .art { min-width: 0; min-height: 0; }
  .callouts { display: flex; flex-direction: column; justify-content: space-around; min-height: 0; }
  .callouts button {
    display: grid; align-items: center; grid-template-columns: minmax(0, auto) minmax(0, max-content);
    width: 100%; min-height: 40px; height: clamp(40px, 6.1vh, 60px); gap: 0 .35rem;
    padding: 3px .8rem; border: 1px solid transparent; background: #171b23;
    line-height: 1.2; color: #d7dfeb; font-size: .95rem; font-weight: 500;
  }
  .callouts :global(svg) { justify-self: end; color: #8492a8; }
  .callouts span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .key { justify-self: end; font-size: .87rem; color: var(--accent); }
  .name { grid-column: 1 / -1; font-weight: 400; color: var(--soft); font-size: .85rem; }
  .callouts .assigned { background: var(--tint); border-color: #2f5176; }
  .callouts .linked { border-color: var(--accent); background: var(--tint); }
  .linked :global(svg) { color: var(--accent); }
  .callouts .hot { background: var(--accent); color: var(--stage); }
  .hot span, .hot :global(svg) { color: inherit; }
  .views { align-self: center; background: var(--panel); }
  .views button { min-width: 118px; }
  @media (max-width: 1060px) {
    .callouts button { font-size: .87rem; padding-inline: .5rem; }
    .stage { gap: 6px; grid-template-columns: 21% minmax(0, 1fr) 21%; }
  }
  @media (max-width: 880px) {
    .stage { flex: auto; min-height: 415px; grid-template-columns: 23% minmax(0, 1fr) 23%; }
    .callouts button { height: 44px; }
  }
  @media (max-width: 550px) {
    .stage { grid-template: auto auto / repeat(2, minmax(0, 1fr)); gap: 10px; }
    .art { grid-row: 1; grid-column: 1 / -1; width: min(74%, 260px); aspect-ratio: 1; justify-self: center; }
    .callouts { gap: 5px; justify-content: start; }
    .lines { display: none; }
  }
</style>
