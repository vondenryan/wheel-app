<script lang="ts">
  type Props = { label: string; value: number; min: number; max: number; step: number; unit: string; onsave: (v: number) => void }
  let { label, value = $bindable(), min, max, step, unit, onsave }: Props = $props()
</script>

<!-- Salva só ao soltar: cada gravação de rotação ou força escreve no volante. -->
<label>
  <span>{label}</span>
  <strong>{value}{unit}</strong>
  <input type="range" title="{min}{unit} – {max}{unit}" {min} {max} {step} bind:value aria-label={label} aria-valuetext="{value}{unit}"
    style:--progress="{100 * (value - min) / (max - min)}%" onchange={(e) => onsave(e.currentTarget.valueAsNumber)} />
</label>

<style>
  label { display: grid; grid-template-columns: 1fr auto; align-items: center; line-height: 1.2; font-variant-numeric: tabular-nums; }
  span { font-weight: 450; }
  strong { text-align: right; color: var(--accent); font-size: 1.18rem; font-weight: 600; }
  input {
    grid-column: 1 / -1; width: 100%; height: 26px; margin: 1px 0; appearance: none; cursor: pointer;
    background: linear-gradient(to right, var(--blue) var(--progress), #394151 var(--progress)) center / 100% 4px no-repeat;
  }
  input::-webkit-slider-thumb {
    width: 15px; height: 15px; border-radius: 50%; appearance: none;
    background: #fff; box-shadow: 0 0 0 3px #248cff, 0 2px 6px #0005;
  }
  input:hover::-webkit-slider-thumb { box-shadow: 0 0 0 3px #319dff, 0 0 0 8px #319dff24; }
  input::-moz-range-thumb { width: 14px; height: 14px; border-radius: 50%; background: #fff; border: 2px solid var(--blue); }
  @media (max-height: 690px) and (min-width: 881px) { input { height: 21px; } }
</style>
