<script lang="ts">
  import { api } from './api'
  import Icon from './Icon.svelte'
  import { KEY_GROUPS, keyLabel, sortKeys } from './keys'

  type Props = {
    keys: string[]
    onchoose: (keys: string[]) => void
    draggable?: boolean
    showRecorder?: boolean
  }
  let { keys, onchoose, draggable = false, showRecorder = true }: Props = $props()

  let search = $state('')
  let recording = $state(false)
  let error = $state<string | null>(null)
  let preview = $state<string[]>([])
  const down = new Set<string>()
  let captured = new Set<string>()

  const plain = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()
  const groups = $derived(
    KEY_GROUPS.map((g) => ({ ...g, codes: g.codes.filter((c) => plain(keyLabel(c)).includes(plain(search.trim()))) })).filter(
      (g) => g.codes.length,
    ),
  )

  function cancel() {
    recording = false
    preview = []
    down.clear()
    captured = new Set()
  }
  function record() {
    const start = !recording
    cancel()
    error = null
    recording = start
  }
  async function keydown(e: KeyboardEvent) {
    if (!recording) return
    e.preventDefault()
    if (e.repeat || !e.code) return
    const set = captured
    down.add(e.code)
    set.add(e.code)
    // O Windows acrescenta um Ctrl fantasma ao Alt Gr.
    if (set.has('AltRight')) set.delete('ControlLeft')
    preview = sortKeys(set)
    const supported = await api.isKeySupported(e.code)
    // Enquanto a resposta não vinha, a gravação pode ter sido refeita ou cancelada.
    if (set !== captured || supported) return
    cancel()
    error = 'Essa tecla não pode ser enviada pelo app. Escolha outra.'
  }
  async function keyup(e: KeyboardEvent) {
    if (!recording) return
    e.preventDefault()
    down.delete(e.code)
    if (down.size || !captured.size) return
    const set = captured
    const chosen = sortKeys(set)
    const supported = await Promise.all(chosen.map((c) => api.isKeySupported(c)))
    if (set !== captured || supported.includes(false)) return
    cancel()
    onchoose(chosen)
  }
</script>

<svelte:window onkeydown={keydown} onkeyup={keyup} onblur={cancel} />

<div class="picker">
  {#if showRecorder}
    <button type="button" class={['record', { recording }]} onclick={record} onblur={cancel}>
      <Icon name="keyboard" size={21} />
      <span class="label">{recording ? 'Gravando' : keys.length ? 'Clique para gravar outro atalho' : 'Tecla ou atalho'}</span>
      <span class="value">
        {#if recording}
          {preview.length ? preview.map(keyLabel).join(' + ') : 'Aperte no teclado…'}
        {:else}
          {keys.length ? keys.map(keyLabel).join(' + ') : 'Clique para gravar'}
        {/if}
      </span>
    </button>
  {/if}
  {#if error}<p class="error">{error}</p>{/if}
  <details>
    <summary>Escolher tecla na lista</summary>
    <div class="search">
      <Icon name="search" size={18} />
    <input type="search" placeholder="Buscar tecla" aria-label="Buscar tecla" bind:value={search}
      onkeydown={(e) => e.key === 'Enter' && e.preventDefault()} />
  </div>
  <div class="list">
    {#each groups as group (group.name)}
      <h3>{group.name}</h3>
      <div class="keys">
        {#each group.codes as code (code)}
          <button
            type="button"
            {draggable}
            aria-pressed={keys.length === 1 && keys[0] === code}
            ondragstart={(e) => e.dataTransfer?.setData('text/key', code)}
            onclick={() => { cancel(); onchoose([code]) }}>{keyLabel(code)}</button>
        {/each}
      </div>
    {:else}
      <p class="hint">Nenhuma tecla com esse nome.</p>
    {/each}
  </div>
  </details>
</div>

<style>
  summary { padding: .7rem .85rem; background: var(--raised); cursor: pointer; border-radius: 8px; font-weight: 480; }
  summary:hover { color: var(--accent); }
  details[open] summary { margin-bottom: .8rem; }
  .picker { display: grid; gap: .85rem; }
  .record { display: grid; grid-template-columns: auto minmax(0, 1fr); gap: .12rem .85rem; padding: .7rem .8rem; border: 1px solid var(--line); border-radius: 9px; background: var(--tint); }
  .record :global(svg) { grid-row: span 2; align-self: center; color: var(--accent); }
  .record:hover { border-color: var(--accent); }
  .record.recording { border-color: var(--accent); }
  .label { color: var(--soft); font-size: .86rem; }
  .recording .label { color: var(--accent); }
  .value { font-size: 1.1rem; font-weight: 500; overflow-wrap: anywhere; }
  .search { position: relative; }
  .search :global(svg) { position: absolute; top: 50%; left: .75rem; transform: translateY(-50%); color: var(--soft); pointer-events: none; }
  input[type='search'] { padding-left: 2.4rem; }
  .list { display: grid; gap: .65rem; margin-top: .75rem; }
  h3 { margin-top: .55rem; font-size: .95rem; font-weight: 500; letter-spacing: 0; color: var(--soft); }
  .keys { display: flex; flex-wrap: wrap; gap: 6px; }
  .keys button {
    min-width: 2.3rem; min-height: 2.25rem; padding: .3rem .5rem;
    border: 1px solid #394251; background: var(--raised); box-shadow: 0 2px #10131b;
    text-align: center; font-size: .92rem; font-weight: 480; overflow-wrap: anywhere;
  }
  .keys button:hover { background: #354253; border-color: #586a81; }
  .keys button[aria-pressed='true'] { color: #9bceff; border-color: var(--accent); background: var(--tint); }
</style>
