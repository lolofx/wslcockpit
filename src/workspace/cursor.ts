// Le shell (via ConPTY) peut activer/désactiver le clignotement du curseur (DECSET/DECRST 12) à chaque
// réaffichage, ce qui relance le minuteur d'xterm et fait clignoter le curseur trop vite.
// Seul le réglage de l'appli décide : ces séquences sont ignorées.
export function isBlinkModeOnly(params: readonly (number | number[])[]): boolean {
  return params.length === 1 && params[0] === 12
}
