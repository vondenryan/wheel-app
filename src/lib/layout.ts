/** Posição dos controles nos desenhos, em um quadro de 400 x 400. */
export type Spot = { x: number; y: number; r: number; text: string; color?: string }

export const WHEEL: Record<string, Spot> = {
  'g920/paddle-left': { x: 101, y: 124, r: 13, text: 'LB', color: '#17181a' },
  'g920/paddle-right': { x: 299, y: 124, r: 13, text: 'RB', color: '#17181a' },
  'g920/dpad-up': { x: 108, y: 158, r: 8, text: '' },
  'g920/dpad-right': { x: 123, y: 173, r: 8, text: '' },
  'g920/dpad-left': { x: 93, y: 173, r: 8, text: '' },
  'g920/dpad-down': { x: 108, y: 188, r: 8, text: '' },
  'g920/view': { x: 128, y: 213, r: 9, text: '' },
  'g920/lsb': { x: 92, y: 238, r: 12, text: 'LSB' },
  'g920/y': { x: 292, y: 156, r: 9.5, text: 'Y', color: '#f5c518' },
  'g920/x': { x: 275, y: 173, r: 9.5, text: 'X', color: '#3fa0ff' },
  'g920/b': { x: 309, y: 173, r: 9.5, text: 'B', color: '#ff5a4f' },
  'g920/a': { x: 292, y: 190, r: 9.5, text: 'A', color: '#5fd068' },
  'g920/menu': { x: 272, y: 213, r: 9, text: '' },
  'g920/rsb': { x: 308, y: 238, r: 12, text: 'RSB' },
  'g920/xbox': { x: 200, y: 300, r: 12, text: '' },
}

export const SHIFTER: Record<string, Spot> = {
  'g920/gear1': { x: 125, y: 125, r: 19, text: '1' },
  'g920/gear2': { x: 125, y: 265, r: 19, text: '2' },
  'g920/gear3': { x: 175, y: 125, r: 19, text: '3' },
  'g920/gear4': { x: 175, y: 265, r: 19, text: '4' },
  'g920/gear5': { x: 225, y: 125, r: 19, text: '5' },
  'g920/gear6': { x: 225, y: 265, r: 19, text: '6' },
  'g920/reverse': { x: 275, y: 265, r: 19, text: 'R' },
}

/** Etiquetas de cada lado, de cima para baixo, em uma ordem em que as linhas não se cruzam. */
const g = (ids: string) => ids.split(' ').map((id) => `g920/${id}`)
export const VIEWS = {
  wheel: {
    name: 'Volante',
    spots: WHEEL,
    left: g('paddle-left dpad-up dpad-right dpad-left dpad-down lsb view'),
    right: g('paddle-right y x b a rsb menu xbox'),
  },
  shifter: {
    name: 'Câmbio',
    spots: SHIFTER,
    left: g('gear3 gear1 gear2 gear4'),
    right: g('gear5 reverse gear6'),
  },
}
export type View = keyof typeof VIEWS
