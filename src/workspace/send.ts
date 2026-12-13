import { invoke } from '@tauri-apps/api/core'

const sleep = (ms: number) => new Promise<void>((r) => setTimeout(r, ms))

// Tape des lignes l'une après l'autre dans la session `id`, comme au clavier. `ready` attend que le shell soit
// disponible avant chaque ligne (ex. après la connexion ssh) ; sans lui, une courte pause entre les lignes.
export async function sendLines(id: string, lines: string[], ready: () => Promise<void> = () => sleep(500)) {
  for (const l of lines) {
    await ready()
    await invoke('pty_write', { id, data: l + '\r' })
  }
}

// Attend que la sortie du terminal soit silencieuse `quietMs`, au plus `maxMs` (une connexion ssh peut être lente).
export function waitQuiet(lastData: () => number, quietMs = 700, maxMs = 15000): () => Promise<void> {
  return async () => {
    const t0 = Date.now()
    while (Date.now() - t0 < maxMs && Date.now() - lastData() < quietMs) await sleep(100)
  }
}
