// Riding with friends. Talks to worker/worker.js, which only passes lines between the riders in a room: every
// game runs on its own computer and tells the others where its rider is. On a host with no server (plain static
// files) `check` finds nothing and none of this shows.
import { voice } from './voice.js?v=68b4a4fe';
import { plain, look } from './gear.js?v=68b4a4fe';
import { RIDES, shown as rideLook } from './rides.js?v=68b4a4fe';

const LANES = [0, -2.4, 2.4, -4.8, 4.8, -7], NUMBERS = 32, LOW = .8;
export const MEETS = [{ id: 'run', name: 'Race down The Run' }, { id: 'free', name: 'Free ride' }, { id: 'heli', name: 'Heli drop' }];
const tidy = s => [...String(s ?? '').normalize('NFC').toLocaleUpperCase('en-US').replace(/[^\p{L}\p{M}\p{N} .!?&'’+#*-]/gu, '').replace(/\s+/g, ' ').trim()].slice(0, 12).join('');
const gear = on => Object.fromEntries(Object.keys(plain).map(k => [k, Number.isInteger(on?.[k]) && on[k] >= 0 && on[k] < 64 ? on[k] : 0]));
const clock = t => `${t / 60 | 0}:${(t % 60).toFixed(1).padStart(4, '0')}`;

export function online({ $, el, store, engine, view, ears, mine, onGo, onChange }) {
  const box = $('#online'), peers = new Map();
  let there = false, role = null, banned = false, used = 0, warned = false, ws = null, me = '', code = '', err = '', good = '', busy = false, pick = 'run', run = null, runs = 0, sent = 0, stirred = 0, last = [0, 0, 0], beat = 0, hud = 0, myTime = 0, bans = null;
  const hosting = () => me === 'host';
  const talk = voice({ ears, send: o => send(o), me: () => me, changed: () => { draw(); micLabel(); }, failed: id => { err = id === null ? 'No microphone, or it was not allowed.' : `Voice could not connect to ${peers.get(id)?.name ?? 'a rider'}. Some networks block direct calls.`; onChange(id === null ? ['No microphone', 'Allow it in your browser to talk'] : ['Voice did not connect', peers.get(id)?.name ?? '']); draw(); } });
  function micLabel() { const b = $('#mic'); b.hidden = !me; b.textContent = !talk.on ? 'Voice off' : talk.muted ? 'Mic muted' : 'Mic on'; b.setAttribute('aria-pressed', talk.on && !talk.muted); }
  $('#mic').addEventListener('click', () => talk.toggle());
  // the day turns over at midnight UTC: say when that is where you are
  const back = () => new Date(new Date().setUTCHours(24, 0, 0, 0)).toLocaleTimeString('en-US', { hour: 'numeric', minute: '2-digit' });
  const name = () => tidy(store.text('ride-name')) || 'BOSATEK';
  const invite = /^#room=([A-Za-z]{4})$/.exec(location.hash)?.[1].toUpperCase() ?? '';

  async function ask(path, body) {
    const r = await fetch(path, body === undefined ? { cache: 'no-store' } : { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) });
    return { ok: r.ok, status: r.status, data: await r.json().catch(() => null) };
  }
  async function check() {
    try { const { data } = await ask('hello'); if (data?.ride === 1) { there = true; role = data.role; banned = data.banned; used = data.used ?? 0; onChange(); draw(); } } catch { /* no server here */ }
  }

  // ------------------------------------------------------------ the room
  const send = o => { if (ws?.readyState === 1) ws.send(JSON.stringify(o)); };
  const hello = () => send({ t: 'hi', n: name(), g: gear(mine().on), r: mine().ride });
  /// The room is over for us, for the reason in `why`: a close code, or the same number said in a message just before it
  function ended(why) {
    const s = ws; ws = null; busy = false; talk.forget(); drop(); me = ''; run = null; micLabel(); s?.close(1000);
    if (why === 4008) { used = 1; err = `Riding with friends is used up for today. It comes back at ${back()}. You can still ride on your own.`; draw(); onChange(['Online is done for today', `Back at ${back()}. Keep riding on your own`]); return; }
    err = { 4000: 'The host left, so the room closed.', 4004: 'No room with that code.', 4029: 'That room is full.' }[why] ?? 'The connection dropped.'; draw(); onChange();
  }
  function join(as, to, tries = 0) {
    leave(); busy = true; err = ''; code = to; draw();
    const s = new WebSocket(`${location.protocol === 'https:' ? 'wss' : 'ws'}://${location.host}/room/${to}${as === 'host' ? '?as=host' : ''}`); ws = s;
    s.onmessage = e => { if (ws === s && typeof e.data === 'string') line(e.data); };
    s.onclose = e => { if (ws !== s) return; if (e.code === 4009 && tries < 5) { ws = null; return join('host', fresh(), tries + 1); } ended(e.code); };
  }
  const drop = () => { for (const p of peers.values()) engine.net_gone(p.slot); peers.clear(); };
  function leave() { talk.forget(); const s = ws; ws = null; drop(); me = ''; run = null; busy = false; err = good = ''; s?.close(1000); micLabel(); }
  const fresh = () => Array.from(crypto.getRandomValues(new Uint8Array(4)), x => 'ABCDEFGHJKLMNPQRSTUVWXYZ'[x % 24]).join('');
  const slot = () => { const used = new Set([...peers.values()].map(p => p.slot)); for (let i = 0; i < 5; i++) if (!used.has(i)) return i; return -1; };
  function peer(id) { let p = peers.get(id); if (!p) { const at = slot(); if (at < 0) return null; p = { slot: at, name: 'RIDER', on: { ...plain }, ride: RIDES[0].id, at: null, time: 0, g: 0 }; peers.set(id, p); } return p; }
  function line(text) {
    const tab = text.indexOf('\t'); if (tab < 1) return; const who = text.slice(0, tab); let m; try { m = JSON.parse(text.slice(tab + 1)); } catch { return; }
    if (who === '!') { me = String(m.you); busy = false; hello(); micLabel(); draw(); onChange(); return; }
    if (who === '+') { hello(); talk.announce(); return; }
    if (who === '*') { if (m?.out) return ended(4008); used = +m?.low || used; if (!warned) { warned = true; onChange(['Online is nearly used up', `${Math.max(1, Math.round((1 - used) * 100))}% left for today`]); } draw(); return; }
    if (who === '-') { if (m === 'host') return ended(4000); const p = peers.get(m); talk.gone(m); if (p) { engine.net_gone(p.slot); peers.delete(m); ears.play('page'); draw(); } return; }
    if (m?.t === 'v' || m?.t === 'rtc') { talk.hear(who, m); return; }
    if (m?.t === 's') {
      const p = peers.get(who); if (!p || !run || m.g !== run.n || !Array.isArray(m.a) || m.a.length !== NUMBERS) return;
      p.g = m.g; p.at = m.a.map(Number); engine.view('net', NUMBERS).set(p.at); engine.net_hear(p.slot);
    } else if (m?.t === 'hi') {
      const known = peers.has(who), p = peer(who); if (!p) return; p.name = tidy(m.n) || 'RIDER'; p.on = gear(m.g); p.ride = RIDES.find(r => r.id === m.r)?.id ?? RIDES[0].id;
      if (!known) ears.play('equip'); if (run) view.rivals(dresses()); draw();
    } else if (m?.t === 'go' && who === 'host') {
      const to = MEETS.find(x => x.id === m.pick); if (!to || !Number.isInteger(m.seed) || !Number.isInteger(m.n)) return;
      start(to.id, m.seed, [0, 1, 2, 3].includes(m.sky) ? m.sky : 0, m.n);
    } else if (m?.t === 'done') {
      const p = peers.get(who); if (p && run && m.g === run.n && m.time > 0 && m.time < 36000) { p.time = +m.time; p.doneIn = m.g; results(); }
    }
  }

  // ------------------------------------------------------------ a ride together
  function start(id, seed, sky, n) {
    run = { pick: id, seed, sky, n, go: id === 'heli' ? 0 : performance.now() + 3200 }; myTime = 0; stirred = performance.now(); for (const p of peers.values()) { p.time = 0; p.at = null; p.doneIn = 0; }
    hello(); onGo(run);
  }
  const dresses = () => { const list = Array.from({ length: 5 }, () => ({ ...look(plain), ride: rideLook(RIDES[0]), sign: 'BOSATEK' })); for (const p of peers.values()) list[p.slot] = { ...look(p.on), ride: rideLook(RIDES.find(r => r.id === p.ride)), sign: p.name }; return list; };
  /// After the mountain is made: put empty places on it for the others, and stand a little to one side
  function place() { engine.online(); view.rivals(dresses()); const all = ['host', ...[me, ...peers.keys()].filter(x => x !== 'host').sort()]; engine.net_lane(LANES[Math.max(0, all.indexOf(me))] ?? 0); }
  /// Every frame of a ride. `still`: paused or finished, when a word now and then is enough
  function tick(now, still) {
    if (!ws || ws.readyState !== 1) return; if (now - beat > 25000) { beat = now; ws.send('ping'); }
    if (!run || now - sent < (still ? 1000 : 80)) return; engine.net_tell(); const a = engine.view('net', NUMBERS);
    const moved = Math.hypot(a[0] - last[0], a[1] - last[1], a[2] - last[2]) > .05; if (moved) stirred = now; else if (now - sent < 500 || now - stirred > 60000) return;      // a minute without moving and we go quiet, so the room can sleep
    last = [a[0], a[1], a[2]]; sent = now;
    send({ t: 's', g: run.n, a: Array.from(a, x => Math.round(x * 1000) / 1000) });
  }
  function done(time) { if (!run || myTime) return; myTime = time; send({ t: 'done', g: run.n, time: Math.round(time * 10) / 10 }); results(); }
  function results() {
    const list = [...peers.values()].filter(p => p.doneIn === run?.n).map(p => [p.name, p.time]); if (myTime) list.push([`${name()} (you)`, myTime]); list.sort((a, b) => a[1] - b[1]);
    if (run?.pick === 'run' && document.documentElement.className === 'finished') $('#did').replaceChildren(...list.map(([n, t], i) => el('li', `${i + 1}. ${n}  ${clock(t)}`, i ? '' : 'done')));
  }
  /// Friends get louder as you come near. In the menus and before the start, everyone is at your side
  function sound(out, riding) {
    if (!talk.on) return; if (!riding || !run) return talk.place(null);
    engine.net_tell(); const a = engine.view('net', NUMBERS); talk.place([a[0], a[1], a[2]], [out[20], out[21], out[22]], id => { const p = peers.get(id); return p?.g === run.n ? p.at : null; });
  }
  /// Who is where, in the corner of the screen
  function board(now, showing) {
    const list = $('#mates'); if (!showing || !run || !peers.size) { list.hidden = true; return; } if (now - hud < 250) return; hud = now; engine.net_tell(); const a = engine.view('net', NUMBERS), here = [a[0], a[1], a[2]];
    list.replaceChildren(...[...peers.values()].map(p => {
      let say = 'waiting'; if (p.doneIn === run.n) say = `home in ${clock(p.time)}`;
      else if (p.at) { if (run.pick === 'heli') say = `${Math.round(Math.hypot(p.at[0] - here[0], p.at[2] - here[2]))} m away`; else { const by = Math.round(here[2] - p.at[2]); say = by >= 0 ? `${by} m ahead` : `${-by} m behind`; } }
      const li = el('li'); li.append(el('b', p.name), el('span', say)); return li;
    })); list.hidden = false;
  }

  // ------------------------------------------------------------ the panel
  const button = (text, act, main) => { const b = el('button', text, main ? 'main' : ''); b.type = 'button'; b.disabled = busy; b.addEventListener('click', () => { ears.wake(); ears.play('tick'); act(); }); return b; };
  function field(label, attrs, enter) {
    const l = el('label', '', 'field'), i = el('input'); Object.assign(i, attrs); i.autocomplete = 'off'; i.spellcheck = false; l.append(el('span', label), i);
    i.addEventListener('keydown', e => { e.stopPropagation(); if (e.key === 'Enter') enter?.(i); }); i.addEventListener('keyup', e => e.stopPropagation()); return [l, i];
  }
  async function unlock(word) {
    if (busy || !word.trim()) return; busy = true; err = ''; draw();
    try {
      const { ok, data } = await ask('unlock', { word });
      if (ok) { role = data.role; banned = false; } else if (data?.banned) banned = true; else err = `${data?.error ?? 'That did not work.'}${data?.left ? ` ${data.left} ${data.left === 1 ? 'try' : 'tries'} left.` : ''}`;
    } catch { err = 'Could not reach the server.'; }
    busy = false; draw();
  }
  async function lift(ip) { try { const { data } = await ask(ip === undefined ? 'bans' : 'unban', ip === undefined ? undefined : { ip }); bans = data?.bans ?? []; } catch { err = 'Could not reach the server.'; } draw(); }
  function draw() {
    if (box.hidden) return; const parts = [], say = (t, c = '') => parts.push(el('p', t, c));
    if (banned) say('This connection is blocked after three wrong keys. Ask the owner to lift it.', 'bad');
    else if (!role) {
      say('Riding with friends needs a key. Ask whoever runs this for it.');
      const [l, i] = field('Key', { type: 'password', maxLength: 200 }, i => unlock(i.value)); parts.push(l, button('Unlock', () => unlock(i.value), true));
    } else {
      const [n] = field('Your name', { type: 'text', maxLength: 24, placeholder: 'BOSATEK', value: tidy(store.text('ride-name')) });
      n.lastChild.addEventListener('change', e => { e.target.value = tidy(e.target.value); store.set('ride-name', e.target.value); view.name(e.target.value); hello(); });
      if (!me) {
        parts.push(n); if (role === 'owner') parts.push(button('Start a room', () => join('host', fresh()), true));
        const [l, i] = field('Room code', { type: 'text', maxLength: 4, value: code || invite }, i => go(i.value)), go = v => { if (/^[A-Za-z]{4}$/.test(v)) join('join', v.toUpperCase()); else { err = 'A code is four letters.'; draw(); } };
        parts.push(l, button('Join', () => go(i.value), role !== 'owner'));
        if (role === 'owner') { parts.push(button('Blocked addresses', () => lift())); if (bans) { if (!bans.length) say('Nobody is blocked.'); for (const b of bans) parts.push(button(`Unblock ${b.ip}`, () => lift(b.ip))); } }
        parts.push(talk.panel);
        parts.push(button('Forget my key', async () => { try { await ask('lock', {}); } catch { /* offline */ } role = null; draw(); }));
      } else {
        const h = el('p', '', 'code'); h.append(el('span', 'Room'), el('b', code)); parts.push(h);
        const who = el('ul', '', 'who'); who.append(el('li', `${name()} (you)${hosting() ? ', host' : ''}`), ...[...peers].map(([id, p]) => el('li', `${p.name}${id === 'host' ? ', host' : ''}`))); parts.push(who);
        parts.push(button('Copy invite link', async () => { const link = `${location.origin}${location.pathname}#room=${code}`; try { await navigator.clipboard.writeText(link); good = 'Link copied. Friends still need the key.'; } catch { good = link; } draw(); }));
        if (hosting()) {
          const row = el('div', '', 'picks'); row.setAttribute('role', 'radiogroup'); row.setAttribute('aria-label', 'What to ride');
          for (const m of MEETS) { const b = button(m.name, () => { pick = m.id; draw(); }); b.setAttribute('role', 'radio'); b.setAttribute('aria-checked', m.id === pick); row.append(b); }
          parts.push(row, button(peers.size ? 'Start' : 'Start on your own', () => { const seed = pick === 'run' ? 1 : 1 + Math.random() * 2 ** 30 | 0, sky = mine().sky, n = ++runs + (Date.now() % 100000) * 10; send({ t: 'go', pick, seed, sky, n }); start(pick, seed, sky, n); }, true));
        } else say('Waiting for the host to start.');
        parts.push(button(!talk.on ? 'Turn on voice chat' : talk.muted ? 'Unmute my mic' : 'Mute my mic', () => talk.toggle(), !talk.on));
        if (talk.on) parts.push(button('Leave voice chat', () => talk.off())); else say('Friends who also turn it on can hear you, louder the closer you ride. Calls go straight between computers, so you can see each other’s internet address.');
        parts.push(talk.panel, button('Leave the room', () => { leave(); draw(); onChange(); }));
      }
    }
    if (role && !banned) say(used >= 1 ? `Used up for today. Back at ${back()}.` : `${Math.round(used * 100)}% of today’s online allowance used.`, used >= LOW ? 'bad' : '');
    if (good && me) say(good); if (err) say(err, 'bad');
    box.replaceChildren(...parts);
  }

  return { check, draw, place, tick, board, done, results, leave, invite, sound, talk, get there() { return there; }, get inRoom() { return !!me; }, get hosting() { return hosting(); }, get run() { return run; }, stop() { run = null; } };
}
