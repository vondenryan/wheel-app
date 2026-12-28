<script lang="ts">
  import Slider from './Slider.svelte'
  import { store } from './store.svelte'

  const profile = $derived(store.profile!)
</script>

{#key profile.id}
  <Slider
    label="Rotação" min={40} max={900} step={10} unit="°"
    bind:value={profile.wheel.range} onsave={(v) => store.changeProfile((p) => (p.wheel.range = v))}
  />
  <Slider
    label="Força do volante" min={0} max={100} step={5} unit="%"
    bind:value={profile.wheel.strength} onsave={(v) => store.changeProfile((p) => (p.wheel.strength = v))}
  />
{/key}
