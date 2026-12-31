// Proximity voice: friends are heard from where they are on the hill. The sound goes straight from one computer to
// the other (WebRTC); the room only passes the introductions. Nothing is set up between two riders until both have
// turned voice on. There is no relay server, so a few strict networks will not connect.
const ICE = { iceServers: [{ urls: 'stun:stun.cloudflare.com:3478' }] };
const NEAR = 6, FAR = 70;                                                         // metres: full voice, and out of earshot

export function voice({ ears, send, me, changed, failed }) {
  const calls = new Map(), willing = new Set();
  let mic = null, muted = false, asking = false, testing = false, pick = '';
  try { pick = localStorage.getItem('ride-mic') ?? ''; } catch { /* no storage: the default mic */ }

  // the microphone you chose, or the browser's own choice if that one has been unplugged
  async function open() {
    const clean = { echoCancellation: true, noiseSuppression: true, autoGainControl: true };
    if (pick) try { return await navigator.mediaDevices.getUserMedia({ audio: { ...clean, deviceId: { exact: pick } } }); } catch (e) { if (!['OverconstrainedError', 'NotFoundError'].includes(e.name)) throw e; }
    return navigator.mediaDevices.getUserMedia({ audio: clean });
  }
  // a mic pulled out in the middle of a call: carry on with whatever is left
  function keep(stream) { mic = stream; for (const t of mic.getAudioTracks()) { t.enabled = !muted; t.onended = () => swap(); } }
  /// Another mic while calls are up: put the new one in every call without hanging up
  async function swap() {
    if (!mic) return; const old = mic;
    try { const got = await open(); if (mic !== old) { for (const t of got.getTracks()) t.stop(); return; } keep(got); } catch { failed(null); return; }
    const track = mic.getAudioTracks()[0]; for (const { pc } of calls.values()) for (const s of pc.getSenders()) if (s.track?.kind === 'audio') await s.replaceTrack(track).catch(() => { });
    for (const t of old.getTracks()) t.stop();
  }

  // ------------------------------------------------------------ which mic, and a way to hear yourself
  const make = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text) e.textContent = text; return e; };
  const panel = make('div', 'mics'), label = make('label', 'field'), list = make('select'), tryIt = make('button', '', 'Test mic'), meter = make('i', 'meter'), bar = make('u'), note = make('p');
  label.append(make('span', '', 'Microphone'), list); meter.append(bar); meter.hidden = true; tryIt.type = 'button'; panel.append(label, tryIt, meter, note);
  // the names of mics are only given out once you have allowed one
  async function refresh() {
    let found = []; try { found = (await navigator.mediaDevices.enumerateDevices()).filter(d => d.kind === 'audioinput' && d.deviceId && d.label && !['default', 'communications'].includes(d.deviceId)); } catch { /* none to list */ }
    list.replaceChildren(new Option('Computer’s default', ''), ...found.map(d => new Option(d.label, d.deviceId))); list.value = found.some(d => d.deviceId === pick) ? pick : '';
  }
  list.addEventListener('keydown', e => e.stopPropagation());
  list.addEventListener('change', () => { pick = list.value; try { localStorage.setItem('ride-mic', pick); } catch { } note.textContent = ''; swap(); });
  navigator.mediaDevices?.addEventListener('devicechange', refresh); refresh();
  /// Four seconds of you, with a level bar, then played back. Nothing leaves this computer
  async function test() {
    if (testing) return; testing = true; tryIt.disabled = true; note.textContent = ''; ears.wake();
    const over = say => { testing = false; tryIt.disabled = false; tryIt.textContent = 'Test mic'; meter.hidden = true; note.textContent = say; };
    let stream;
    try { if (mic) { const t = mic.getAudioTracks()[0].clone(); t.enabled = true; stream = new MediaStream([t]); } else stream = await open(); } catch { return over('No microphone, or it was not allowed.'); }
    refresh();
    try {
      const { ac } = ears.audio(), src = ac.createMediaStreamSource(stream), an = ac.createAnalyser(), wave = new Float32Array(an.fftSize = 8192), rec = new MediaRecorder(stream), parts = []; src.connect(an);
      let peak = 0; const watch = setInterval(() => { an.getFloatTimeDomainData(wave); let sum = 0; for (const v of wave) sum += v * v; const loud = Math.sqrt(sum / wave.length); peak = Math.max(peak, loud); bar.style.transform = `scaleX(${Math.min(1, loud * 6).toFixed(3)})`; }, 50);
      rec.ondataavailable = e => parts.push(e.data);
      rec.onstop = () => {
        clearInterval(watch); src.disconnect(); for (const t of stream.getTracks()) t.stop();
        // a slow computer may miss a short sound on the bar, so it is always played back: your ears decide
        const quiet = peak < .005 ? 'Very quiet. If you heard nothing, try another mic or check it is not muted.' : 'That is how friends hear you.';
        const url = URL.createObjectURL(new Blob(parts, { type: rec.mimeType })), back = new Audio(url), end = say => { URL.revokeObjectURL(url); over(say); };
        tryIt.textContent = 'Playing it back…'; meter.hidden = true; back.onended = () => end(quiet); back.onerror = () => end('Your mic works, but this browser could not play it back.'); back.play().catch(back.onerror);
      };
      tryIt.textContent = 'Speak now…'; meter.hidden = false; rec.start(); setTimeout(() => rec.stop(), 4000);
    } catch { for (const t of stream.getTracks()) t.stop(); over('This browser cannot test the mic.'); }
  }
  tryIt.addEventListener('click', test);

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
    try { const got = await open(); if (me()) { muted = false; keep(got); send({ t: 'v', on: 1 }); refresh(); } else for (const t of got.getTracks()) t.stop(); }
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
  return { toggle, off, hear, gone, place, panel, announce: () => { if (mic) send({ t: 'v', on: 1 }); }, forget: () => { off(); willing.clear(); }, get on() { return !!mic; }, get muted() { return muted; },
    /// for tests: how loud each call is being played, and whether it is through
    get calls() { return [...calls].map(([id, c]) => ({ id, state: c.pc.connectionState, level: c.level, side: c.side, sending: c.pc.getSenders()[0]?.track?.label, live: c.pc.getSenders()[0]?.track?.readyState })); } };
}
