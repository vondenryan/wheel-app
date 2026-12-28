<script lang="ts">
  import { store } from './store.svelte'
  import { pedals } from './pedals'
</script>

<div class="meters">
  {#each pedals as pedal (pedal.key)}
    {const value = $derived(store.status!.connected ? Math.round(store.input.state[pedal.key] * 100) : 0)}
    <div class="meter" style:--color={pedal.color}>
      <span>{pedal.name}</span>
      <div class="track"><div style:width="{value}%"></div></div>
      <strong class={{ active: value > 0 }}>{store.status!.connected ? value + '%' : '—'}</strong>
    </div>
  {/each}
</div>

<style>
  .meters { display: grid; gap: clamp(10px, 1.7vh, 19px); }
  .meter { display: grid; grid-template-columns: 5.6rem minmax(0,1fr) 2.8rem; align-items: center; gap: .8rem; }
  .track { height: 9px; background: #343c4b; border-radius: 3px; overflow: hidden; mask-image: repeating-linear-gradient(90deg, #000 0 calc(5% - 2px), transparent calc(5% - 2px) 5%); }
  .track div { height: 100%; background: var(--color); }
  strong { font-weight: 550; text-align: right; font-variant-numeric: tabular-nums; }
  strong.active { color: var(--color); }
</style>
