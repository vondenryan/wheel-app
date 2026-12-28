<script lang="ts">
  import { tick } from 'svelte'
  import ControlMap from '../lib/ControlMap.svelte'
  import Icon from '../lib/Icon.svelte'
  import Title from '../lib/Title.svelte'
  import KeyPicker from '../lib/KeyPicker.svelte'
  import { keyLabel } from '../lib/keys'
  import Slider from '../lib/Slider.svelte'
  import { store } from '../lib/store.svelte'
  import type { Binding } from '../lib/types'

  let { paused }: { paused: boolean } = $props()
  let hovered = $state<string | null>(null)

  const profile = $derived(store.profile!)
  const assigned = $derived(profile.bindings.filter(b => b.controls.length === 1))
  const combos = $derived(profile.bindings.filter((b) => b.controls.length > 1))
  const live = $derived(combos.find((b) => store.input.active.includes(b.id)))
  const linked = $derived(
    store.tab === 'buttons'
      ? (live?.controls ?? (store.selected ? [store.selected] : []))
      : (store.draft ?? live ?? combos.find((b) => b.id === hovered))?.controls ?? [],
  )
  const single = $derived(store.selected ? store.single(store.selected) : undefined)
  const isNew = $derived(!!store.draft && !store.target?.bindings.some((b) => b.id === store.draft!.id))
  const names = (b: Binding) => b.controls.map(store.label).join(' + ')
  const keys = (b: Binding) => b.action.keys.map(keyLabel).join(' + ')

  let body: HTMLElement
  let panel: HTMLElement
  let visual: HTMLElement
  const stacked = window.matchMedia('(max-width: 880px)')
  let pending = $state<string | null>(null)

  $effect(() => {
    void [profile.id, store.tab]
    pending = null
  })

  $effect(() => {
    void [store.selected, store.tab, store.draft?.id]
    body?.scrollTo(0, 0)
    if (stacked.matches && store.tab === 'buttons' && store.selected) {
      void tick().then(() => panel?.scrollIntoView({ block: 'start' }))
    }
  })

  function selectKey(code: string) {
    pending = pending === code ? null : code
    if (pending && stacked.matches) visual.scrollIntoView({ block: 'start' })
  }

  function pick(id: string) {
    if (pending && store.tab === 'buttons') {
      drop(id, pending)
      return
    }
    store.pick(id)
  }

  function drop(control: string, code: string) {
    if (store.tab !== 'buttons') return
    pending = null
    store.assign(control, [code])
  }
</script>

