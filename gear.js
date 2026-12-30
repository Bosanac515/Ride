// What the rider can wear. The last number of each is how many stars it takes.
const lin = h => [1, 3, 5].map(i => (parseInt(h.slice(i, i + 2), 16) / 255) ** 2.2);
export const GEAR = {
  jacket: { name: 'Jacket', items: [['Patrol red', '#c9202c', 0], ['Glacier', '#2f86e0', 0], ['Pine', '#1d7a52', 0], ['Chalk', '#e6e2d6', 0], ['Tangerine', '#f27a1a', 0], ['Violet', '#7443cf', 0], ['Blackout', '#1f2127', 4], ['Bubblegum', '#f45fa2', 4], ['Sunflower', '#f5c21b', 0], ['Mint', '#6fe0bd', 0], ['Sky', '#8fd0f7', 2], ['Coral', '#ff7a66', 6], ['Olive', '#6d7238', 8], ['Navy', '#1a2c5c', 0], ['Rust', '#a4481f', 11], ['Neon lime', '#b8f02a', 15]] },
  trim: { name: 'Second colour', items: [['Bone', '#f1ece0', 0], ['Sun', '#f5b93a', 0], ['Mint', '#4fe0b8', 0], ['Ink', '#1a1c22', 0], ['Signal', '#ff4d2e', 0], ['Ice', '#8fd3ff', 2], ['Hot pink', '#ff3d8b', 5], ['Royal', '#2b52d8', 7], ['Sand', '#c8a878', 9]] },
  cut: { name: 'Jacket cut', items: [['Shell', [0, 0, 0], 0], ['Oversized', [1.5, 0, 0], 0], ['Puffer', [.5, 1, 0], 3], ['Slim', [-.9, 0, 0], 6], ['Fleece', [.5, 0, 1], 10]] },
  style: { name: 'Jacket pattern', items: [['Yoke', 7, 0], ['Plain', 0, 0], ['Chevron', 2, 2], ['Split', 3, 4], ['Fade', 4, 6], ['Stripes', 5, 9], ['Spots', 6, 12], ['Bands', 1, 0], ['Camo', 8, 3], ['Flannel', 9, 5], ['Checks', 10, 14], ['Contours', 11, 8], ['1991', 12, 11], ['Aurora', 13, 18]] },
  pants: { name: 'Pants', items: [['Night', '#2b2d34', 0], ['Sand', '#b89a6c', 0], ['Snow', '#dfe2e6', 0], ['Moss', '#57662f', 0], ['Cobalt', '#2850c0', 3], ['Berry', '#a3245a', 5], ['Stone', '#7f8790', 0], ['Rust', '#a2502a', 7], ['Plum', '#4a2a68', 9], ['Lemon', '#f2d43a', 13]] },
  legs: { name: 'Pants cut', items: [['Regular', 0, 0], ['Baggy', 1.7, 0], ['Slim', -1.2, 4]] },
  legwear: { name: 'Pants pattern', items: [['Plain', 0, 0], ['Side stripe', -1, 0], ['Camo', 8, 4], ['Flannel', 9, 8], ['Contours', 11, 12], ['Checks', 10, 16]] },
  helmet: { name: 'Helmet', items: [['Night', '#26282f', 0], ['Bone', '#ece7da', 0], ['Red', '#cf2434', 0], ['Teal', '#179a90', 2], ['Gold', '#e0a21f', 10], ['Sky', '#7cc4f2', 4], ['Lilac', '#b79bea', 7]] },
  lens: { name: 'Goggles', items: [['Amber', '#e39a1c', 0], ['Rose', '#f0507f', 0], ['Lagoon', '#18b2d2', 0], ['Acid', '#a4e61e', 5], ['Mirror', '#dfe8f4', 9], ['Violet', '#8a52ff', 12]] },
  mitts: { name: 'Gloves', items: [['Black', '#1b1c21', 0], ['Tan leather', '#a8763f', 0], ['Red', '#b8202c', 1], ['Teal', '#148a80', 3], ['White', '#dedad0', 5]] },
  feet: { name: 'Boots', items: [['Black', '#1c1d22', 0], ['Tan', '#94683a', 0], ['White', '#d8d4ca', 2], ['Red', '#a51f2a', 5], ['Blue', '#234a9c', 7]] },
  buff: { name: 'Neck warmer', items: [['Charcoal', '#34373f', 0], ['Red', '#b8202c', 0], ['Cream', '#e4dcc8', 0], ['Teal', '#178a82', 1], ['Mustard', '#c98f1d', 2], ['Pink', '#ec6aa0', 4]] },
  tone: { name: 'Skin', items: [['1', '#f3cdb2', 0], ['2', '#e2ab86', 0], ['3', '#c98a62', 0], ['4', '#a2673f', 0], ['5', '#774a2d', 0], ['6', '#4b2e1e', 0]] },
  board: { name: 'Board', items: [['Bone and red', 0, 0], ['Midnight', 1, 5], ['Mint', 2, 10], ['Sunset', 3, 16], ['Violet', 4, 22], ['Gold leaf', 5, 38]] },
  hat: { name: 'On your head', items: [['Just the helmet', 0, 0], ['Beanie', 1, 1], ['Party hat', 2, 7], ['Horns', 3, 13], ['Antlers', 4, 21], ['Halo', 6, 30], ['Crown', 5, 42]] },
  back: { name: 'On your back', items: [['Nothing', 0, 0], ['Scarf', 1, 3], ['Cape', 2, 19]] },
};
// board colours: paper, ink, logo
export const BOARDS = [null, ['#101a33', '#bcd9ee', '#1597c9'], ['#c9f0de', '#0e3b38', '#0c8f77'], ['#ffd9a8', '#5a1846', '#f0573a'], ['#2a1b4d', '#e6d6ff', '#a24be8'], ['#efe2b8', '#2a2010', '#d59a1e']];
// how the wardrobe is laid out, and whole outfits to start from
export const RACKS = { Jacket: ['jacket', 'trim', 'cut', 'style'], Pants: ['pants', 'legs', 'legwear', 'feet'], Head: ['helmet', 'lens', 'buff', 'tone', 'hat'], Extras: ['mitts', 'board', 'back'] };
const L = (name, wears) => ({ name, on: Object.fromEntries(Object.entries(wears).map(([k, v]) => [k, GEAR[k].items.findIndex(i => i[0] === v)])) });
export const LOOKS = [
  L('Ski patrol', {}),
  L('Bluebird', { jacket: 'Glacier', trim: 'Sun', pants: 'Snow', helmet: 'Bone', lens: 'Lagoon', buff: 'Cream' }),
  L('Sunny side', { jacket: 'Sunflower', trim: 'Ink', cut: 'Oversized', style: 'Plain', pants: 'Stone', legs: 'Baggy', helmet: 'Bone', lens: 'Rose', mitts: 'Tan leather', feet: 'Tan' }),
  L('Forest', { jacket: 'Pine', trim: 'Sun', pants: 'Sand', legs: 'Baggy', mitts: 'Tan leather', feet: 'Tan', buff: 'Cream' }),
  L('Lagoon', { jacket: 'Mint', trim: 'Signal', pants: 'Night', legwear: 'Side stripe', helmet: 'Red', lens: 'Lagoon' }),
  L('Marshmallow', { jacket: 'Tangerine', trim: 'Ink', cut: 'Puffer', style: 'Plain', pants: 'Night', legs: 'Baggy', helmet: 'Night' }),
  L('Undercover', { jacket: 'Olive', trim: 'Sand', style: 'Camo', pants: 'Night', helmet: 'Night', legwear: 'Plain' }),
  L('Lumberjack', { jacket: 'Patrol red', trim: 'Ink', style: 'Flannel', pants: 'Sand', mitts: 'Tan leather', feet: 'Tan', cut: 'Fleece' }),
  L('Class of 1991', { jacket: 'Glacier', trim: 'Bone', style: '1991', pants: 'Berry', helmet: 'Sky', lens: 'Rose', buff: 'Pink' }),
  L('Northern lights', { jacket: 'Navy', trim: 'Mint', style: 'Aurora', cut: 'Puffer', pants: 'Night', helmet: 'Lilac', lens: 'Violet' }),
];
export const key = Object.keys(GEAR), plain = Object.fromEntries(key.map(k => [k, 0]));
export function look(on) {                             // numbers for the shaders
  const c = k => lin(GEAR[k].items[on[k]]?.[1] ?? GEAR[k].items[0][1]), v = k => GEAR[k].items[on[k]]?.[1] ?? GEAR[k].items[0][1], ink = BOARDS[v('board')], [loose, puff, fleece] = v('cut');
  return { C: new Float32Array([c('jacket'), c('pants'), c('feet'), c('mitts'), c('helmet'), c('buff'), [.016, .016, .018], c('lens'), c('trim'), c('tone')].flat()), trim: c('trim'), on: [v('style'), v('legwear')], fit: [loose, puff, v('legs'), fleece], ink: ink && new Float32Array(ink.flatMap(lin)), hat: v('hat'), back: v('back') };
}
