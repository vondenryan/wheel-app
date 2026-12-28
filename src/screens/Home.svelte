<script lang="ts">
  import Icon from '../lib/Icon.svelte'
  import PedalMeters from '../lib/PedalMeters.svelte'
  import { store } from '../lib/store.svelte'
  import Title from '../lib/Title.svelte'
  import WheelGauge from '../lib/WheelGauge.svelte'
  import WheelSettings from '../lib/WheelSettings.svelte'

  const profile = $derived(store.profile!)
  const status = $derived(store.status!)
  const applied = $derived(status.range === profile.wheel.range && status.strength === profile.wheel.strength)
  const singles = $derived(profile.bindings.filter((b) => b.controls.length === 1).length)
  const combos = $derived(profile.bindings.length - singles)

  function openControl(id?: string) {
    store.go('functions')
    store.openTab('buttons')
    store.selected = id ?? null
  }
</script>

<div class="workspace">
  <section class="visual">
    <Title title="Logitech G920" />
    <WheelGauge onopen={() => openControl()} onpick={openControl} />
  </section>

  <aside class="surface">
    <section>
      <h2 class="section-title"><Icon name="sliders" />Ajustes do volante</h2>
      <WheelSettings />
      {#if !status.connected || status.range === null || status.strength === null}
        <p class="hint">O volante receberá os ajustes quando estiver conectado.</p>
      {:else if !applied}
        <p class="hint">No volante agora, {status.range}° e {status.strength}% de força.</p>
      {:else}
        <p class="hint applied"><Icon name="check" size={16} />Ajustes aplicados</p>
      {/if}
    </section>
    <section>
      <div class="row">
        <h2 class="section-title"><Icon name="pedals" />Pedais</h2>
        <button class="link" onclick={() => store.go('pedals')}>Testar pedais<Icon name="chevron" size={15} /></button>
      </div>
      <PedalMeters />
    </section>
    <section>
      <p class="hint">
        {#if !profile.bindings.length}
          Clique em um botão no volante para atribuir uma tecla.
        {:else}
          {singles === 1 ? '1 botão mapeado' : singles + ' botões mapeados'} e {combos === 1 ? '1 combinação' : combos + ' combinações'}
        {/if}
      </p>
      <button class="btn primary" onclick={() => openControl()}>
        <Icon name="functions" size={20} />Configurar botões
      </button>
    </section>
  </aside>
</div>

<style>
  aside { align-self: center; padding-inline: var(--inset); }
  section:not(.visual) { display: grid; gap: clamp(14px, 2.5vh, 28px); padding-block: clamp(22px, 3.5vh, 38px); }
  section + section { border-top: 1px solid var(--line); }
  .row, .link, .applied { display: flex; align-items: center; gap: .4rem; }
  .row { justify-content: space-between; }
  .link { font-size: .92rem; color: var(--accent); }
  .link:hover { color: var(--text); }
  .applied { margin-top: -.65rem; }
  .applied :global(svg) { color: var(--green); }
  .btn { min-height: 44px; }
  @media (max-height: 710px) {
    section:not(.visual) { padding-block: 16px; gap: 12px; }
    .btn { min-height: 40px; }
  }
</style>