<div class="workspace">
  <section class="visual" bind:this={visual}>
    <div class="heading">
      <Title title="Botões" />
      {#if paused}<span role="status" class="hint">Envio de teclas pausado</span>{/if}
    </div>
    <ControlMap {linked} onpick={pick} ondropkey={drop} />
  </section>

  <aside class="panel surface" bind:this={panel}>
    <div class="segmented tabs" role="group" aria-label="Tipo de função">
      <button aria-pressed={store.tab === 'buttons'} onclick={() => store.openTab('buttons')}>Individuais</button>
      <button aria-pressed={store.tab === 'combos'} onclick={() => store.openTab('combos')}>Combinações</button>
    </div>
    <div class="body" bind:this={body}>
      {#if store.tab === 'buttons'}
        {#if store.selected}
          {const control = $derived(store.selected)}
          <div class="stack">
            <div class="row">
              <h2>{store.label(control)}</h2>
              <button class="finish" onclick={() => (store.selected = null)}>Concluir<Icon name="check" size={16} /></button>
            </div>
            {#key control}
              <KeyPicker keys={single?.action.keys ?? []} draggable onchoose={(k) => store.assign(control, k)} />
              {#if single}
                <div class="row name">
                  <label class="field">
                    <span class="label">Nome da função</span>
                    <input
                      type="text" value={single.name} placeholder="Opcional"
                      onkeydown={(e) => e.key === 'Enter' && e.currentTarget.blur()}
                      onchange={async (e) => {
                        const field = e.currentTarget
                        const { id, name: before } = single!
                        const name = field.value.trim()
                        const ok = await store.changeProfile((p) => {
                          const b = p.bindings.find((b) => b.id === id)
                          if (b) b.name = name
                        })
                        field.value = ok ? name : before
                      }}
                    />
                  </label>
                  <button class="icon-btn remove" aria-label="Remover função" title="Remover função" onclick={() => store.remove(single!.id)}>
                    <Icon name="trash" size={18} />
                  </button>
                </div>
              {/if}
              <p class="hint">Para editar outro botão, pressione-o no volante ou selecione-o no desenho.</p>
            {/key}
          </div>
        {:else}
          <div class="stack">
            <div class="instruction">
              {#if pending}
                <div class="row">
                  <span>Clique no botão que vai enviar <strong class="accent">{keyLabel(pending)}</strong>.</span>
                  <button class="icon-btn" aria-label="Cancelar seleção" onclick={() => (pending = null)}><Icon name="close" size={17} /></button>
                </div>
              {:else}
                <h2>Escolha um botão</h2>
                <p class="hint">Selecione um botão no desenho ou arraste uma tecla da lista até ele.</p>
              {/if}
            </div>
            <KeyPicker keys={pending ? [pending] : []} draggable showRecorder={false}
              onchoose={([code]) => selectKey(code)} />
            {#if assigned.length}
              <section class="assignments">
                <h3>Botões configurados</h3>
                {#each assigned as binding (binding.id)}
                  <button class="assignment" onclick={() => store.pick(binding.controls[0])}>
                    <span>{store.label(binding.controls[0])}</span>
                    <span class="hint">{binding.name}</span>
                    <span class="accent">{keys(binding)}</span>
                    <Icon name="chevron" size={15} />
                  </button>
                {/each}
              </section>
            {/if}
          </div>
        {/if}
      {:else if store.draft}
        <form class="stack" onsubmit={(e) => {
          e.preventDefault()
          if (store.draft && store.draft.controls.length >= 2 && store.draft.action.keys.length) store.saveCombo()
        }}>
          {#if store.target && store.target.id !== profile.id}
            <p class="hint">O perfil ativo mudou. Esta combinação será salva em “{store.target.name}”.</p>
          {/if}
          <div class="field">
            <span class="label">Botões da combinação</span>
            <strong class="combo accent">{store.draft.controls.length ? names(store.draft) : 'Escolha pelo menos dois'}</strong>
            <p class="hint">Aperte os botões juntos no volante ou clique em cada um no desenho.</p>
          </div>
          <label class="field">
            <span class="label">Nome</span>
            <input type="text" bind:value={store.draft.name} placeholder="Limitador de pit" />
          </label>
          <details>
            <summary>Opções da combinação</summary>
            <label class="check">
              <input type="checkbox" bind:checked={store.draft.exclusive} />
              <span>Bloquear as funções individuais
                <span class="hint">O jogo ainda recebe os botões originais. Deixe-os sem função no jogo.</span>
              </span>
            </label>
            <label class="check">
              <input type="checkbox" bind:checked={store.draft.simultaneous} />
              <span>Exigir toque simultâneo
                <span class="hint">Se desativado, você pode segurar um botão e depois apertar outro.</span>
              </span>
            </label>
          </details>
          <KeyPicker keys={store.draft.action.keys} onchoose={(k) => { store.draft!.action.keys = k }} />
          <div class="actions">
            <button class="btn primary" disabled={store.draft.controls.length < 2 || !store.draft.action.keys.length}>Salvar combinação</button>
            <button type="button" class="btn" onclick={() => store.closeCombo()}>Cancelar</button>
            {#if !isNew}
              <button
                type="button" class="icon-btn remove" title="Excluir combinação" aria-label="Excluir combinação"
                onclick={async () => (await store.remove(store.draft!.id, store.draftProfile)) && store.closeCombo()}
              ><Icon name="trash" size={18} /></button>
            {/if}
          </div>
        </form>
      {:else}
        <div class="stack">
          <p class="hint">Use dois ou mais botões juntos para enviar uma tecla ou um atalho.</p>
          <button class="btn primary" onclick={() => { store.editCombo(); if (stacked.matches) visual.scrollIntoView() }}><Icon name="plus" size={18} />Nova combinação</button>
          <ul>
            {#each combos as b (b.id)}
              <li>
                <button
                  class={['item', { live: store.input.active.includes(b.id) }]}
                  onclick={() => store.editCombo(b)}
                  onmouseenter={() => (hovered = b.id)} onmouseleave={() => (hovered = null)}
                  onfocus={() => (hovered = b.id)} onblur={() => (hovered = null)}
                >
                  <strong>{b.name || names(b)}</strong>
                  {#if b.name}<span class="hint">{names(b)}</span>{/if}
                  <span class="accent">{keys(b)}</span>
                </button>
              </li>
            {/each}
          </ul>
          <div class="field">
            <Slider
              label="Espera pelo segundo botão" min={20} max={300} step={10} unit=" ms"
              bind:value={profile.chordWindowMs} onsave={(v) => store.changeProfile((p) => (p.chordWindowMs = v))}
            />
            <p class="hint">Só atrasa botões que fazem parte de uma combinação.</p>
          </div>
        </div>
      {/if}
    </div>
  </aside>
</div>

<style>
  .finish, .assignment { display: flex; gap: .55rem; align-items: center; }
  .finish { color: var(--accent); padding: .4rem; }
  .finish:hover { background: var(--tint); }
  .instruction h2 { margin-bottom: .5rem; }
  .assignments { border-top: 1px solid var(--line); padding-top: 1.2rem; }
  .assignments h3 { margin-bottom: .7rem; }
  .assignment { width: 100%; padding: .8rem .5rem; }
  .assignment:hover { background: var(--raised); }
  .assignment .accent { margin-left: auto; }
  .heading { display: flex; flex-wrap: wrap; align-items: center; gap: .5rem 1rem; }
  .heading .hint { font-size: .84rem; color: #f5c481; }
  .workspace { gap: clamp(18px, 2.5vw, 42px); }
  .panel { --padding: min(1.35rem, 1.8vw); overflow: hidden; }
  .body { scroll-padding: 5rem 0 7rem; padding: var(--padding); overflow-wrap: anywhere; }
  .tabs { margin: var(--padding) var(--padding) 0; }
  .row { display: flex; align-items: center; justify-content: space-between; gap: .5rem; }
  .row button { flex: none; }
  .name { align-items: end; }
  .name .field { flex: 1; min-width: 0; }
  .remove { height: 42px; width: 38px; }
  .remove:hover { color: var(--red); }
  .instruction { position: sticky; top: calc(-1 * var(--padding)); margin: calc(-1 * var(--padding)) 0 -.75rem; padding: var(--padding) 0 .75rem; background: var(--panel); z-index: 1; }
  .combo { font-size: 1.06rem; font-weight: 550; }
  summary { cursor: pointer; color: var(--soft); font-size: .94rem; }
  summary:hover { color: var(--text); }
  .check { display: flex; margin-top: 1rem; gap: .7rem; }
  .check .hint { display: block; margin-top: .15rem; }
  .actions {
    position: sticky; bottom: calc(-1 * var(--padding)); display: flex; flex-wrap: wrap; gap: .5rem; z-index: 1;
    margin: 0 calc(-1 * var(--padding)) calc(-1 * var(--padding)); padding: .9rem var(--padding);
    background: var(--panel); border-top: 1px solid var(--edge);
  }
  .actions .btn { font-size: .92rem; padding-inline: .65rem; }
  .actions .remove { margin-left: auto; }
  @media (max-width: 1020px) {
    .actions { gap: .35rem; }
    .actions .btn { padding-inline: .52rem; }
  }
  .item { display: grid; gap: .22rem; width: 100%; padding: .75rem .9rem; background: var(--raised); }
  .item:hover { background: #303947; }
  .item strong { font-weight: 530; }
  .item.live { background: var(--blue); color: white; }
  .item.live span { color: inherit; }
  li + li { margin-top: .5rem; }
  @media (max-width: 880px) {
    .panel { --padding: 16px; overflow: visible; scroll-margin-block: 12px; }
    .visual { scroll-margin-top: 12px; }
    .actions { scroll-margin-bottom: 10px; bottom: 0; border-radius: 0 0 16px 16px; }
    .instruction { position: static; }
  }
</style>
