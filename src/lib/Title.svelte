<script lang="ts">
  import { store } from './store.svelte'
  let { title }: { title: string } = $props()
  const connected = $derived(store.status!.connected)
</script>

<div class="title">
  <h1>{title}</h1>
  <span class={['status', { connected }]} role="status">
    {#if store.screen === 'home'}
      {connected ? 'Conectado' : 'Desconectado'}
    {:else}
      G920 {connected ? 'conectado' : 'desconectado'}
    {/if}
  </span>
</div>

<style>
  .title { display: flex; gap: 16px; align-items: center; flex-wrap: wrap; }
  .status {
    display: flex; gap: 8px; align-items: center; padding: .28rem .75rem; font-size: .87rem; font-weight: 500;
    background: #282b31; color: var(--soft); border-radius: 999px;
  }
  .connected { background: #102b27; color: var(--green); }
  .status::before { content: ''; width: 7px; height: 7px; background: currentColor; border-radius: 50%; }
  .connected::before { box-shadow: 0 0 8px #26e9ac55; }
  @media (max-width: 510px) {
    .title { gap: 8px; justify-content: space-between; }
    h1 { font-size: 1.45rem; }
    .status { font-size: .8rem; padding: .25rem .55rem; }
  }
</style>
