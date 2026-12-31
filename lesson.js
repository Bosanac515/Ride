// The lesson: one thing at a time, on a slope made for it. Each step waits until you have done it, whatever you are holding: keys, a phone or a controller.
import { O } from './engine.js?v=e5bd84fe';
import { trick } from './campaign.js?v=e5bd84fe';
const SEED = 77, PLACES = { open: 0, ramps: 1812, rails: 4212, wide: 6012 }, mph = v => v * 2.237;
// {Key} becomes a key cap. `ok` says how far along you are, from 0 to 1. `h`: what happened since the step began
const STEPS = [
  { name: 'Turn', where: 'open', kb: 'Hold {←} and {→} to turn. Try both.', touch: 'Drag left and right to turn. Try both.', pad: 'Turn with the {left stick}. Try both ways.', ok: h => (Math.min(h.left, .7) + Math.min(h.right, .7)) / 1.4 },
  { name: 'Go faster', kb: 'Hold {↑} to tuck. Get to 55 mph.', touch: 'Drag up to tuck. Get to 55 mph.', pad: 'Push {up} to tuck. Get to 55 mph.', ok: (h, o) => mph(o[O.speed]) / 55 },
  { name: 'Slow down', kb: 'Hold {↓} to brake. Get below 20 mph.', touch: 'Drag down to brake. Get below 20 mph.', pad: 'Pull {down} to brake. Get below 20 mph.', ok: (h, o) => h.t < .3 ? 0 : (h.from - mph(o[O.speed])) / Math.max(1, h.from - 20) },
  { name: 'Carve', kb: 'Pick up speed, then hold {←} or {→} and keep holding. The board tips up until only its edge cuts the snow. Let go to finish.', touch: 'Pick up speed, then drag to one side and stay there. The board tips up until only its edge cuts the snow.', pad: 'Pick up speed, then hold the {left stick} to one side. The board tips up until only its edge cuts the snow.', ok: h => h.carve ? 1 : 0 },
  { name: 'Jump', kb: 'Hold {Space} to crouch. Let go to jump. The longer you hold, the higher you go.', touch: 'Hold Jump to crouch. Let go to jump. The longer you hold, the higher you go.', pad: 'Hold {A} to crouch. Let go to jump. The longer you hold, the higher you go.', ok: h => h.pop ? 1 : 0 },
  { name: 'Spin', where: 'ramps', kb: 'Ride up a ramp and let go of {Space} at the top. In the air, hold {←} or {→} to spin, and let go before you land.', touch: 'Ride up a ramp and let go of Jump at the top. In the air, drag left or right to spin, and let go before you land.', pad: 'Ride up a ramp and let go of {A} at the top. In the air, hold the stick left or right to spin.', ok: h => h.tricks.some(t => t.half) ? 1 : 0 },
  { name: 'Flip', where: 'ramps', kb: 'Off the next ramp, hold {↓} for a backflip or {↑} for a front flip. Go once around, then let go.', touch: 'Off the next ramp, drag down for a backflip or up for a front flip. Go once around, then let go.', pad: 'Off the next ramp, pull {down} for a backflip or {up} for a front flip. Go once around, then let go.', ok: h => h.tricks.some(t => t.flips) ? 1 : 0 },
  { name: 'Grab', where: 'ramps', kb: 'In the air, hold {Shift} to grab the board. The longer you hold it, the more it pays.', touch: 'In the air, hold Boost to grab the board. The longer you hold it, the more it pays.', pad: 'In the air, hold {B} to grab the board. The longer you hold it, the more it pays.', ok: h => h.tricks.some(t => t.grab) ? 1 : 0 },
  { name: 'Boost', start: g => g.engine.fill(), kb: 'Tricks and close calls fill the boost bar, bottom left. On the snow, hold {Shift} to use it.', touch: 'Tricks and close calls fill the boost bar, bottom left. On the snow, hold Boost to use it.', pad: 'Tricks and close calls fill the boost bar, bottom left. On the snow, hold {B} to use it.', ok: h => h.burn / 1.1 },
  { name: 'Rails', where: 'rails', kb: 'Steer at a rail and ride straight onto it. You slide on your own. {Space} hops you off.', touch: 'Steer at a rail and ride straight onto it. You slide on your own. Jump hops you off.', pad: 'Steer at a rail and ride straight onto it. You slide on your own. {A} hops you off.', ok: h => h.rail ? 1 : 0 },
  { name: 'Skills', where: 'wide', kb: 'Skills open as you level up. Try one now: hold {↓} and press {E} to throw up a wall of snow. That one is a slash.', touch: 'Skills open as you level up. Try one now: drag down and tap Skill to throw up a wall of snow. That one is a slash.', pad: 'Skills open as you level up. Try one now: pull {down} and press {X} to throw up a wall of snow. That one is a slash.', ok: h => h.skill ? 1 : 0 },
  { name: 'Shove', where: 'wide', start: g => g.rival(true), end: g => g.rival(false), kb: 'In races everybody is solid. Get beside Mads and press {F}. Two shoves put him down, or one while you boost. When your own balance bar runs out, you go down.', touch: 'In races everybody is solid. Get beside Mads and tap Shove. Two shoves put him down, or one while you boost. When your own balance bar runs out, you go down.', pad: 'In races everybody is solid. Get beside Mads and press {left trigger}. Two shoves put him down, or one while you boost.', ok: h => h.down ? 1 : h.shove ? .5 : 0 },
  { name: 'Emotes', kb: 'Hold {T}, point at one, and let go. {1} to {8} work too. In the air it scores.', touch: 'Tap Emote and pick one. In the air it scores.', pad: 'Push the {right stick} toward one and let it go. In the air it scores.', ok: h => h.emote ? 1 : 0 },
  { name: 'Look around', kb: 'Hold {C} to look behind you. {V} puts you behind your own goggles. Press it again to come back out.', touch: 'Tap First person, top right, to look out of your own goggles. Tap it again to come back out.', pad: 'Hold {Y} to look behind you.', ok: h => h.look ? 1 : 0 },
];
export const AFTER = [
  ['Campaign', '25 missions, up to three stars each. Stars open clothes.'], ['Levels', 'Every ride earns XP. Levels open boards, skis, sleds, skills and emotes. Night and storms pay 20% more.'], ['The Board Room', 'Change what you ride and wear, put your name on your board, and spend tune-up points.'],
  ['Races', 'First to the door, last one standing, or most takedowns.'], ['Heli Drop and Base Camp', 'Deep snow on a new mountain every time. Watch for the slope letting go.'], ['Any time', 'R starts over, P pauses, N plays the next song.', 'Pause is at the top right. Starting over and leaving are in there.'],
];
export function school({ $, el, engine, ears, travel, rival, touch, root, store, pop, done, cut }) {
  let on = false, i = 0, h = null, won = 0, at = 0, moving = false; const G = { engine, rival }, card = $('#lesson'), said = () => touch ? 'touch' : [...navigator.getGamepads?.() ?? []].some(g => g?.connected) ? 'pad' : 'kb';
  const words = s => s.split(/(\{[^}]+\})/).filter(Boolean).map(w => w[0] === '{' ? el('kbd', w.slice(1, -1)) : document.createTextNode(w));
  function step(n) {
    i = n; const s = STEPS[i]; won = 0; h = { t: 0, left: 0, right: 0, burn: 0, from: 0, tricks: [] }; card.className = ''; $('#lesson small').textContent = `Lesson ${i + 1} of ${STEPS.length}`; $('#lesson b').textContent = s.name; $('#lesson p').replaceChildren(...words(s[said()])); $('#lesson u').style.transform = 'scaleX(0)'; card.hidden = false;
    const go = () => { s.start?.(G); moving = false; }; if (s.where && s.where !== at) { at = s.where; moving = true; if (n) cut(() => { travel(PLACES[at]); go(); }); else { travel(PLACES[at]); go(); } } else go();
  }
  const next = () => { STEPS[i].end?.(G); if (i + 1 < STEPS.length) step(i + 1); else { store.set('ride-schooled', 1); stop(); done(); } };
  function stop() { if (!on) return; STEPS[i].end?.(G); on = false; at = 0; card.hidden = true; delete root.dataset.lesson; engine.school(0); }
  $('#lesson button').addEventListener('click', () => { ears.play('tick'); next(); $('#gl').focus(); });
  return {
    get on() { return on; }, get at() { return i; }, get steps() { return STEPS.length; }, stop, skip() { if (on && !moving) next(); }, seed: SEED,
    start() { on = true; at = 0; root.dataset.lesson = ''; step(0); },
    /// Something the engine or the page says happened
    heard(kind, a, b) { if (!on || won) return; if (kind === 1) h.tricks.push(trick(a)); else if (kind === 21) h.carve = 1; else if (kind === 14) h.pop = 1; else if (kind === 5) h.rail = 1; else if (kind === 22) h.skill = 1; else if (kind === 24) h.shove = 1; else if (kind === 25) h.down = 1; else if (kind === 'emote') h.emote = 1; else if (kind === 'look') h.look = 1; },
    step(dt, o, k) {
      if (!on || moving) return; h.t += dt; if (h.t < .1) h.from = Math.max(h.from, mph(o[O.speed])); if (o[O.state] === 0) { if (k.x < -.4) h.left += dt; if (k.x > .4) h.right += dt; if (o[O.burning] > 0) h.burn += dt; } if (k.back && h.t > .4) h.look = 1;
      if (won) { if ((won += dt) > 1.5) next(); return; } if (o[O.down] > (at === 'open' ? 1700 : at === 'ramps' ? 4080 : at === 'rails' ? 5900 : 12000)) { const s = at; at = 0; moving = true; cut(() => { travel(PLACES[s]); at = s; STEPS[i].start?.(G); moving = false; }); return; }          // ran out of slope: back up to the top of it
      const p = Math.min(1, Math.max(0, STEPS[i].ok(h, o))); $('#lesson u').style.transform = `scaleX(${p.toFixed(3)})`; if (p >= 1) { won = .001; card.className = 'won'; ears.play('star'); }
    },
  };
}
