export type Control = { id: string; label: string; group: string }

export type Binding = {
  id: string
  name: string
  controls: string[]
  action: { type: 'keys'; keys: string[] }
  exclusive: boolean
  simultaneous: boolean
}

export type Profile = {
  id: string
  name: string
  apps: string[]
  wheel: { range: number; strength: number }
  chordWindowMs: number
  bindings: Binding[]
}

export type Config = { version: number; activeProfile: string; profiles: Profile[] }

export type Status = {
  connected: boolean
  ghubRunning: boolean
  range: number | null
  strength: number | null
  error: string | null
  notice: string | null
}

export type InputState = {
  pressed: string[]
  steering: number
  throttle: number
  brake: number
  clutch: number
}

export type Input = { state: InputState; active: string[] }
export type Snapshot = { config: Config; status: Status; controls: Control[] }
