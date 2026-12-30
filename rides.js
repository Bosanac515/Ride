// Everything you can ride, what each is good at, the level that opens it, and how levels, tune-ups, styles and skills work.
// Stats are in the order: speed, edge grip, float, pop, spin. 1 is an ordinary snowboard
export const STATS = ['Speed', 'Edge grip', 'Float', 'Pop', 'Spin'];
const BOARD = 0, SKIS = 1, MONO = 2, SKWAL = 3, SCOOT = 4, BIKE = 5, SIT = 6, AIR = 7;
const lin = h => [1, 3, 5].map(i => (parseInt(h.slice(i, i + 2), 16) / 255) ** 2.2), ink = (...c) => new Float32Array(c.flatMap(lin));
const R = (group, id, name, level, fam, stats, text, more = {}) => ({ group, id, name, level, fam, stats, text, ...more });
export const RIDES = [
  R('Snowboards', 'aden', 'All-Mountain', 1, BOARD, [1, 1, 1, 1, 1], 'Your first board, and good at everything. The stickers you find end up on it.'),
  R('Snowboards', 'park', 'Park Twin', 3, BOARD, [.94, .98, .88, 1.12, 1.20], 'Short and springy. Made to spin.', { shape: [.93, 1, 0, 0], ink: ink('#1d2a24', '#e7ffe9', '#19b86a') }),
  R('Snowboards', 'swallow', 'Swallowtail', 4, BOARD, [1.04, .95, 1.30, .94, .90], 'Wide nose, split tail. Floats on anything deep.', { shape: [1, 1.06, 13, .16], ink: ink('#e9e4ff', '#2b2150', '#7a4be0') }),
  R('Snowboards', 'freeride', 'Big Mountain', 6, BOARD, [1.14, 1.14, 1.10, .96, .88], 'Long, stiff and fast. Holds an edge at full speed.', { shape: [1.1, .98, 3, .07], ink: ink('#15171b', '#f1f0ea', '#f5a623') }),
  R('Snowboards', 'snowskate', 'Snowskate', 7, BOARD, [.90, .82, .84, 1.16, 1.30], 'No bindings. Loose, twitchy and very flippy.', { shape: [.55, .82, 0, 0], bound: false, ink: ink('#ff5a36', '#20120d', '#ffd23f') }),
  R('Snowboards', 'split', 'Splitboard', 8, BOARD, [1.06, 1.08, 1.18, .98, .94], 'Comes apart for the climb. Rides beautifully on the way down.', { shape: [1.06, 1.02, 0, .06], split: true, ink: ink('#d8ecf4', '#10323f', '#e8622c') }),
  R('Snowboards', 'alpine', 'Carving Board', 9, BOARD, [1.16, 1.32, .78, .88, .84], 'Long and narrow, for laying it right over. Cuts the thinnest line on the hill.', { shape: [1.12, .74, 0, 0], ink: ink('#c9d4dd', '#0e1a2b', '#1c6fe0') }),
  R('Snowboards', 'powsurf', 'Powsurfer', 10, BOARD, [.98, .80, 1.36, .86, 1.10], 'No bindings, just feet and deep snow.', { shape: [.86, 1.14, 9, .12], bound: false, ink: ink('#f3e2c0', '#3a2a18', '#1f7a6d') }),
  R('Snowboards', 'snurfer', 'Retro Snurfer', 14, BOARD, [1.10, .72, 1.00, .90, 1.05], 'The 1960s original: a narrow plank and a rope to hang on to.', { shape: [.82, .66, 0, 0], bound: false, extra: 'rope', ink: ink('#f0c04a', '#5a1a12', '#c22a1e') }),
  R('Skis', 'skis', 'All-Mountain Skis', 2, SKIS, [1.06, 1.10, .96, .98, .96], 'Two planks and poles. Quick from edge to edge.', { mesh: 'skis', held: 'pole', tint: '#2f7fd6' }),
  R('Skis', 'mini', 'Mini Skis', 5, SKIS, [.88, .96, .80, 1.04, 1.28], 'Tiny, playful, spins on a coin.', { mesh: 'mini', held: 'pole', tint: '#e0487a' }),
  R('Skis', 'carveskis', 'Carving Skis', 7, SKIS, [1.14, 1.34, .82, .90, .86], 'Race skis with a deep sidecut. Tip them over and they rail two clean lines.', { mesh: 'skis', held: 'pole', tint: '#e8b21c' }),
  R('Skis', 'parkskis', 'Park Skis', 9, SKIS, [1.00, 1.04, .92, 1.16, 1.18], 'Twin tips. Take off and land either way round.', { mesh: 'park', held: 'pole', tint: '#1fbf7a' }),
  R('Skis', 'powskis', 'Powder Skis', 12, SKIS, [1.10, 1.00, 1.34, 1.00, .90], 'Fat, rockered and made for bottomless days.', { mesh: 'fat', held: 'pole', tint: '#e2552d' }),
  R('Planks', 'mono', 'Monoski', 11, MONO, [1.08, 1.02, 1.28, .92, .86], 'Both feet side by side on one wide ski.', { mesh: 'mono', held: 'pole', tint: '#d9268c' }),
  R('Planks', 'skwal', 'Skwal', 13, SKWAL, [1.18, 1.34, .76, .90, .84], 'One foot in front of the other. Carves like a blade.', { mesh: 'skwal', tint: '#d59a1e' }),
  R('Bikes, sleds', 'scoot', 'Snowscoot', 15, SCOOT, [1.08, 1.06, .98, 1.02, 1.12], 'Stand up and steer with handlebars.', { mesh: 'scoot', tint: '#c22433' }),
  R('Bikes, sleds', 'bike', 'Ski Bike', 16, BIKE, [1.16, 1.02, .90, .92, .98], 'Sit, lean and let it run.', { mesh: 'bike', tint: '#1f8fd0' }),
  R('Bikes, sleds', 'skibob', 'Skibob', 17, BIKE, [1.24, 1.08, .88, .84, .80], 'Low, long and very fast.', { mesh: 'skibob', tint: '#e8a21c' }),
  R('Bikes, sleds', 'trike', 'Snow Trike', 18, BIKE, [1.02, 1.26, 1.08, .86, .82], 'Three skis. Very hard to knock off line.', { mesh: 'trike', tint: '#3fae49' }),
  R('Bikes, sleds', 'sit', 'Sit-Ski', 19, SIT, [1.14, 1.22, 1.02, .90, .94], 'The racing seat of adaptive skiing, on a sprung single ski.', { mesh: 'sit', held: 'rigger', tint: '#c8102e' }),
  R('Bikes, sleds', 'airboard', 'Airboard', 20, AIR, [1.22, .78, 1.24, .62, .90], 'Lie down, head first, on a cushion of air.', { mesh: 'airboard', tint: '#ee5a18' }),
];
// How you stand on it. Each nudges the stats
export const STYLES = [
  { name: 'Freeride', level: 1, add: [0, 0, 0, 0, 0], text: 'Balanced and relaxed.' },
  { name: 'Freestyle', level: 2, add: [-.02, 0, 0, .05, .08], text: 'Tall and loose: more pop and spin.' },
  { name: 'Racer', level: 6, add: [.05, .06, -.05, 0, -.04], text: 'Low and tight: more speed and grip.' },
  { name: 'Surfer', level: 10, add: [0, -.04, .12, 0, .02], text: 'Sat back and flowing: floats in powder.' },
];
// Things to learn. The skill button is E (top face button on a controller)
export const SKILLS = [
  { name: 'Slash', level: 3, how: 'Hold Down and press E: throw the tail out and spray a wall of snow.' },
  { name: 'Butter', level: 5, how: 'Hold E and steer on the snow to spin on the nose. Boards, skis and planks.' },
  { name: 'Tweak', level: 7, how: 'In the air, hold Shift to grab, then add E to stretch it out for more points.' },
  { name: 'Layback', level: 9, how: 'Deep in a carve, hold E to lay right back and drag your hand.' },
  { name: 'Big pop', level: 12, how: 'Hold E as you let go of a fully charged jump.' },
  { name: 'Wingsuit', level: 4, how: 'Press Jump again when you are high off the ground. Up to dive, down to float, Jump to fold it.' },
];
/** The emote wheel, in the order the engine knows them (it counts from 1) */
export const EMOTES = [
  { name: 'Wave', level: 1 }, { name: 'Point', level: 1 }, { name: 'Fist pump', level: 1 }, { name: 'Clap', level: 1 },
  { name: 'Dance', level: 3 }, { name: 'Airplane', level: 5 }, { name: 'Take a bow', level: 8 }, { name: 'Unbothered', level: 11 },
];
export const need = n => 600 * (n - 1) + 90 * (n - 1) ** 2;                       // XP it takes in all to reach level n
export const levelOf = xp => { let n = 1; while (n < 40 && xp >= need(n + 1)) n++; return n; };
export const earned = (score, metres, finished) => Math.round(score / 12 + metres / 5 + (finished ? 150 : 0));
export const COST = [2, 3, 4], STEP = .06;                                      // tune points for each of a stat's three tune-ups
export const points = (xp, tunes) => Math.floor(xp / 500) - Object.values(tunes).reduce((a, t) => a + t.reduce((b, k) => b + COST.slice(0, k).reduce((c, d) => c + d, 0), 0), 0);
export const statsOf = (ride, tune = [], style = 0) => ride.stats.map((s, i) => s + (tune[i] ?? 0) * STEP + STYLES[style].add[i]);
export const skillBits = level => SKILLS.reduce((a, s, i) => a | (level >= s.level) << i, 0);
/** what draw.js needs to know to show it */
export const shown = ride => ({ fam: ride.fam, mesh: ride.mesh, extra: ride.extra, held: ride.held, split: ride.split, bound: ride.bound !== false, shape: ride.shape ?? [1, 1, 0, 0], ink: ride.ink, tint: new Float32Array(lin(ride.tint ?? '#ffffff')) });
