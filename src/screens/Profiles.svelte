<script lang="ts">
  import GameLibrary from '../lib/GameLibrary.svelte'
  import Icon from '../lib/Icon.svelte'
  import { store } from '../lib/store.svelte'
  import Title from '../lib/Title.svelte'

  let games = $state.raw<import('../lib/api').Game[]>([])
  const library = $derived(store.showGames)
  const matches = $derived(games.filter(g => g.apps.some(a => profile.apps.some(b => b.toLowerCase() === a.toLowerCase()))))
  let conflict = $state('')
  const profile = $derived(store.profile!)
  const profiles = $derived(store.config!.profiles)
  /** O perfil ativo pode mudar sozinho durante a confirmação. */
  let confirming = $state<string | null>(null)
  let dialog: HTMLDialogElement
  let newName = $state('')
  let saving = $state(false)
  let linkTarget = $state('')
  const count = $derived(profile.bindings.length)

  $effect(() => {
    void [profile.id, library]
    conflict = ''
  })

  function showGames(id = '') {
    linkTarget = id
    store.showGames = true
  }

  function unlink(apps: string[]) {
    const remove = new Set(apps.map(a => a.toLowerCase()))
    store.changeProfile(p => {
      p.apps = p.apps.filter(a => !remove.has(a.toLowerCase()))
    })
  }

  async function create() {
    if (!newName.trim() || saving) return
    saving = true
    if (await store.addProfile(newName.trim())) {
      store.showGames = false
      dialog.close()
    }
    saving = false
  }
</script>

