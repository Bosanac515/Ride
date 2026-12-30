// House music made on the spot, like every other sound here: no files to download. Four songs, each a few patterns that come and go
// over 48 bars (build, drop, breakdown, drop). You can also play your own audio files; they never leave your device.
// Notes are semitones from A. A step is a sixteenth: 16 to the bar.
export const SONGS = [
  { name: 'First Chair', mood: 'warm deep house', bpm: 120, key: -12, chords: [[0, 3, 7, 10, 14], [-4, 0, 3, 7, 14], [3, 7, 10, 14], [-2, 2, 5, 9]], bass: [[2, 0], [3, 0], [7, 0], [10, 0], [11, 12], [14, 7]], stab: [0, 3, 10], hold: .34, lead: [[0, 2], [6, 3], [8, 4], [14, 2]], wave: 'triangle', bright: 1500, swing: .14 },
  { name: 'Powder Day', mood: 'bright melodic house', bpm: 123, key: -9, chords: [[0, 4, 7, 11], [-3, 0, 4, 7], [-7, -3, 0, 4], [-5, -1, 2, 7]], bass: [[2, 0], [6, 0], [10, 0], [14, 0], [15, 12]], stab: [2, 5, 8, 11, 14], hold: .16, lead: [[0, 0], [3, 1], [6, 2], [8, 3], [11, 2], [14, 1]], wave: 'square', bright: 2600, swing: .06 },
  { name: 'Night Laps', mood: 'driving late-night house', bpm: 126, key: -14, chords: [[0, 3, 7, 10], [0, 3, 7, 10], [-4, 0, 3, 7], [-2, 2, 5, 8]], bass: [[2, 0], [4, 12], [6, 0], [7, 0], [10, 0], [12, 12], [14, -2], [15, 0]], stab: [6, 14], hold: .12, lead: [[3, 3], [4, 3], [11, 1], [13, 2]], wave: 'sawtooth', bright: 1100, swing: .0 },
  { name: 'Alpenglow', mood: 'slow sunset house', bpm: 116, key: -11, chords: [[-4, 0, 3, 7, 10], [-2, 2, 5, 9], [0, 3, 7, 10, 14], [-5, -2, 2, 5]], bass: [[0, 0], [3, 0], [6, 7], [10, 0], [13, 12]], stab: [0], hold: 1.7, lead: [[2, 4], [5, 2], [8, 3], [12, 1]], wave: 'sine', bright: 1800, swing: .1 },
];
const hz = n => 220 * 2 ** (n / 12);

