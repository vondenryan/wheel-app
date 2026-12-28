<script lang="ts" module>
  const paths = {
    refresh: 'M20 10a8 8 0 1 0-1 7M20 4v6h-6',
    trash: 'M3 6h18M9 6V3h6v3M5 6l1 13q0 2 2 2h8q2 0 2-2l1-13m-9 5v6m4-6v6',
    functions: 'M8 5h8q4 0 5 5l1 6q.5 5-3.5 2l-2.8-3H8.3l-2.8 3Q1.5 21 2 16l1-6q1-5 5-5Z M6 10h4m-2-2v4m7-1h.1m2.4-2h.1',
    steering: 'M2 12a10 10 0 1 1 20 0 10 10 0 1 1-20 0Z M2.3 10q9.7-3.5 19.4 0m0 2Q13 12 13.8 21.7m-3.6 0Q11 12 2.3 12 M12 12h.01',
    pedals: 'M3.5 5h3a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1h-3a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1Zm7 0h3a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1h-3a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1Zm7 3h3a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1h-3a1 1 0 0 1-1-1V9a1 1 0 0 1 1-1ZM5 16v4m7-4v4',
    profiles: 'm12 2 10 5-10 5L2 7z M2 12l10 5 10-5 M2 17l10 5 10-5',
    user: 'M8 7a4 4 0 1 1 8 0 4 4 0 1 1-8 0ZM4.5 21v-1a6 6 0 0 1 6-6h3a6 6 0 0 1 6 6v1',
    chevron: 'm9 6 6 6-6 6',
    down: 'm6 9 6 6 6-6',
    plus: 'M5 12h14M12 5v14',
    close: 'm5 5 14 14M5 19 19 5',
    check: 'm4 12 5 5L20 6',
    search: 'M17 10a7 7 0 1 1-14 0 7 7 0 0 1 14 0ZM15 15l6 6',
    keyboard: 'M4 5h16a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2ZM6 9h.1M10 9h.1M14 9h.1M18 9h.1M6 12h.1M10 12h.1M14 12h.1M18 12h.1M8 15h8',
    shifter: 'M5 5v14m7-14v14m7-14v14M5 12h14M4 4h2M11 4h2M18 4h2M4 20h2M11 20h2M18 20h2',
    warning: 'm10.4 4-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.6-3l-8-14a1.8 1.8 0 0 0-3.2 0ZM12 9v4m0 4h.01',
    sliders: 'M3 7h3m6 0h9M3 17h9m6 0h3M6 7a3 3 0 1 0 6 0 3 3 0 1 0-6 0m6 10a3 3 0 1 0 6 0 3 3 0 1 0-6 0',
  }
  export type IconName = keyof typeof paths | 'home'
</script>

<script lang="ts">
  let { name, size = 20 }: { name: IconName; size?: number } = $props()
</script>

<svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor"
  stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  {#if name === 'home'}
    {#each [3, 14] as x}{#each [3, 14] as y}
      <rect {x} {y} width="7" height="7" rx="1.7" />
    {/each}{/each}
  {:else}
    <path d={paths[name]} />
  {/if}
</svg>
