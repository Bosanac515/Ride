// Ride online. The game itself is plain static files: anyone can play it alone, and that never runs this code.
// This code only runs for riding with friends. Two words, both set as secrets on the Worker, never written here:
//   HOST_WORD   yours alone: lets you start a room, join one, and lift bans
//   SQUAD_WORD  your friends': lets them join a room you started
// Three different wrong words from one address bans it (typing the same wrong one again costs nothing). Only the owner can lift a ban (or give a new UNBAN secret a value).
// One room = one Durable Object that keeps nothing and passes lines on. One "gate" object remembers sign-ins, bans and
// how much has been used today.
//
// The stop: Ride counts its own use and closes the rooms at a daily cap, set at about half of Cloudflare's free
// allowance (100,000 requests and 13,000 GB-s a day) to leave the rest for other Workers on the account. It warns
// everybody at 80%. It is an estimate, and it cannot see what other Workers use. Set DAY_REQUESTS or DAY_SECONDS to change it.
import { DurableObject } from 'cloudflare:workers';

const enc = new TextEncoder(), RIDERS = 6, MAX_BYTES = 8192, KEEP = 60 * 60 * 24 * 60, STRIKES = 3, LONGEST = 200;
const DAY_REQUESTS = 50000, DAY_SECONDS = 50000, LOW = 0.8;
// Cloudflare's day turns over at midnight UTC, and so does ours
const today = () => new Date().toISOString().slice(0, 10);
const hex = (b) => [...new Uint8Array(b)].map((x) => x.toString(16).padStart(2, '0')).join('');
async function mark(word, salt) { const k = await crypto.subtle.importKey('raw', enc.encode(word), { name: 'HMAC', hash: 'SHA-256' }, false, ['sign']); return hex(await crypto.subtle.sign('HMAC', k, enc.encode(salt))); }
const tidy = (s) => String(s || '').trim().toLowerCase().slice(0, LONGEST);
const cookie = (req) => /(?:^|;\s*)ride=([0-9a-f]{64})/.exec(req.headers.get('Cookie') || '')?.[1] || '';
const json = (body, status = 200, extra = {}) => Response.json(body, { status, headers: { 'Cache-Control': 'no-store', ...extra } });
const setCookie = (url, value, age) => `ride=${value}; Path=/; Max-Age=${age}; HttpOnly; SameSite=Strict${url.protocol === 'https:' ? '; Secure' : ''}`;
// who is asking. An IPv6 caller owns a whole /64 block, so the block is what gets banned
function address(req) {
  const ip = req.headers.get('CF-Connecting-IP') || 'local'; if (!ip.includes(':')) return ip;
  const [head, tail = ''] = ip.split('::'), a = head ? head.split(':') : [], b = tail ? tail.split(':') : [], all = ip.includes('::') ? [...a, ...Array(Math.max(0, 8 - a.length - b.length)).fill('0'), ...b] : a;
  return all.slice(0, 4).map((x) => parseInt(x || '0', 16).toString(16)).join(':') + '::/64';
}
// the fingerprints a sign-in is checked against, so changing a word signs everybody out
async function words(env) {
  const host = tidy(env.HOST_WORD), squad = tidy(env.SQUAD_WORD);
  // a missing HOST_WORD, or one equal to the friends word, means nobody can host: it fails shut, never open
  return { owner: host && host !== squad ? await mark(host, 'ride-owner') : null, friend: squad ? await mark(squad, 'ride-friend') : null, unban: env.UNBAN ? await mark(tidy(env.UNBAN), 'ride-unban') : '' };
}