/** The band: plays SONGS[i] into `to`. `run(until)` writes every note that starts before `until` */
export function band(ac, to) {
  const bus = ac.createGain(), duck = ac.createGain(), tone = ac.createBiquadFilter(), echo = ac.createDelay(1), back = ac.createGain(), dull = ac.createBiquadFilter(), hall = ac.createConvolver(), wet = ac.createGain(), drums = ac.createGain();
  tone.type = 'lowpass'; tone.Q.value = .8; dull.type = 'lowpass'; dull.frequency.value = 2200; back.gain.value = .34; wet.gain.value = .5; drums.gain.value = .9; bus.connect(to); drums.connect(bus); duck.connect(bus); tone.connect(duck); echo.connect(dull).connect(back).connect(echo); back.connect(duck); hall.connect(wet).connect(duck);
  const room = ac.createBuffer(2, ac.sampleRate * 1.4 | 0, ac.sampleRate); for (let c = 0; c < 2; c++) { const d = room.getChannelData(c); for (let i = 0; i < d.length; i++) d[i] = (Math.random() * 2 - 1) * (1 - i / d.length) ** 3.2 * .5; } hall.buffer = room;
  const hiss = ac.createBuffer(1, ac.sampleRate, ac.sampleRate); { const d = hiss.getChannelData(0); for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1; }
  const gain = (t, peak, a, len, into) => { const g = ac.createGain(); g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(peak, t + a); g.gain.setTargetAtTime(0, t + a, len / 3.5); g.connect(into); return g; };
  const osc = (type, f, t, len, into, detune = 0) => { const o = ac.createOscillator(); o.type = type; o.frequency.value = f; o.detune.value = detune; o.connect(into); o.start(t); o.stop(t + len); return o; };
  const noise = (t, len, peak, type, f, q, into = drums) => { const s = ac.createBufferSource(), k = ac.createBiquadFilter(); s.buffer = hiss; k.type = type; k.frequency.value = f; k.Q.value = q; s.connect(k).connect(gain(t, peak, .002, len, into)); s.start(t, Math.random() * .5); s.stop(t + len * 1.6 + .02); return k; };
  const kick = t => { const o = osc('sine', 150, t, .45, gain(t, .85, .003, .30, drums)); o.frequency.setValueAtTime(155, t); o.frequency.exponentialRampToValueAtTime(46, t + .11); noise(t, .012, .16, 'lowpass', 3000, .5); duck.gain.setValueAtTime(.38, t); duck.gain.linearRampToValueAtTime(1, t + .27); };
  const clap = t => { for (const d of [0, .011, .023]) noise(t + d, .02, .22, 'bandpass', 1500, 1.1); noise(t + .03, .16, .2, 'bandpass', 1700, .8); noise(t + .03, .3, .09, 'bandpass', 1500, .7, hall); };
  const hat = (t, open, v) => noise(t, open ? .18 : .035, v, 'highpass', open ? 7200 : 8800, .7);
  function bass(t, n, len) { const k = ac.createBiquadFilter(); k.type = 'lowpass'; k.Q.value = 5; k.frequency.setValueAtTime(900, t); k.frequency.setTargetAtTime(160, t, .07); k.connect(gain(t, .30, .006, len * 1.6, duck)); osc('sawtooth', hz(n), t, len * 2.2, k); osc('sine', hz(n), t, len * 2.2, k); }
  function chord(t, notes, key, len, wave, v) { const g = gain(t, v, len > 1 ? .25 : .008, len * 1.5, tone), send = ac.createGain(); send.gain.value = .5; g.connect(send).connect(hall); for (const n of notes) for (const d of [-9, 8]) osc('sawtooth', hz(n + key + 12), t, len * 2.4 + .1, g, d); }
  function pluck(t, n, wave, v, len) { const g = gain(t, v, .006, len, tone), send = ac.createGain(); send.gain.value = .55; g.connect(send).connect(echo); osc(wave, hz(n), t, len * 2 + .05, g); }
  let song = SONGS[0], step = 0, at = 0;
  function play(s, t) {
    const beat = 60 / song.bpm, six = beat / 4, bar = s / 16 | 0, i = s % 16, part = bar < 48 ? bar : 8 + (bar - 8) % 40; const chordNow = song.chords[(bar >> 1) % song.chords.length]; const intro = part < 8, lift = part >= 8 && part < 16, gap = part >= 32 && part < 40, full = !intro && !lift && !gap;
    if (i === 0) { const f = song.bright * (intro ? .35 + .5 * (part / 8) : gap ? .4 + .9 * ((part - 32) / 8) ** 2 : lift ? .75 + .04 * (part - 8) : 1.25); tone.frequency.setTargetAtTime(Math.min(9000, f), t, .5); echo.delayTime.setValueAtTime(six * 3, t); }
    const late = t + (i % 2 ? six * song.swing : 0);
    if (i % 4 === 0 && !gap) kick(t);
    if ((i === 4 || i === 12) && (full || lift)) clap(t);
    if (i % 4 === 2) hat(late, true, intro ? .07 : .12); else if (i % 4 && !intro) hat(late, false, i % 2 ? .05 : .085); else if (gap && i % 8 === 0) hat(t, false, .05);
    if (!intro && !gap) for (const [p, n] of song.bass) if (p === i) bass(late, chordNow[0] + song.key + n - 12, six * 1.3);
    if (song.stab.includes(i) && (i === 0 || song.hold < 1)) { if (song.hold > 1 ? bar % 2 === 0 : true) chord(late, chordNow, song.key, song.hold > 1 ? beat * 7 : song.hold, song.wave, gap ? .085 : intro ? .040 : .032); }
    if (gap && i === 0 && bar % 2 === 0 && song.hold < 1) chord(t, chordNow, song.key, beat * 7, 'sawtooth', .06);
    if (full || gap) for (const [p, k] of song.lead) if (p === i && (part % 8 < 6 || k % 2 === 0)) pluck(late, chordNow[k % chordNow.length] + song.key + 24 + (part % 16 >= 12 && p > 8 ? 12 : 0), song.wave, (song.wave === 'square' || song.wave === 'sawtooth' ? .045 : .11) * (gap ? 1.8 : 1), six * 2.2);
    if (part === 39 && i === 0) { const k = noise(t, beat * 4, .001, 'bandpass', 500, 1.4, bus); k.frequency.exponentialRampToValueAtTime(7000, t + beat * 4); const s2 = ac.createBufferSource(), g = ac.createGain(), f = ac.createBiquadFilter(); s2.buffer = hiss; s2.loop = true; f.type = 'bandpass'; f.Q.value = 1.2; f.frequency.setValueAtTime(400, t); f.frequency.exponentialRampToValueAtTime(8000, t + beat * 4); g.gain.setValueAtTime(.001, t); g.gain.exponentialRampToValueAtTime(.16, t + beat * 3.9); g.gain.linearRampToValueAtTime(0, t + beat * 4); s2.connect(f).connect(g).connect(bus); s2.start(t); s2.stop(t + beat * 4); }
  }
  return {
    bus,
    start(i, t) { song = SONGS[i]; step = 0; at = t; },
    run(until) { const six = 15 / song.bpm; if (at < ac.currentTime - .1) at = ac.currentTime + .05; while (at < until) { play(step++, at); at += six; } return step / 16; },        // returns how many bars have gone by
  };
}

