// The Board Room: what is on the shelves, what you are trying on, and the cards that show it. The shop itself, the walk in and the camera are in the engine (engine/src/shop.rs).
import { GEAR, RACKS, LOOKS, key, plain, look } from './gear.js?v=68b4a4fe';
import { RIDES, STATS, STYLES, SKILLS, EMOTES, COST, need, points, statsOf, shown as rideLook } from './rides.js?v=68b4a4fe';
import { O } from './engine.js?v=68b4a4fe';
const TIERS = ['Standard', 'Rare', 'Epic', 'Legendary'], byStars = n => n <= 0 ? 0 : n <= 5 ? 1 : n <= 12 ? 2 : 3, byLevel = n => n <= 3 ? 0 : n <= 8 ? 1 : n <= 14 ? 2 : 3;
const AISLES = [['rides', 'Rides'], ['looks', 'Looks'], ['jacket', 'Jacket'], ['pants', 'Pants'], ['head', 'Head'], ['extras', 'Extras'], ['moves', 'Moves'], ['music', 'Music']], SHORT = { jacket: 'Color', trim: 'Second color', cut: 'Cut', style: 'Pattern', pants: 'Color', legs: 'Cut', legwear: 'Pattern' }, RACK = { jacket: 'Jacket', pants: 'Pants', head: 'Head', extras: 'Extras' };
// where the camera looks, which picture goes on the card, and what the rider does when they put it on
const PART = { jacket: 'torso', trim: 'torso', cut: 'torso', style: 'torso', pants: 'legs', legs: 'legs', legwear: 'legs', feet: 'feet', helmet: 'head', lens: 'head', buff: 'head', tone: 'head', hat: 'head', mitts: 'hands', board: 'ride', back: 'back' };
const FOCUS = { torso: 2, legs: 3, feet: 3, head: 1, hands: 6, ride: 4, back: 5, all: 0 }, REACT = { torso: 1, legs: 3, feet: 3, head: 2, hands: 4, ride: 6, back: 5, all: 1 };
const day = () => Math.floor((Date.now() - new Date().getTimezoneOffset() * 6e4) / 864e5);

