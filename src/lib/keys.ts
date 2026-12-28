const NAMES: Record<string, string> = {
  ControlLeft: 'Ctrl', ControlRight: 'Ctrl direito', ShiftLeft: 'Shift', ShiftRight: 'Shift direito',
  AltLeft: 'Alt', AltRight: 'Alt Gr', MetaLeft: 'Windows', MetaRight: 'Windows direito',
  Enter: 'Enter', NumpadEnter: 'Enter num.', Escape: 'Esc', Space: 'Espaço', Backspace: 'Backspace', Tab: 'Tab',
  CapsLock: 'Caps Lock', NumLock: 'Num Lock', ScrollLock: 'Scroll Lock', ContextMenu: 'Menu',
  ArrowUp: '↑', ArrowDown: '↓', ArrowLeft: '←', ArrowRight: '→',
  Insert: 'Insert', Delete: 'Delete', Home: 'Home', End: 'End', PageUp: 'Page Up', PageDown: 'Page Down',
  NumpadAdd: 'Num +', NumpadSubtract: 'Num −', NumpadMultiply: 'Num *', NumpadDivide: 'Num /',
  NumpadDecimal: 'Num ,', NumpadComma: 'Num .',
  AudioVolumeUp: 'Volume +', AudioVolumeDown: 'Volume −', AudioVolumeMute: 'Mudo',
  MediaPlayPause: 'Tocar/pausar', MediaTrackNext: 'Próxima faixa', MediaTrackPrevious: 'Faixa anterior',
}
const MODIFIERS = ['ControlLeft', 'ControlRight', 'ShiftLeft', 'ShiftRight', 'AltLeft', 'AltRight', 'MetaLeft', 'MetaRight']

// Mostra a tecla como está impressa no teclado da pessoa (ABNT2, por exemplo).
type LayoutMap = { get(code: string): string | undefined }
const keyboard = (navigator as { keyboard?: { getLayoutMap(): Promise<LayoutMap> } }).keyboard
const layout = await keyboard?.getLayoutMap().catch(() => undefined)

export function keyLabel(code: string): string {
  if (NAMES[code]) return NAMES[code]
  const printed = layout?.get(code)?.toUpperCase()
  if (code.startsWith('Numpad')) return `Num ${code.slice(6)}`
  return printed ?? code.replace(/^(Key|Digit)/, '')
}

/** Modificadores primeiro, para que Ctrl já esteja pressionado quando a tecla chegar. */
export function sortKeys(codes: Iterable<string>): string[] {
  const rank = (c: string) => (MODIFIERS.includes(c) ? 0 : 1)
  return [...codes].sort((a, b) => rank(a) - rank(b))
}

const range = (prefix: string, items: string) => [...items].map((c) => prefix + c)
const numbered = (prefix: string, from: number, to: number) =>
  Array.from({ length: to - from + 1 }, (_, i) => `${prefix}${from + i}`)

export const KEY_GROUPS: { name: string; codes: string[] }[] = [
  { name: 'Letras', codes: range('Key', 'ABCDEFGHIJKLMNOPQRSTUVWXYZ') },
  { name: 'Números', codes: range('Digit', '1234567890') },
  { name: 'Funções', codes: numbered('F', 1, 24) },
  {
    name: 'Navegação',
    codes: ['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Home', 'End', 'PageUp', 'PageDown', 'Insert', 'Delete'],
  },
  { name: 'Controle', codes: ['Space', 'Enter', 'Escape', 'Tab', 'Backspace', ...MODIFIERS.slice(0, 7)] },
  { name: 'Símbolos', codes: ['Backquote', 'Minus', 'Equal', 'BracketLeft', 'BracketRight', 'Backslash', 'Semicolon', 'Quote', 'Comma', 'Period', 'Slash', 'IntlBackslash'] },
  { name: 'Teclado numérico', codes: [...numbered('Numpad', 0, 9), 'NumpadAdd', 'NumpadSubtract', 'NumpadMultiply', 'NumpadDivide', 'NumpadDecimal', 'NumpadEnter'] },
  { name: 'Mídia', codes: ['AudioVolumeUp', 'AudioVolumeDown', 'AudioVolumeMute', 'MediaPlayPause', 'MediaTrackNext', 'MediaTrackPrevious'] },
]
