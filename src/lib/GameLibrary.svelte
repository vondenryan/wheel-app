<script lang="ts">
  import { onMount } from 'svelte'
  import { api, type Game } from './api'
  import Icon from './Icon.svelte'
  import { store } from './store.svelte'

  let { done, preferred, games = $bindable() }: { preferred: string; done: () => void; games: Game[] } = $props()
  let loading = $state(true)
  let saving = $state(false)
  let error = $state('')
  let search = $state('')
  let selected = $state<Game>()
  let apps = $state<string[]>([])
  let target = $state('')
  let dialog: HTMLDialogElement
  const profiles = $derived(store.config!.profiles)
  const visible = $derived(games.filter(g => [g.name, g.source, ...g.apps].join(' ').toLowerCase().includes(search.trim().toLowerCase())))
  const owner = (exe: string) => profiles.find(p => p.apps.some(a => a.trim().toLowerCase() === exe.toLowerCase()))
  const linked = (g: Game) => g.apps.map(owner).find(Boolean)
  const badTarget = $derived(!!target && !profiles.some(p => p.id === target))

  async function scan() {
    loading = true
    error = ''
    try { games = await api.installedGames() }
    catch (e) { error = String(e) }
    finally { loading = false }
  }
  onMount(() => { void scan() })

  async function choose(game: Game) {
    const existing = linked(game)
    if (existing) {
      if (await store.activate(existing.id)) done()
      return
    }
    selected = game
    apps = [game.apps[0]]
    target = profiles.some(p => p.id === preferred) ? preferred : ''
    dialog.showModal()
  }

  async function save() {
    if (saving || !selected || !apps.length || apps.some(owner) || badTarget) return
    saving = true
    const keys = [...apps]
    const id = target
    try {
      const ok = id
        ? await store.change(c => {
            const p = c.profiles.find(p => p.id === id)
            if (p) { p.apps.push(...keys); c.activeProfile = id }
          })
        : await store.addProfile(selected.name, keys)
      if (ok) { dialog.close(); done() }
    } finally { saving = false }
  }
</script>

<div class="toolbar">
  <div class="filter">
    <Icon name="search" size={18} />
    <input type="search" bind:value={search} aria-label="Buscar jogos" placeholder="Buscar jogo ou executável" />
  </div>
  <span class="hint" role="status">{loading ? 'Buscando no PC…' : games.length === 1 ? '1 jogo encontrado' : games.length + ' jogos encontrados'}</span>
  <button class="btn" onclick={scan} disabled={loading}><Icon name="refresh" size={17} />Buscar novamente</button>
</div>

{#if error}<p class="error">{error}</p>{/if}
{#if !loading}
  {#if preferred}
    <p class="hint">Escolha um jogo sem perfil para vincular a <strong>{profiles.find(p => p.id === preferred)?.name}</strong>.</p>
  {/if}
  <div class="grid">
    {#each visible as game (game.apps[0])}
      {const profile = $derived(linked(game))}
      <button class="game surface" onclick={() => choose(game)}>
        {#if game.cover}
          <img src={game.cover} alt="" loading="lazy" />
        {:else}
          <span class="placeholder"><Icon name="functions" size={44} /></span>
        {/if}
        <span class="info">
          <span class="hint">{game.source}</span>
          <strong title={game.name}>{game.name}</strong>
          <span class={['action', { linked: !!profile }]}>
            <Icon name={profile ? 'check' : 'plus'} size={17} />
            <span>{profile ? profile.name : preferred ? 'Vincular jogo' : 'Criar perfil'}</span>
            <Icon name="chevron" size={16} />
          </span>
        </span>
      </button>
    {:else}
      <p class="empty">{search ? 'Nenhum jogo corresponde à busca.' : 'Nenhum jogo encontrado. Use Novo perfil para adicionar o executável manualmente.'}</p>
    {/each}
  </div>
  <p class="hint">Não encontrou seu jogo? Crie um perfil manual e adicione o executável.</p>
{/if}

<dialog bind:this={dialog} class="surface" aria-labelledby="game-name" oncancel={e => saving && e.preventDefault()}>
  {#if selected}
    <form class="stack" onsubmit={e => {e.preventDefault(); save()}}>
      <h2 id="game-name">{selected.name}</h2>
      <label class="field">Perfil
        <select bind:value={target} disabled={saving}>
          <option value="">Criar perfil para este jogo</option>
          {#each profiles as p (p.id)}<option value={p.id}>Vincular a {p.name}</option>{/each}
        </select>
      </label>
      <div class="field">
        <h3>Ativação automática</h3>
        <p class="hint">O perfil será ativado quando um dos executáveis marcados estiver em primeiro plano. Confira qual deles abre a partida.</p>
        <div class="files">
          {#each selected.apps as app}
            <label><input type="checkbox" bind:group={apps} value={app} disabled={saving} />{app}</label>
          {/each}
        </div>
      </div>
      {#if !target}<p class="hint">O novo perfil usa os ajustes atuais do volante e começa sem funções atribuídas.</p>{/if}
      {#if badTarget || apps.some(owner)}<p class="error">Os perfis mudaram. Feche e selecione o jogo novamente.</p>
      {:else if store.error}<p class="error" role="alert">{store.error}</p>{/if}
      <div class="buttons">
        <button type="button" disabled={saving} class="btn" onclick={() => dialog.close()}>Cancelar</button>
        <button class="btn primary" disabled={saving || badTarget || !apps.length || apps.some(owner)}>{target ? 'Vincular jogo' : 'Criar perfil'}</button>
      </div>
    </form>
  {/if}
</dialog>

<style>
  .toolbar, .buttons { display: flex; align-items: center; gap: 1rem; flex-wrap: wrap; }
  .filter { position: relative; flex: 1; margin-right: auto; max-width: 380px; min-width: 220px; }
  .filter :global(svg) { position: absolute; top: 12px; left: 12px; color: var(--soft); }
  .filter input { padding-left: 2.5rem; }
  .grid { display: grid; gap: 18px; grid-template-columns: repeat(auto-fill, minmax(min(236px,100%),1fr)); }
  .game { min-width: 0; overflow: hidden; align-self: start; }
  .game:hover { border-color: var(--accent); }
  img, .placeholder { width: 100%; aspect-ratio: 460 / 215; object-fit: cover; display: grid; place-items: center; }
  .placeholder { color: #a4c9f2; background: repeating-linear-gradient(125deg, transparent 0 12px,#ffffff06 12px 14px),linear-gradient(115deg,#253e61,#142134); }
  .info { display: grid; padding: .85rem 1rem; gap: 3px; }
  strong, .action span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  strong { font-size: 1.08rem; font-weight: 550; }
  .action { display: flex; gap: .5rem; align-items: center; color: var(--accent); padding-top: .75rem; border-top: 1px solid var(--line); margin-top: .65rem; }
  .action :global(svg:last-child) { margin-left: auto; }
  .linked { color: var(--green); }
  .empty { grid-column: 1/-1; padding-block: 3rem; text-align: center; }
  dialog { padding: var(--inset); width: min(450px,95vw); color: var(--text); overflow-wrap: anywhere; }
  dialog::backdrop { background: #030812b8; }
  select { width: 100%; min-width: 0; padding: .7rem; font: inherit; border-radius: 8px; border: 1px solid var(--line); background: var(--stage); color: inherit; }
  form,.field { grid-template-columns: minmax(0,1fr); }
  .files { max-height: 23vh; overflow-y: auto; }
  .files label { display: flex; gap: .65rem; padding: .48rem .25rem; cursor: pointer; }
  .buttons { justify-content: flex-end; gap: .5rem; }
</style>