export function shopfront({ $, el, num, store, ears, engine, view, jukebox, stars, on, tunes, orbit, touch, calm, root, dress, me, levelLine, chip }) {
  let aisle = 'rides', shelf = '', ride_ = null, item = null, been = false, open = false, here = false, cards = [], spare = new Map();             // ride_ and item: something locked that is only being tried on
  const box = $('#racks'); const have = () => stars.reduce((a, s) => a + (s & 1) + (s >> 1 & 1) + (s >> 2 & 1), 0), loaned = () => store.get('ride-loan') === day(), today = () => LOOKS[1 + day() % (LOOKS.length - 1)], needs = o => Math.max(0, ...key.map(k => GEAR[k].items[o[k] ?? 0][2]));
  // anything you have no right to any more (yesterday's borrowed look) goes back on its hanger
  if (!loaned()) for (const k of key) if ((GEAR[k].items[on[k]]?.[2] ?? 99) > have()) on[k] = 0;
  const wearing = () => item ? { ...on, ...item.on } : on, riding = () => ride_ ?? me.ride(), flat = r => r.fam >= 4;
  $('#benches').replaceChildren(...AISLES.map(([id, name]) => { const b = el('button', name); b.type = 'button'; b.setAttribute('role', 'tab'); b.dataset.bench = id; return b; }));
  $('#benches').addEventListener('click', e => { const to = e.target.dataset.bench; if (!to || to === aisle) return; aisle = to; shelf = ''; drop(); orbit.turn = 0; ears.wake(); ears.play('page'); stock(); $('#racks').scrollTop = 0; });
  function drop() { if (ride_ || item) { ride_ = item = null; dress(); } }
  const focus = () => aisle === 'rides' ? 4 : RACK[aisle] ? FOCUS[PART[shelf]] : 0;

  // ---------------------------------------------------------------- cards. Their pictures are drawn a couple at a time, so nothing stutters
  function card({ id, name, tier = 0, tag = '', worn = false, tried = false, shut = false, wide = false, pic, act }) {
    const b = el('button', '', `item t${tier}${shut ? ' shut' : ''}${wide ? ' wide' : ''}`); b.type = 'button'; b.setAttribute('aria-pressed', worn || tried); b.setAttribute('aria-label', `${name}, ${TIERS[tier]}${worn ? ', on' : ''}${tag ? `, ${tag}` : ''}`); const c = el('canvas'); c.setAttribute('aria-hidden', 'true'); const foot = el('span', name); b.append(c, foot); if (worn) b.append(el('i', 'On', 'on_')); else if (tag) b.append(el('i', tag)); b.addEventListener('click', () => { ears.wake(); act(b); }); cards.push({ c, pic, id, want: id + JSON.stringify(pic().sig ?? 0), done: '' }); return b;
  }
  function paint(n) {
    if (!open || !here) return; for (const q of cards) { if (!n) return; const { want } = q; if (q.done === want) continue; const old = spare.get(want); if (old) { q.c.width = q.c.height = old.width; q.c.getContext('2d').drawImage(old, 0, 0); q.done = want; continue; }
      const { sig, ...how } = q.pic(); if (!view.thumb(q.c, how)) { q.tries = (q.tries ?? 0) + 1; continue; } const keep = document.createElement('canvas'); keep.width = keep.height = q.c.width; keep.getContext('2d').drawImage(q.c, 0, 0); if (spare.size > 160) spare.clear(); spare.set(want, keep); q.done = want; n--; }
  }
  // your name on the board. While you type, the board turns round so you can read its base
  const tidy = s => [...s.normalize('NFC').toLocaleUpperCase('en-US').replace(/[^\p{L}\p{M}\p{N} .!?&'’+#*-]/gu, '').replace(/\s+/g, ' ').trimStart()].slice(0, 12).join(''); let sign = tidy(store.text('ride-name') ?? '').trim(), later = 0; view.name(sign);
  function signRow() {
    const l = el('label', '', 'sign_'), i = el('input'); i.type = 'text'; i.maxLength = 24; i.placeholder = 'BOSATEK'; i.value = sign = tidy(store.text('ride-name') ?? '').trim(); i.autocomplete = 'off'; i.spellcheck = false; i.enterKeyHint = 'done'; l.append(el('span', 'Name on your board'), i);
    i.addEventListener('input', () => { const at = i.selectionStart, v = tidy(i.value); if (v !== i.value) { i.value = v; i.setSelectionRange(at, at); } sign = v.trim(); store.set('ride-name', sign); view.name(sign); clearTimeout(later); later = setTimeout(() => { for (const q of cards) q.want = q.id + JSON.stringify(q.pic().sig ?? 0); }, 350); });
    i.addEventListener('focus', () => { orbit.turn = Math.PI + .3; }); i.addEventListener('blur', () => { orbit.turn = 0; ears.play('equip'); }); i.addEventListener('keydown', e => { e.stopPropagation(); if (e.key === 'Enter' || e.key === 'Escape') i.blur(); }); i.addEventListener('keyup', e => e.stopPropagation()); return l;
  }
  const kinds = (list, now, pick) => { const p = el('div', '', 'kinds'); for (const [id, name] of list) p.append(chip(name, id === now, false, '', () => { pick(id); ears.play('page'); })); return p; };
  /// The strip under the shelves: what is in your hands, how good it is, and what it takes
  function label(name, tier, say, more) { const d = el('div', '', `label t${tier}`), h = el('div', '', 'name'); h.append(el('b', name), el('em', TIERS[tier])); d.append(h); if (say) d.append(el('p', say)); if (more) d.append(more); $('#pick').replaceChildren(d); $('#pick').hidden = false; }
  const starLine = n => n > have() ? `Opens at ${n} stars. You have ${have()}. Stars come from the campaign.` : '';

  // ---------------------------------------------------------------- the aisles
  function rides() {
    const now = riding(), lv = me.level(), groups = [...new Set(RIDES.map(r => r.group))]; if (!groups.includes(shelf)) shelf = now.group; box.append(kinds(groups.map(g => [g, g]), shelf, g => { shelf = g; stock(); })); if (shelf === RIDES[0].group) box.append(signRow()); const grid = el('div', '', 'shelf');
    for (const r of RIDES.filter(r => r.group === shelf).sort((a, b) => a.level - b.level)) grid.append(card({ id: 'r' + r.id, name: r.name, tier: byLevel(r.level), tag: r.level > lv ? `Level ${r.level}` : '', worn: !ride_ && r === now, tried: ride_ === r, shut: r.level > lv, pic: () => ({ part: 'ride', flat: flat(r), long: r.fam === 1 && r.id !== 'mini' || r.fam === 2 || r.fam === 3 ? 2.05 : flat(r) ? 1.75 : 1.62 * Math.max(1, r.shape?.[0] ?? 1), dress: { ...look(on), ride: rideLook(r) }, sig: r.mesh ? 0 : [sign, r.ink ? 0 : on.board] }), act: () => { if (r.level > lv) ride_ = r; else { ride_ = null; store.set('ride-rig', r.id); } dress(); engine.shop_react(6); ears.play(r.level > lv ? 'tick' : 'equip'); stock(); } })); box.append(grid);
    const shut = now.level > lv, free = points(me.xp(), tunes), tune = shut ? [0, 0, 0, 0, 0] : tunes[now.id] ??= [0, 0, 0, 0, 0], got = statsOf(now, tune, me.mood()), more = el('div'), list = el('dl', '', 'stats');
    STATS.forEach((name, i) => { const d = el('div'), dd = el('dd'), bar = el('i'), fill = el('u'); fill.style.transform = `scaleX(${Math.min(1, Math.max(.04, (got[i] - .5) / 1.05)).toFixed(3)})`; bar.append(fill); dd.append(bar); d.append(el('dt', name), dd); list.append(d); if (shut) return; const k = tune[i], up = el('button', k >= COST.length ? 'Max' : `+ ${COST[k]}`); up.type = 'button'; up.disabled = k >= COST.length || free < COST[k]; up.setAttribute('aria-label', k >= COST.length ? `${name} is fully tuned` : `Tune up ${name.toLowerCase()}, ${COST[k]} points`); up.addEventListener('click', () => { tune[i]++; store.set('ride-tune', tunes); ears.wake(); ears.play('tune'); dress(); stock(); }); dd.append(up); });
    more.append(list, el('p', shut ? `Opens at level ${now.level}. ${num(need(now.level) - me.xp())} XP to go.` : `${num(free)} tune-up point${free === 1 ? '' : 's'} to spend. One arrives every 500 XP.`, 'free')); label(now.name, byLevel(now.level), now.text, more);
  }
  const FIXED = ['tone', 'board', 'hat', 'back'], same = (o, by) => key.every(k => FIXED.includes(k) || by[k] === (o[k] ?? 0)), full = o => { const q = { ...plain, ...o }; for (const k of FIXED) q[k] = o[k] ?? on[k]; return q; };
  function looks() {
    const t = today(), n = have(), grid = el('div', '', 'shelf'), put = (l, daily) => { const cost = needs(l.on), free = cost <= n || daily, worn = !item && same(l.on, on); return card({ id: 'l' + l.name + (daily ? '!' : ''), name: daily ? `Today’s look: ${l.name}` : l.name, tier: byStars(cost), wide: daily, tag: daily && cost > n ? 'Yours till midnight' : free ? '' : `${cost} ★`, worn, tried: item?.look === l, shut: !free, pic: () => ({ part: 'all', dress: { ...look(full(l.on)), ride: rideLook(riding()) }, sig: FIXED.map(k => on[k]) }), act: () => { if (free) { if (cost > n) store.set('ride-loan', day()); item = null; Object.assign(on, full(l.on)); store.set('ride-gear', on); } else item = { look: l, on: full(l.on) }; dress(); engine.shop_react(1); ears.play(free ? 'equip' : 'tick'); stock(); } }); };
    grid.append(put(t, true), ...LOOKS.filter(l => l !== t).map(l => put(l, false))); box.append(grid); const again = el('div', '', 'kinds'); again.append(chip('Surprise me', false, false, '', () => { item = null; for (const k of key) { if (FIXED.includes(k)) continue; const can = GEAR[k].items.map((q, i) => i).filter(i => GEAR[k].items[i][2] <= n); on[k] = can[Math.random() * can.length | 0]; } store.set('ride-gear', on); dress(); engine.shop_react(1); ears.play('equip'); stock(); })); box.append(again);
    const now = item?.look ?? LOOKS.find(l => same(l.on, on)); label(now?.name ?? 'Your own mix', now ? byStars(needs(now.on)) : 0, now && item ? starLine(needs(now.on)) : 'A look is a place to start. Change any part of it in the other aisles. There is a new one to borrow every day.');
  }
  function gear() {
    const list = RACKS[RACK[aisle]], n = have(); if (!list.includes(shelf)) shelf = list[0]; box.append(kinds(list.map(k => [k, SHORT[k] ?? GEAR[k].name]), shelf, k => { shelf = k; orbit.turn = 0; if (item) drop(); stock(); })); if (shelf === 'board') box.append(signRow()); const k = shelf, grid = el('div', '', 'shelf'), at = item?.k === k ? item.i : on[k];
    GEAR[k].items.forEach(([name, , cost], i) => { const free = cost <= n || on[k] === i && loaned(); grid.append(card({ id: k + i, name: k === 'tone' ? `Skin ${name}` : name, tier: byStars(cost), tag: free ? '' : `${cost} ★`, worn: !item && on[k] === i, tried: item?.k === k && item.i === i, shut: !free, pic: () => k === 'back' ? { part: 'back', dress: { ...look({ ...on, back: i }), ride: rideLook(riding()) }, sig: [on.jacket, on.trim, on.style] } : { part: PART[k], dress: { ...look({ ...on, [k]: i }), ride: rideLook(PART[k] === 'ride' ? RIDES[0] : riding()) }, sig: PART[k] === 'ride' ? sign : Object.keys(GEAR).filter(q => q !== k && (PART[q] === PART[k] || q === 'jacket' || q === 'pants')).map(q => on[q]) }, act: () => { if (free) { item = null; on[k] = i; store.set('ride-gear', on); } else item = { k, i, on: { [k]: i } }; dress(); engine.shop_react(REACT[PART[k]]); ears.play(free ? 'equip' : 'tick'); stock(); } })); }); box.append(grid);
    const [name, , cost] = GEAR[k].items[at] ?? GEAR[k].items[0]; label(k === 'tone' ? `Skin ${name}` : name, byStars(cost), item ? starLine(cost) : k === 'board' && me.ride().id !== 'aden' ? 'These colors are for the All-Mountain board. Pick it in Rides to see them.' : GEAR[k].name);
  }
  function moves() {
    const lv = me.level(), now = me.mood(), grid = el('div', '', 'shelf'); EMOTES.forEach((m, i) => grid.append(card({ id: 'm' + i, name: m.name, tier: byLevel(m.level), tag: m.level > lv ? `Level ${m.level}` : '', shut: m.level > lv, pic: () => ({ part: 'all', emote: i + 1, dress: { ...look(on), ride: rideLook(riding()) }, sig: key.map(k => on[k]) }), act: () => { engine.emote(i + 1); ears.play('close'); label(m.name, byLevel(m.level), m.level > lv ? `Opens at level ${m.level}.` : touch ? 'Tap Emote while you ride and pick it. In the air it is worth points.' : `Hold T while you ride and pick it, or press ${i + 1}. In the air it is worth points.`); } }))); box.append(el('h2', 'Emotes'), grid);
    const f = el('div', '', 'kinds'); f.append(...STYLES.map((s, i) => chip(s.name, i === now, s.level > lv, `Level ${s.level}`, () => { store.set('ride-mood', i); dress(); stock(); }))); box.append(el('h2', 'Riding style'), f, el('p', STYLES[now].text, 'note')); const list = el('ul', '', 'skills'); for (const s of SKILLS) { const li = el('li', '', s.level > lv ? 'shut' : ''); li.append(el('b', s.name), el('span', s.level > lv ? `Opens at level ${s.level}. ${s.how}` : s.how)); list.append(li); } box.append(el('h2', 'Skills'), list); $('#pick').hidden = true;
  }
  function songs() {
    const f = el('div', '', 'kinds'); f.append(...jukebox.names.map((n, i) => chip(n, jukebox.on && i === jukebox.at, false, '', () => jukebox.pick(i)))); const g = el('div', '', 'kinds'); g.append(chip(jukebox.on ? 'Music on' : 'Music off', jukebox.on, false, '', () => jukebox.set(!jukebox.on)), chip('Play your own files', false, false, '', () => $('#files').click()));
    const loud = el('label', 'Music volume', 'loud'), bar = el('input'); bar.type = 'range'; bar.min = 0; bar.max = 1; bar.step = .05; bar.value = jukebox.level; bar.addEventListener('input', () => jukebox.loud(+bar.value)); loud.append(bar); box.append(el('h2', 'Songs'), f, el('h2', 'Player'), g, loud, el('p', 'The songs are made by the game as you play. Your own files stay on this device. N skips to the next one.', 'note')); $('#pick').hidden = true;
  }
  /// Put everything back on the shelves the way it is now
  function stock() {
    if (!open) return; levelLine(); for (const b of $('#benches').children) b.setAttribute('aria-selected', b.dataset.bench === aisle); const at = $('#racks').scrollTop, focused = document.activeElement?.getAttribute?.('aria-label'); cards = []; box.replaceChildren();
    if (aisle === 'rides') rides(); else if (aisle === 'looks') looks(); else if (aisle === 'moves') moves(); else if (aisle === 'music') songs(); else gear(); $('#stars').textContent = aisle === 'music' ? jukebox.on ? `Playing ${jukebox.names[jukebox.at]}` : 'Music is off' : aisle === 'rides' || aisle === 'moves' ? `Level ${me.level()} · ${me.toNext()}` : `${have()} of ${stars.length * 3} ★`; $('#racks').scrollTop = at;
    for (const q of cards) { const old = spare.get(q.want); if (old) { q.c.width = q.c.height = old.width; q.c.getContext('2d').drawImage(old, 0, 0); q.done = q.want; } } if (focused) [...box.querySelectorAll('.item')].find(b => b.getAttribute('aria-label')?.split(',')[0] === focused.split(',')[0])?.focus({ preventScroll: true });
  }
  return {
    signRow, get open() { return open; }, get here() { return here; }, get riding() { return riding(); }, get wearing() { return wearing(); }, stock,
    go(to, on_) { aisle = to; shelf = on_ ?? ''; if (open) stock(); },
    /// The first time you unclip and walk in. After that it is only a few steps, and with reduced motion none
    enter() { open = true; here = false; shelf = ''; orbit.turn = 0; root.dataset.shop = 'walk'; const r = view.half(rideLook(me.ride())) || .9; engine.shop_ride(r, flat(me.ride()) ? 1 : 0); engine.shop(calm ? 3 : been ? 2 : 1); been = true; $('#skipwalk').textContent = touch ? 'Skip' : 'Skip  (any key)'; stock(); },
    leave() { open = here = false; delete root.dataset.shop; drop(); engine.shop(0); cards = []; },
    skip() { if (open && !here) engine.shop_skip(); },
    /// Every frame: where to look, which way you are turned, and the next couple of pictures
    step(out) { if (!open) return; const r = rideLook(riding()), h = view.half(r); if (h) engine.shop_ride(h, flat(riding()) ? 1 : 0); engine.shop_look(focus(), orbit.turn); if (!here && out[O.apart] === 2) { here = true; root.dataset.shop = 'here'; $('#play').focus({ preventScroll: true, focusVisible: false }); } },
    paint,
  };
}
