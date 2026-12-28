import { api } from './api'
import type { Binding, Config, Control, Input, Profile, Status } from './types'

export type Screen = 'home' | 'functions' | 'pedals' | 'profiles'

const IDLE: Input = { state: { pressed: [], steering: 0, throttle: 0, brake: 0, clutch: 0 }, active: [] }

class Store {
  screen = $state<Screen>('home')
  showGames = $state(false)
  config = $state<Config>()
  status = $state<Status>()
  controls = $state<Control[]>([])
  input = $state<Input>(IDLE)
  error = $state<string | null>(null)

  tab = $state<'buttons' | 'combos'>('buttons')
  /** Botão escolhido na aba Botões. */
  selected = $state<string | null>(null)
  /** Combinação em edição, ainda não salva. */
  draft = $state<Binding | null>(null)
  /** Perfil em que a combinação será salva, mesmo que o ativo mude nesse meio-tempo. */
  draftProfile = $state('')

  profile = $derived(this.config?.profiles.find((p) => p.id === this.config!.activeProfile))
  target = $derived(this.config?.profiles.find((p) => p.id === this.draftProfile))
  /** Com um botão em escolha, o volante serve para escolher, não para enviar teclas. */
  editing = $derived(this.screen === 'functions' && (this.tab === 'buttons' ? !!this.selected : !!this.draft))

  /** Já pressionados ao começar a editar (uma marcha engatada, por exemplo): não entram na captura. */
  #resting = new Set<string>()
  /** Última configuração salva, para desfazer na tela o que não pôde ser gravado. */
  #saved!: Config
  /** Uma mudança por vez, para que cada uma parta do resultado da anterior. */
  #queue = Promise.resolve(true)

  constructor() {
    api.on('status', (s) => (this.status = s))
    api.on('config', (c) => {
      commitField()
      this.#accept(c)
      this.selected = null
    })
    api.on('input', (next) => this.#onInput(next))
    api.snapshot().then(
      (s) => {
        this.#accept(s.config)
        this.status = s.status
        this.controls = s.controls
      },
      (e) => (this.error = String(e)),
    )
  }

  #accept(c: Config) {
    this.#saved = c
    this.config = structuredClone(c)
  }

  #onInput(next: Input) {
    const pressed = next.state.pressed
    const added = pressed.filter((c) => !this.input.state.pressed.includes(c))
    this.input = next
    for (const c of this.#resting) if (!pressed.includes(c)) this.#resting.delete(c)
    if (!added.length || !this.editing) return
    // O que foi apertado em outra janela (uma marcha no jogo, por exemplo) não é uma escolha.
    if (!document.hasFocus()) return added.forEach((c) => this.#resting.add(c))
    if (this.tab === 'buttons') {
      commitField()
      this.selected = added[0]
    } else this.draft!.controls = pressed.filter((c) => !this.#resting.has(c))
  }

  #rest() {
    this.#resting = new Set(this.input.state.pressed)
  }

  label = (id: string) => this.controls.find((c) => c.id === id)?.label ?? id

  /** Função individual de um botão no perfil ativo. */
  single = (control: string) =>
    this.profile?.bindings.find((b) => b.controls.length === 1 && b.controls[0] === control)

  /** Aplica uma mudança e só a mantém se o app conseguir salvar. */
  change(edit: (c: Config) => void): Promise<boolean> {
    return (this.#queue = this.#queue.then(async () => {
      const next = structuredClone(this.#saved)
      edit(next)
      try {
        await api.saveConfig(next)
        this.#accept(next)
        this.error = null
        return true
      } catch (e) {
        this.error = String(e)
        this.#accept(this.#saved)
        return false
      }
    }))
  }

  changeProfile(edit: (p: Profile) => void, id = this.config!.activeProfile) {
    return this.change((c) => {
      const profile = c.profiles.find((p) => p.id === id)
      if (profile) edit(profile)
    })
  }

  go(screen: Screen) {
    if (screen === 'profiles') this.showGames = false
    this.screen = screen
    this.error = null
    this.#rest()
  }

  openTab(tab: 'buttons' | 'combos') {
    this.tab = tab
    this.error = null
    this.#rest()
  }

  /** Clique em um botão do volante ou na etiqueta dele. */
  pick(control: string) {
    if (this.tab === 'buttons') {
      if (!this.selected) this.#rest()
      this.selected = this.selected === control ? null : control
      return
    }
    if (!this.draft) this.editCombo()
    const d = this.draft!
    d.controls = d.controls.includes(control) ? d.controls.filter((c) => c !== control) : [...d.controls, control]
  }

  assign(control: string, keys: string[]) {
    return this.changeProfile((p) => {
      const existing = p.bindings.find((b) => b.controls.length === 1 && b.controls[0] === control)
      if (existing) existing.action.keys = keys
      else p.bindings.push(newBinding([control], keys))
    })
  }

  remove(id: string, profile?: string) {
    return this.changeProfile((p) => (p.bindings = p.bindings.filter((b) => b.id !== id)), profile)
  }

  editCombo(binding?: Binding) {
    this.draft = binding ? ($state.snapshot(binding) as Binding) : newBinding([], [])
    this.draftProfile = this.profile!.id
    this.error = null
    this.#rest()
  }

  closeCombo() {
    this.draft = null
    this.error = null
  }

  async saveCombo() {
    const binding = $state.snapshot(this.draft!) as Binding
    const ok = await this.changeProfile((p) => {
      const i = p.bindings.findIndex((b) => b.id === binding.id)
      if (i < 0) p.bindings.push(binding)
      else p.bindings[i] = binding
    }, this.draftProfile)
    if (ok) this.closeCombo()
  }

  activate(id: string) {
    this.selected = null
    return this.change((c) => (c.activeProfile = id))
  }

  addProfile(name?: string, apps: string[] = []) {
    this.selected = null
    return this.change((c) => {
      const base = c.profiles.find((p) => p.id === c.activeProfile)!
      const id = crypto.randomUUID()
      c.profiles.push({ ...structuredClone(base), id, name: name ?? `Perfil ${c.profiles.length + 1}`, apps, bindings: [] })
      c.activeProfile = id
    })
  }

  deleteProfile(id: string) {
    this.selected = null
    if (this.draftProfile === id) this.draft = null
    return this.change((c) => {
      c.profiles = c.profiles.filter((p) => p.id !== id)
      if (c.activeProfile === id) c.activeProfile = c.profiles[0].id
    })
  }
}

/** Conclui o campo em digitação, para que o texto seja salvo antes de a tela mudar. */
function commitField() {
  if (document.activeElement instanceof HTMLInputElement) document.activeElement.blur()
}

function newBinding(controls: string[], keys: string[]): Binding {
  return {
    id: crypto.randomUUID(), name: '', controls, action: { type: 'keys', keys }, exclusive: true, simultaneous: false,
  }
}

export const store = new Store()
