import type { Api } from './api'
import type { Config, Control, Input, Status } from './types'

const c = (id: string, label: string, group = 'Volante'): Control => ({ id: `g920/${id}`, label, group })
const controls = [
  c('a', 'A'), c('b', 'B'), c('x', 'X'), c('y', 'Y'),
  c('paddle-right', 'Borboleta direita (RB)'), c('paddle-left', 'Borboleta esquerda (LB)'),
  c('menu', 'Menu'), c('view', 'Exibir'), c('rsb', 'RSB'), c('lsb', 'LSB'),
  c('xbox', 'Xbox'),
  ...[1, 2, 3, 4, 5, 6].map((n) => c(`gear${n}`, `${n}ª marcha`, 'Câmbio')), c('reverse', 'Ré', 'Câmbio'),
  c('dpad-up', 'Direcional cima', 'Direcional'), c('dpad-right', 'Direcional direita', 'Direcional'),
  c('dpad-down', 'Direcional baixo', 'Direcional'), c('dpad-left', 'Direcional esquerda', 'Direcional'),
]
const bind = (id: string, name: string, ids: string[], keys: string[]) => ({
  id, name, controls: ids.map((i) => `g920/${i}`), action: { type: 'keys' as const, keys }, exclusive: true, simultaneous: false,
})
let config: Config = {
  version: 1,
  activeProfile: 'padrao',
  profiles: [
    {
      id: 'padrao', name: 'Padrão', apps: [], wheel: { range: 900, strength: 100 }, chordWindowMs: 60,
      bindings: [
        bind('1', 'Limitador de pit', ['a', 'b'], ['KeyP']),
        bind('2', 'Farol', ['a'], ['KeyL']),
        bind('3', 'Olhar para trás', ['paddle-left', 'paddle-right'], ['ControlLeft', 'KeyB']),
      ],
    },
    { id: 'rali', name: 'Rali', apps: ['acr.exe'], wheel: { range: 540, strength: 80 }, chordWindowMs: 60, bindings: [] },
  ],
}
let failing = false
const status: Status = { connected: true, ghubRunning: false, range: 900, strength: 100, error: null, notice: null }
const handlers: Record<string, ((p: never) => void)[]> = {}
const emit = (event: string, payload: unknown) => handlers[event]?.forEach((h) => h(payload as never))

function updateWheel() {
  const wheel = config.profiles.find((p) => p.id === config.activeProfile)?.wheel
  if (!status.connected || !wheel) return
  Object.assign(status, wheel)
  emit('status', { ...status })
}

export const mock: Api = {
  installedGames: async () => [
    { name: 'Assetto Corsa', source: 'Steam', apps: ['acs.exe', 'acs_x86.exe', 'AssettoCorsa.exe'], cover: null },
    { name: 'Assetto Corsa Competizione', source: 'Steam', apps: ['AC2-Win64-Shipping.exe', 'acc.exe'], cover: null },
    { name: 'Euro Truck Simulator 2', source: 'Steam', apps: ['eurotrucks2.exe'], cover: null },
    { name: 'Le Mans Ultimate', source: 'Steam', apps: ['Le Mans Ultimate.exe'], cover: null },
    { name: 'Rocket League', source: 'Epic Games', apps: ['RocketLeague.exe'], cover: null },
  ],
  snapshot: async () => structuredClone({ config, status, controls }),
  saveConfig: async (next) => {
    if (failing) throw 'não foi possível salvar: disco cheio'
    config = structuredClone(next)
    updateWheel()
  },
  setPaused: async (paused) => void Object.assign(window, { mockPaused: paused }),
  isKeySupported: async () => true,
  on: (event, handler) => void (handlers[event] ??= []).push(handler as never),
}

Object.assign(window, {
  mockInput: (pressed: string[], active: string[] = [], steering = 0, pedals = { throttle: 0.7, brake: 0.2, clutch: 0 }) =>
    emit('input', {
      state: { pressed: pressed.map((p) => `g920/${p}`), steering, ...pedals }, active,
    } satisfies Input),
  mockFail: (on: boolean) => (failing = on),
  mockSwitch: (id: string) => {
    config.activeProfile = id
    emit('config', structuredClone(config))
    updateWheel()
  },
  mockStatus: (patch: Partial<Status>) => emit('status', Object.assign(status, patch) && { ...status }),
})