/** The player: which song, on or off, how loud, and your own files */
export function music(ears) {
  let ac = null, group = null, clock = 0, own = [], tag = null, held = false, was = false, changed = () => { };
  const read = (k, or) => { try { return localStorage.getItem(k) ?? or; } catch { return or; } }, keep = (k, v) => { try { localStorage.setItem(k, v); } catch { } };
  let on = read('ride-music', '1') === '1', level = +read('ride-loud', '.6'), at = Math.min(SONGS.length - 1, +read('ride-song', '0') || 0);
  const names = () => [...SONGS.map(s => s.name), ...own.map(f => f.name.replace(/\.[^.]+$/, ''))];
  function stop() { clearInterval(clock); clock = 0; if (group) { const g = group; group = null; g.out.gain.setTargetAtTime(0, ac.currentTime, .08); setTimeout(() => g.out.disconnect(), 700); } if (tag) { tag.pause(); URL.revokeObjectURL(tag.src); tag.node.disconnect(); tag = null; } }
  function start() {
    stop(); if (!on || held) return; const a = ears.audio(); if (!a) return; ac = a.ac;
    if (at >= SONGS.length) { const f = own[at - SONGS.length]; tag = new Audio(); tag.src = URL.createObjectURL(f); tag.node = ac.createGain(); tag.node.gain.value = level * 1.2; ac.createMediaElementSource(tag).connect(tag.node).connect(a.out); tag.onended = () => next(); tag.play().catch(() => { }); return; }
    const out = ac.createGain(); out.gain.value = 0; out.gain.setTargetAtTime(level, ac.currentTime, .15); out.connect(a.out); const b = band(ac, out); b.start(at, ac.currentTime + .08); group = { out, b };
    const tick = () => { if (ac.state !== 'running') return; if (b.run(ac.currentTime + .3) > 112) next(); }; tick(); clock = setInterval(tick, 90);                     // after a couple of times round, on to the next
  }
  function next(by = 1) { const n = names().length; at = (at + by + n) % n; if (at < SONGS.length) keep('ride-song', at); start(); changed(); }
  return {
    get on() { return on; }, get level() { return level; }, get at() { return at; }, get names() { return names(); }, set changed(f) { changed = f; },
    wake() { if (on && !group && !tag && !held) start(); },                                     // browsers only allow sound after a tap or a key
    next, pick(i) { at = i; on = true; keep('ride-music', 1); if (at < SONGS.length) keep('ride-song', at); start(); changed(); },
    set(v) { on = v; keep('ride-music', v ? 1 : 0); if (v) start(); else stop(); changed(); },
    loud(v) { level = Math.max(0, Math.min(1, v)); keep('ride-loud', level); if (group) group.out.gain.setTargetAtTime(level, ac.currentTime, .05); if (tag) tag.node.gain.value = level * 1.2; },
    add(files) { const first = names().length; own.push(...[...files].filter(f => f.type.startsWith('audio/') || /\.(mp3|m4a|aac|ogg|opus|wav|flac)$/i.test(f.name))); if (names().length > first) this.pick(first); },
    hold(h) { if (h === held) return; if (h) { was = !!(group || tag); held = true; stop(); } else { held = false; if (was) start(); } },                                  // the tab is out of sight
  };
}
