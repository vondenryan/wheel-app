<script lang="ts">
  import mark from '../src-tauri/icons/icon.svg'
  import wordmark from './lib/wordmark.svg'
  import { api } from './lib/api'
  import Icon from './lib/Icon.svelte'
  import ProfileMenu from './lib/ProfileMenu.svelte'
  import { store, type Screen } from './lib/store.svelte'
  import Functions from './screens/Functions.svelte'
  import Home from './screens/Home.svelte'
  import Pedals from './screens/Pedals.svelte'
  import Profiles from './screens/Profiles.svelte'

  const sections: { screen: Screen; name: string }[] = [
    { screen: 'home', name: 'Volante' },
    { screen: 'functions', name: 'Botões' },
    { screen: 'pedals', name: 'Pedais' },
    { screen: 'profiles', name: 'Perfis' },
  ]

  // Em outra janela (o jogo, por exemplo) os botões voltam a funcionar mesmo durante uma edição.
  let focused = $state(document.hasFocus())
  const paused = $derived(store.editing && focused)
  $effect(() => void api.setPaused(paused))
  let main = $state<HTMLElement>()
  $effect(() => {
    void [store.screen, store.showGames]
    main?.scrollTo(0, 0)
  })
</script>

<svelte:window onblur={() => (focused = false)} onfocus={() => (focused = true)} />

{#if store.config && store.status && store.profile}
  <div class="app">
    <header>
      <div class="bar">
        <button class="brand" aria-label="Wheel App, início" onclick={() => store.go('home')}>
          <img class="mark" src={mark} alt="" />
          <img class="wordmark" src={wordmark} alt="Wheel App" />
        </button>
        <nav aria-label="Navegação principal">
          {#each sections as item (item.screen)}
            <button aria-current={store.screen === item.screen ? 'page' : undefined} onclick={() => store.go(item.screen)}>
              <Icon name={item.screen === 'home' ? 'steering' : item.screen} size={19} />{item.name}
            </button>
          {/each}
        </nav>
        <ProfileMenu />
      </div>
    </header>

    <div class="banners" aria-live="polite">
      {#if !store.status.connected}
        <p><Icon name="warning" size={17} />Conecte o G920 à porta USB e à tomada. Você ainda pode editar os perfis.</p>
      {/if}
      {#if store.status.notice}<p>{store.status.notice}</p>{/if}
      {#if store.status.ghubRunning}
        <p>O G HUB pode sobrescrever a rotação e a força do volante. Feche-o pelo ícone na bandeja do Windows.</p>
      {/if}
      {#if store.status.error}<p class="error" role="alert">{store.status.error}</p>{/if}
      {#if store.error}<p class="error" role="alert">{store.error}</p>{/if}
    </div>

    <main bind:this={main}>
      <div class="page">
        {#if store.screen === 'home'}<Home />
        {:else if store.screen === 'functions'}<Functions {paused} />
        {:else if store.screen === 'pedals'}<Pedals />
        {:else}<Profiles />{/if}
      </div>
    </main>
  </div>
{:else}
  <p class={['loading', { error: !!store.error }]} role="status">{store.error || 'Carregando o volante…'}</p>
{/if}

<style>
  .app { display: grid; grid-template-rows: auto auto minmax(0, 1fr); height: 100%; }
  header { position: relative; z-index: 5; border-bottom: 1px solid var(--edge); background: #11151c; }
  .bar, .page { margin: 0 auto; max-width: 1580px; padding-inline: var(--gutter); }
  .bar { display: flex; justify-content: space-between; align-items: center; gap: 1.25rem; height: clamp(66px, 9.5vh, 86px); }
  .brand { display: flex; padding-right: 4px; gap: 10px; align-items: center; white-space: nowrap; }
  .mark { width: 41px; }
  .wordmark { width: 133px; }
  nav { display: flex; align-self: stretch; gap: clamp(16px, 2.5vw, 46px); }
  nav button { position: relative; display: flex; align-items: center; gap: 8px; font-weight: 480; color: var(--soft); white-space: nowrap; }
  nav button:not([aria-current]):hover { color: var(--text); }
  nav [aria-current] { color: var(--accent); }
  nav [aria-current]::after { content: ''; position: absolute; inset: auto 0 -1px; height: 3px; background: var(--blue); border-radius: 4px 4px 0 0; }
  .banners { max-height: 22vh; overflow: auto; }
  .banners p { display: flex; gap: .65rem; align-items: center; padding: .55rem var(--gutter); background: #322b20; color: #ffce83; overflow-wrap: anywhere; }
  .banners p.error { color: var(--red); background: #341f25; }
  .loading { padding: 2rem; }
  main { overflow: auto; }
  .page { height: 100%; display: grid; align-items: start; grid-template: minmax(0, 1fr) / minmax(0, 1fr); padding-block: var(--space); }
  @media (max-width: 1050px) {
    nav { gap: 1.2rem; }
    nav button { gap: 6px; font-size: .94rem; }
  }
  @media (max-width: 880px) {
    .bar { display: grid; grid-template: auto auto / auto auto; gap: 8px; height: auto; padding-top: 12px; }
    .brand { gap: 7px; }
    .mark { width: 34px; }
    .wordmark { width: clamp(96px, 27vw, 120px); }
    nav { grid-row: 2; grid-column: 1 / -1; justify-content: space-between; gap: 0; }
    nav button { padding: 10px 0 12px; }
    .page { grid-template-rows: auto; height: auto; max-width: 680px; }
  }
  @media (max-width: 560px) {
    nav button { flex-direction: column; gap: 5px; font-size: clamp(11px, 3.35vw, 14px); padding-bottom: 9px; }
  }
</style>