export default {
  async fetch(req, env) {
    const url = new URL(req.url), path = url.pathname, room = /^\/room\/([A-Z]{4})$/.exec(path);
    if (!room && !['/hello', '/unlock', '/lock', '/bans', '/unban'].includes(path)) return new Response('Not found', { status: 404 });
    // only our own page may send anything, so another site cannot spend someone's tries for them
    const origin = req.headers.get('Origin'); if (origin && origin !== url.origin) return new Response('Wrong place', { status: 403 });
    if (req.method === 'POST' && !origin) return new Response('Wrong place', { status: 403 });
    const gate = env.GATE.getByName('gate'), w = await words(env), ip = address(req);

    if (path === '/unlock' && req.method === 'POST') {
      if (!w.friend) return json({ error: 'Riding with friends is not set up yet.' }, 503);
      if (Number(req.headers.get('Content-Length') || 0) > 2000) return json({ error: 'That is not a key.' }, 400);
      if (env.TRIES && !(await env.TRIES.limit({ key: ip })).success) return json({ error: 'Too fast. Wait a minute.' }, 429);
      let word = ''; try { word = tidy((await req.json()).word); } catch { /* counts as wrong */ }
      if (!word) return json({ error: 'Type the key first.' }, 400);
      const [asOwner, asFriend] = [await mark(word, 'ride-owner'), await mark(word, 'ride-friend')];
      const role = w.owner && asOwner === w.owner ? 'owner' : asFriend === w.friend ? 'friend' : null, token = hex(crypto.getRandomValues(new Uint8Array(32)));
      // the gate decides in one step, so a burst of guesses cannot slip past the count
      const r = await gate.attempt(ip, role, role === 'owner' ? w.owner : w.friend, token, w.unban, asFriend);
      if (r.banned) return json({ banned: true }, 403);
      if (!role) return json({ error: r.same ? 'Same key as before. Try another one.' : 'Wrong key.', left: r.left }, 401);
      return json({ role }, 200, { 'Set-Cookie': setCookie(url, token, KEEP) });
    }

    // no sign-in cookie, nothing to look up
    const who = cookie(req) ? await gate.who(cookie(req), ip, w) : { role: null, banned: false };
    if (path === '/hello') return json({ ride: 1, role: who.role, banned: who.banned, used: who.role ? await gate.used() : 0 });
    if (path === '/lock' && req.method === 'POST') { await gate.forget(cookie(req)); return json({ ok: true }, 200, { 'Set-Cookie': setCookie(url, '', 0) }); }
    if (path === '/bans') return who.role === 'owner' ? json({ bans: await gate.bans() }) : new Response('Owner only', { status: 403 });
    if (path === '/unban' && req.method === 'POST') {
      if (who.role !== 'owner') return new Response('Owner only', { status: 403 });
      let target = ''; try { target = String((await req.json()).ip || '').slice(0, 60); } catch { /* nothing to lift */ }
      await gate.lift(target); return json({ bans: await gate.bans() });
    }
    if (room) {
      if (req.headers.get('Upgrade') !== 'websocket') return new Response('Expected a game', { status: 426 });
      if (who.banned || !who.role) return new Response('Friends only', { status: 401 });
      if (url.searchParams.get('as') === 'host' && who.role !== 'owner') return new Response('Only the owner can start a room', { status: 403 });
      return env.ROOMS.getByName(room[1]).fetch(req);
    }
    return new Response('No', { status: 405 });
  },
};

// Sign-ins and bans. Every method runs start to finish without waiting, so no two requests can interleave
export class Gate extends DurableObject {
  constructor(ctx, env) {
    super(ctx, env); this.sql = ctx.storage.sql;
    this.sql.exec('CREATE TABLE IF NOT EXISTS fails (ip TEXT PRIMARY KEY, n INTEGER, at INTEGER)');
    // fingerprints of the wrong words each address has tried, so a repeat is not counted twice
    this.sql.exec('CREATE TABLE IF NOT EXISTS tried (ip TEXT, mark TEXT, PRIMARY KEY (ip, mark))');
    this.sql.exec('CREATE TABLE IF NOT EXISTS sessions (token TEXT PRIMARY KEY, role TEXT, mark TEXT, at INTEGER)');
    this.sql.exec('CREATE TABLE IF NOT EXISTS notes (k TEXT PRIMARY KEY, v TEXT)');
    this.sql.exec('CREATE TABLE IF NOT EXISTS usage (day TEXT PRIMARY KEY, requests REAL, seconds REAL)');
  }
  // the share of today's cap that is gone: 1 and there is no more until midnight UTC
  used() {
    const u = this.sql.exec('SELECT requests, seconds FROM usage WHERE day = ?', today()).toArray()[0]; if (!u) return 0;
    return Math.max(u.requests / (Number(this.env.DAY_REQUESTS) || DAY_REQUESTS), u.seconds / (Number(this.env.DAY_SECONDS) || DAY_SECONDS));
  }
  spend(requests, seconds) {
    const day = today(); this.sql.exec('DELETE FROM usage WHERE day <> ?', day);
    this.sql.exec('INSERT INTO usage VALUES (?, ?, ?) ON CONFLICT (day) DO UPDATE SET requests = requests + excluded.requests, seconds = seconds + excluded.seconds', day, requests, seconds);
    return this.used();
  }
  count(ip) { return this.sql.exec('SELECT n FROM fails WHERE ip = ?', ip).toArray()[0]?.n || 0; }
  attempt(ip, role, fp, token, unban, guess) {
    // the way back in if you ban yourself: give the UNBAN secret a new value and every ban is lifted once
    if (unban && this.sql.exec("SELECT v FROM notes WHERE k = 'unban'").toArray()[0]?.v !== unban) { this.sql.exec('DELETE FROM fails'); this.sql.exec('DELETE FROM tried'); this.sql.exec("INSERT OR REPLACE INTO notes VALUES ('unban', ?)", unban); }
    const n = this.count(ip); if (n >= STRIKES) return { banned: true };
    if (!role) {
      if (this.sql.exec('SELECT 1 FROM tried WHERE ip = ? AND mark = ?', ip, guess).toArray().length) return { same: true, left: STRIKES - n };
      this.sql.exec('INSERT INTO tried VALUES (?, ?)', ip, guess); this.sql.exec('INSERT OR REPLACE INTO fails VALUES (?, ?, ?)', ip, n + 1, Date.now());
      return n + 1 >= STRIKES ? { banned: true } : { left: STRIKES - n - 1 };
    }
    this.lift(ip); this.sql.exec('DELETE FROM sessions WHERE at < ?', Date.now() - KEEP * 1000);
    this.sql.exec('INSERT INTO sessions VALUES (?, ?, ?, ?)', token, role, fp, Date.now()); return {};
  }
  who(token, ip, w) {
    const banned = this.count(ip) >= STRIKES, s = token ? this.sql.exec('SELECT role, mark, at FROM sessions WHERE token = ?', token).toArray()[0] : null;
    const good = s && s.at > Date.now() - KEEP * 1000 && s.mark === (s.role === 'owner' ? w.owner : w.friend);
    // the owner stays the owner even from a banned address: the sign-in cannot be guessed, and it is how bans get lifted
    return { role: good && (!banned || s.role === 'owner') ? s.role : null, banned: banned && !(good && s.role === 'owner') };
  }
  forget(token) { this.sql.exec('DELETE FROM sessions WHERE token = ?', token); }
  bans() { return this.sql.exec('SELECT ip, at FROM fails WHERE n >= ? ORDER BY at DESC LIMIT 100', STRIKES).toArray(); }
  lift(ip) { this.sql.exec('DELETE FROM fails WHERE ip = ?', ip); this.sql.exec('DELETE FROM tried WHERE ip = ?', ip); }
}