<dialog class="surface" bind:this={dialog} aria-labelledby="new-profile" oncancel={e => saving && e.preventDefault()}>
  <form class="stack" onsubmit={e => { e.preventDefault(); create() }}>
    <div class="top">
      <h2 id="new-profile">Novo perfil</h2>
      <button type="button" class="icon-btn" disabled={saving} aria-label="Cancelar" onclick={() => dialog.close()}><Icon name="close" /></button>
    </div>
    <button type="button" class="btn primary" disabled={saving} onclick={() => { dialog.close(); showGames() }}>
      <Icon name="functions" />Escolher jogo instalado
    </button>
    <label class="field manual">
      <span class="label">Ou crie um perfil manual</span>
      <input type="text" placeholder="Nome do perfil" bind:value={newName} />
    </label>
    {#if store.error}<p class="error" role="alert">{store.error}</p>{/if}
    <button class="btn" disabled={saving || !newName.trim()}>Criar perfil manual</button>
  </form>
</dialog>

<div class="profiles">
  <div class="top">
    <Title title="Perfis" />
    <button class="btn primary" onclick={() => { confirming = null; newName = ''; dialog.showModal() }}><Icon name="plus" size={18} />Novo perfil</button>
  </div>
  <div class="segmented modes" role="group" aria-label="Biblioteca">
    <button aria-pressed={!library} onclick={() => (store.showGames = false)}>Meus perfis ({profiles.length})</button>
    <button aria-pressed={library} onclick={() => showGames()}>Jogos instalados</button>
  </div>
  <div class="games stack" hidden={!library}>
    <GameLibrary bind:games preferred={linkTarget} done={() => { store.showGames = false; confirming = null }} />
  </div>
  {#if !library}
  <div class="columns">
    <section class="library">
      <ul>
        {#each profiles as p (p.id)}
          <li>
            <button class="choice" aria-pressed={p.id === profile.id} onclick={() => { confirming = null; store.activate(p.id) }}>
              <Icon name={p.apps.length ? 'functions' : 'user'} size={21} />
              <span>
                <strong>{p.name}</strong>
                <span class="hint">{p.apps.length ? 'Ativação automática' : 'Ativação manual'}</span>
              </span>
              {#if p.id === profile.id}<Icon name="check" size={18} />{/if}
            </button>
          </li>
        {/each}
      </ul>
    </section>

    {#key profile.id}
      <section class="surface detail stack">
        <h2>Perfil ativo</h2>
        <label class="field">
          <span class="label">Nome do perfil</span>
          <input type="text" value={profile.name}
            onkeydown={(e) => e.key === 'Enter' && e.currentTarget.blur()}
            onchange={async (e) => {
              const field = e.currentTarget
              const before = profile.name
              const name = field.value.trim()
              if (!name || !(await store.changeProfile((p) => (p.name = name)))) field.value = before
              else field.value = name
            }} />
        </label>
        <section class="field">
          <div class="top">
            <h3>Ativação automática</h3>
            <button class="link" onclick={() => showGames(profile.id)}><Icon name="plus" size={16} />Vincular jogo</button>
          </div>
          {#if matches.length}
            <div class="linked-games">
              {#each matches as game}
                <span>{#if game.cover}<img src={game.cover} alt="" />{:else}<Icon name="functions" />{/if}{game.name}
                  <button class="icon-btn" title="Desvincular jogo" aria-label="Desvincular {game.name}" onclick={() => unlink(game.apps)}><Icon name="close" size={15} /></button>
                </span>
              {/each}
            </div>
          {/if}
          <p class="hint">{profile.apps.length ? 'O perfil é ativado quando o jogo entra em primeiro plano.' : 'Sem jogos vinculados. Troque de perfil pelo menu superior.'}</p>
          <details>
            <summary>Editar executáveis ({profile.apps.length})</summary>
            <label class="field">
          <span class="label">Executáveis separados por vírgulas</span>
          <input type="text" value={profile.apps.join(', ')} placeholder="acc.exe, forza.exe"
            onkeydown={(e) => e.key === 'Enter' && e.currentTarget.blur()}
            onchange={async (e) => {
              const field = e.currentTarget
              const before = profile.apps.join(', ')
              const apps = field.value.split(',').map((a) => a.trim()).filter(Boolean)
              const other = profiles.find(p => p.id !== profile.id && p.apps.some(a => apps.some(b => a.toLowerCase() === b.toLowerCase())))
              conflict = other ? `Esse executável já está vinculado a “${other.name}”.` : ''
              if (other || !(await store.changeProfile((p) => (p.apps = apps)))) field.value = before
              else field.value = apps.join(', ')
            }} />
          {#if conflict}<span class="error" role="alert">{conflict}</span>{/if}
          <span class="hint">Deixe em branco para desativar a troca automática.</span>
            </label>
          </details>
        </section>

        <div class="settings">
          <button onclick={() => store.go('home')}>
            <Icon name="steering" />Volante<span>{profile.wheel.range}° · {profile.wheel.strength}%</span><Icon name="chevron" size={17} />
          </button>
          <button onclick={() => store.go('functions')}>
            <Icon name="functions" />Botões<span>{count === 1 ? '1 função' : count + ' funções'}</span><Icon name="chevron" size={17} />
          </button>
        </div>

        <div class="footer">
          {#if profiles.length > 1 && confirming === profile.id}
            <p>Excluir “{profile.name}” e todas as suas funções?</p>
            <button class="btn danger" onclick={() => { confirming = null; store.deleteProfile(profile.id) }}>Excluir perfil</button>
            <button class="btn" onclick={() => (confirming = null)}>Cancelar</button>
          {:else}
            <span class="hint">As alterações são salvas automaticamente.</span>
            {#if profiles.length > 1}
              <button class="btn danger" onclick={() => (confirming = profile.id)}>Excluir perfil</button>
            {/if}
          {/if}
        </div>
      </section>
    {/key}
  </div>
  {/if}
</div>

<style>
  dialog { width: min(400px, 92vw); color: var(--text); padding: var(--inset); }
  dialog::backdrop { background: #030812b8; }
  .manual { border-top: 1px solid var(--line); padding-top: 1rem; }
  summary, .link { color: var(--accent); font-size: .93rem; cursor: pointer; }
  summary { color: var(--soft); }
  .link { display: flex; align-items: center; gap: .3rem; }
  summary:hover, .link:hover { color: var(--text); }
  details label { margin-top: .8rem; }
  .linked-games { display: flex; gap: .5rem; flex-wrap: wrap; }
  .linked-games span { display: flex; align-items: center; gap: .65rem; padding-right: .2rem; background: var(--raised); border-radius: 7px; overflow: hidden; font-size: .92rem; }
  .linked-games img { width: 78px; height: 38px; object-fit: cover; }
  .linked-games span > :global(svg) { color: var(--accent); margin: .6rem; }
  .top { display: flex; align-items: center; justify-content: space-between; gap: .75rem; flex-wrap: wrap; }
  .games[hidden] { display: none; }
  .games { padding: 4px; margin: -4px; }
  .modes { align-self: start; background: var(--panel); white-space: nowrap; }
  .modes button { padding-inline: clamp(.45rem, 2vw, 1.6rem); }
  @media(max-width: 390px) { .modes button { font-size: .84rem; } }
  .profiles { display: flex; flex-direction: column; gap: var(--gap); padding-bottom: var(--space); }
  .columns { display: grid; grid-template-columns: minmax(260px, 31%) minmax(0, 1fr); gap: var(--inset); min-height: 0; }
  .library { display: flex; flex-direction: column; gap: 1rem; min-height: 0; }
  ul { max-height: 65vh; overflow-y: auto; padding: 4px; margin: -4px; }
  li + li { margin-top: .65rem; }
  .choice {
    display: flex; gap: .95rem; align-items: center; width: 100%; padding: 1rem; color: var(--soft);
    border: 1px solid var(--edge); border-radius: 12px; background: var(--panel);
  }
  .choice > span { flex: 1; min-width: 0; }
  .choice strong, .choice .hint { display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .choice strong { font-weight: 550; color: var(--text); margin-bottom: .15rem; font-size: 1.05rem; }
  .choice:hover { background: var(--raised); }
  .choice[aria-pressed='true'] { border-color: var(--blue); background: var(--tint); color: var(--accent); }
  .detail { align-self: start; padding: var(--inset); overflow: auto; overflow-wrap: anywhere; }
  .settings { border-block: 1px solid var(--line); padding-block: .35rem; }
  .settings button { width: 100%; display: flex; gap: .75rem; align-items: center; padding-block: .75rem; font-weight: 500; }
  .settings button:hover, .settings :global(svg) { color: var(--accent); }
  .settings span { margin-left: auto; font-weight: 400; color: var(--soft); }
  .footer { display: flex; align-items: center; flex-wrap: wrap; gap: .6rem; }
  .footer span { margin-right: auto; }
  .footer p { width: 100%; }
  @media (min-width: 881px) and (max-height: 705px) {
    .detail { gap: .7rem; padding-block: 14px; }
    .settings button { padding-block: .45rem; }
    .profiles { gap: .65rem; }
  }
  @media (max-width: 880px) {
    .columns { grid-template-columns: minmax(0, 1fr); }
    .profiles { height: auto; max-height: none; }
    .library ul { max-height: 245px; }
    .detail { overflow: visible; }
  }
</style>
