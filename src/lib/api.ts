import { invoke, isTauri } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import type { Config, Input, Snapshot, Status } from './types'

type Events = { input: Input; status: Status; config: Config }

export type Game = { name: string; source: string; apps: string[]; cover: string | null }

export interface Api {
  installedGames(): Promise<Game[]>
  snapshot(): Promise<Snapshot>
  saveConfig(config: Config): Promise<void>
  setPaused(paused: boolean): Promise<void>
  isKeySupported(code: string): Promise<boolean>
  on<K extends keyof Events>(event: K, handler: (payload: Events[K]) => void): void
}

const tauri: Api = {
  installedGames: () => invoke('installed_games'),
  snapshot: () => invoke('snapshot'),
  saveConfig: (config) => invoke('save_config', { config }),
  setPaused: (paused) => invoke('set_paused', { paused }),
  isKeySupported: (code) => invoke('is_key_supported', { code }),
  on: (event, handler) => void listen(event, (e) => handler(e.payload as never)),
}

/** No navegador (só em desenvolvimento) a interface usa um volante de mentira. */
export const api: Api = import.meta.env.DEV && !isTauri() ? (await import('./mock')).mock : tauri
