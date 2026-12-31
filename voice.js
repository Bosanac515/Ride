// Proximity voice: friends are heard from where they are on the hill. The sound goes straight from one computer to
// the other (WebRTC); the room only passes the introductions. Nothing is set up between two riders until both have
// turned voice on. There is no relay server, so a few strict networks will not connect.
const ICE = { iceServers: [{ urls: 'stun:stun.cloudflare.com:3478' }] };
const NEAR = 6, FAR = 70;                                                         // metres: full voice, and out of earshot

export function voice({ ears, send, me, changed, failed }) {
  const calls = new Map(), willing = new Set();
  let mic = null, muted = false, asking = false;

  function drop(id) { const c = calls.get(id); if (!c) return; calls.delete(id); c.pc.close(); c.src?.disconnect(); c.gain?.disconnect(); c.pan?.disconnect(); if (c.el) c.el.srcObject = null; }
  function call(id) {
    drop(id); const pc = new RTCPeerConnection(ICE), c = { pc, ice: [], level: -1, side: 0 }; calls.set(id, c);
    for (const t of mic.getTracks()) pc.addTrack(t, mic);
    pc.onicecandidate = e => { if (e.candidate) send({ t: 'rtc', to: id, ice: e.candidate.toJSON() }); };
    pc.onconnectionstatechange = () => { if (pc.connectionState === 'failed') { drop(id); failed(id); } };
    pc.ontrack = e => {
      const a = ears.audio(); if (!a || calls.get(id) !== c) return; const stream = e.streams[0] ?? new MediaStream([e.track]);
      c.el = new Audio(); c.el.muted = true; c.el.srcObject = stream; c.el.play().catch(() => { });      // Chrome only feeds a call into the mixer once an element holds it
      c.src = a.ac.createMediaStreamSource(stream); c.gain = a.ac.createGain(); c.pan = a.ac.createStereoPanner(); c.src.connect(c.gain).connect(c.pan).connect(a.ac.destination);      // past the game's own volume: muting the game keeps your friends
    };
    return c;
  }
  const flush = c => { for (const i of c.ice.splice(0)) c.pc.addIceCandidate(i).catch(() => { }); };
  // of any two, the one whose name sorts later rings, so they never both ring at once
  async function ring(id) { if (!(me() > id) || calls.has(id)) return; const c = call(id); await c.pc.setLocalDescription(await c.pc.createOffer()); send({ t: 'rtc', to: id, offer: c.pc.localDescription.sdp }); }

  async function hear(who, m) {
    try {
      if (m.t === 'v') {
        if (!m.on) { willing.delete(who); drop(who); return changed(); }
        willing.add(who); if (mic) { if (!m.re) send({ t: 'v', on: 1, re: 1 }); await ring(who); } return changed();
      }
      if (m.t !== 'rtc' || m.to !== me() || !mic || !willing.has(who)) return;
      if (typeof m.offer === 'string') { const c = call(who); await c.pc.setRemoteDescription({ type: 'offer', sdp: m.offer }); await c.pc.setLocalDescription(await c.pc.createAnswer()); send({ t: 'rtc', to: who, answer: c.pc.localDescription.sdp }); flush(c); return; }
      const c = calls.get(who); if (!c) return;
      if (typeof m.answer === 'string') { await c.pc.setRemoteDescription({ type: 'answer', sdp: m.answer }); flush(c); }
      if (m.ice) { c.ice.push(m.ice); if (c.pc.remoteDescription) flush(c); }
    } catch { /* voice is a bonus: the ride carries on without it */ }
  }
  /// Off, then on, then muted and back
  async function toggle() {
    if (mic) { muted = !muted; for (const t of mic.getAudioTracks()) t.enabled = !muted; return changed(); }
    if (asking || !me()) return; asking = true; ears.wake();
    try { const got = await navigator.mediaDevices.getUserMedia({ audio: { echoCancellation: true, noiseSuppression: true, autoGainControl: true } }); if (me()) { mic = got; muted = false; send({ t: 'v', on: 1 }); } else for (const t of got.getTracks()) t.stop(); }
    catch { failed(null); }
    asking = false; changed();
  }
  function off() { if (mic) { send({ t: 'v', on: 0 }); for (const t of mic.getTracks()) t.stop(); mic = null; } for (const id of [...calls.keys()]) drop(id); changed(); }
  function gone(id) { willing.delete(id); drop(id); }
  /// Where everyone is. `right`: which way is right for the camera. `at(id)`: where that rider is, or nothing if they are not on the hill
  function place(here, right, at) {
    for (const [id, c] of calls) {
      if (!c.gain) continue; let level = 1, side = 0; const p = here && at(id);
      if (p) { const x = p[0] - here[0], y = p[1] - here[1], z = p[2] - here[2], d = Math.hypot(x, y, z); level = d < NEAR ? 1 : Math.max(0, (FAR - d) / (FAR - NEAR)) ** 1.6; side = d > .5 ? Math.max(-1, Math.min(1, (x * right[0] + y * right[1] + z * right[2]) / d)) * Math.min(1, d / 8) * .8 : 0; }
      if (Math.abs(level - c.level) < .02 && Math.abs(side - c.side) < .03) continue; c.level = level; c.side = side;
      const now = c.gain.context.currentTime; c.gain.gain.setTargetAtTime(level * 1.4, now, .08); c.pan.pan.setTargetAtTime(side, now, .08);
    }
  }
  return { toggle, off, hear, gone, place, announce: () => { if (mic) send({ t: 'v', on: 1 }); }, forget: () => { off(); willing.clear(); }, get on() { return !!mic; }, get muted() { return muted; },
    /// for tests: how loud each call is being played, and whether it is through
    get calls() { return [...calls].map(([id, c]) => ({ id, state: c.pc.connectionState, level: c.level, side: c.side })); } };
}
