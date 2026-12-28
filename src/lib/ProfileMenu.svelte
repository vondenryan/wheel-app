<script lang="ts">
  import Icon from './Icon.svelte'
  import { store } from './store.svelte'

  let open = $state(false)
  let root: HTMLElement
  let trigger: HTMLButtonElement
  function close() {
    open = false
    trigger.focus()
  }
</script>

<svelte:window
  onpointerdown={(e) => !root?.contains(e.target as Node) && (open = false)}
  onfocusin={(e) => !root?.contains(e.target as Node) && (open = false)}
  onkeydown={(e) => open && e.key === 'Escape' && close()}
/>

<div class="menu" bind:this={root}>
  <button class="current" bind:this={trigger} aria-expanded={open} aria-label={`Perfil ativo, ${store.profile?.name}`}
    title="Trocar perfil" onclick={() => (open = !open)}>
    <Icon name="user" size={18} /><span>{store.profile?.name}</span><Icon name="down" size={16} />
  </button>
  {#if open}
    <div class="choices surface">
      <p class="hint">Perfil ativo</p>
      <ul>
        {#each store.config!.profiles as p (p.id)}
          <li>
            <button class={{ active: p.id === store.profile?.id }} onclick={() => { close(); store.activate(p.id) }}>
              <span>{p.name}</span>
              {#if p.id === store.profile?.id}<Icon name="check" size={17} />{/if}
            </button>
          </li>
        {/each}
      </ul>
      <button class="manage" onclick={() => { close(); store.go('profiles') }}>
        <Icon name="profiles" size={17} />Gerenciar perfis
      </button>
    </div>
  {/if}
</div>

<style>
  .menu { position: relative; justify-self: end; }
  button { display: flex; align-items: center; gap: .65rem; font-weight: 480; }
  .current {
    min-width: 132px; max-width: min(17vw, 245px); font-size: .97rem; padding: .62rem .85rem;
    background: #1c212b; border: 1px solid var(--line); border-radius: 10px;
  }
  .current :global(svg) { color: #b8c4d4; }
  span { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .current:hover, .current[aria-expanded='true'] { background: var(--raised); border-color: #485262; }
  .choices { position: absolute; top: calc(100% + 10px); right: 0; width: 234px; padding: .55rem; box-shadow: 0 20px 40px #0007; }
  p { margin: .4rem .7rem; }
  ul { max-height: 48vh; overflow: auto; }
  .choices button { width: 100%; padding: .6rem .7rem; }
  .choices button:hover { background: var(--raised); }
  .active { color: var(--accent); background: var(--tint); }
  .manage { margin-top: .45rem; color: var(--soft); }
  @media (max-width: 880px) { .current { min-width: 0; max-width: 38vw; padding: .55rem .7rem; gap: .45rem; } }
</style>