// A room passes each line on to everybody else, with who it came from in front: "who<TAB>json"
export class Room extends DurableObject {
  // `lines` and `seconds`: use not yet reported to the gate
  constructor(ctx, env) { super(ctx, env); this.lines = 0; this.seconds = 0; this.last = 0; ctx.setWebSocketAutoResponse(new WebSocketRequestResponsePair('ping', 'pong')); }
  // Cloudflare counts twenty lines coming in as one request. The one extra is this report
  async report(extra = 0) {
    const requests = this.lines / 20 + 1 + extra, seconds = this.seconds; this.lines = 0; this.seconds = 0;
    const used = await this.env.GATE.getByName('gate').spend(requests, seconds);
    if (used >= 1) for (const w of this.live()) { w.send(`*\t${JSON.stringify({ out: 1 })}`); w.close(4008, 'used up'); } else if (used >= LOW) for (const w of this.live()) w.send(`*\t${JSON.stringify({ low: used })}`);
    return used;
  }
  live(tag) { return this.ctx.getWebSockets(tag).filter((w) => w.readyState === 1); }
  async fetch(req) {
    const host = new URL(req.url).searchParams.get('as') === 'host', [client, server] = Object.values(new WebSocketPair());
    const shut = (code, why) => { server.accept(); server.close(code, why); return new Response(null, { status: 101, webSocket: client }); };
    const used = await this.report(1); if (used >= 1) return shut(4008, 'used up');
    if (host && this.live('host').length) return shut(4009, 'taken'); if (!host && !this.live('host').length) return shut(4004, 'no room'); if (this.live().length >= RIDERS) return shut(4029, 'full');
    const id = host ? 'host' : 'c' + crypto.randomUUID().slice(0, 8); this.ctx.acceptWebSocket(server, [id]); server.serializeAttachment({ id }); server.send(`!\t${JSON.stringify({ you: id })}`);
    for (const w of this.live()) if (w !== server) w.send(`+\t${JSON.stringify(id)}`);
    if (used >= LOW) server.send(`*\t${JSON.stringify({ low: used })}`);
    return new Response(null, { status: 101, webSocket: client });
  }
  webSocketMessage(ws, data) {
    if (typeof data !== 'string' || data.length > MAX_BYTES) return; const me = ws.deserializeAttachment()?.id; if (!me) return;
    for (const w of this.live()) if (w !== ws) try { w.send(`${me}\t${data}`); } catch { /* it is closing */ }
    const now = Date.now(); if (now - this.last < 10000) this.seconds += (now - this.last) / 1000; this.last = now;
    if (++this.lines >= 600 || this.seconds >= 30) this.ctx.waitUntil(this.report());
  }
  webSocketClose(ws) { this.gone(ws); } webSocketError(ws) { this.gone(ws); }
  gone(ws) {
    const id = ws.deserializeAttachment()?.id; if (!id) return; const rest = this.live().filter((w) => w !== ws);
    if (id === 'host') { if (!this.live('host').some((w) => w !== ws)) for (const w of rest) { w.send(`-\t"host"`); w.close(4000, 'host left'); } } else for (const w of rest) w.send(`-\t${JSON.stringify(id)}`);
  }
}
