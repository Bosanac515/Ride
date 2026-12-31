//! What the player sees: the rider between two physics steps, how the body bends, and a camera on springs.
use crate::math::*;
use crate::rider::*;
use crate::world::*;

/// A critically damped spring: glides to the target, never jumps, never overshoots
#[derive(Clone, Copy, Default)]
pub struct Glide { pub at: f64, pub v: f64 }
impl Glide {
    pub fn new(at: f64) -> Glide { Glide { at, v: 0.0 } }
    pub fn to(&mut self, to: f64, time: f64, dt: f64) -> f64 { let w = 2.0 / time; let x = w * dt; let e = 1.0 / (1.0 + x + 0.48 * x * x + 0.235 * x * x * x); let d = self.at - to; let t = (self.v + w * d) * dt; self.v = (self.v - w * t) * e; self.at = to + (d + t) * e; self.at }
}

#[derive(Clone, Copy, Default)]
pub struct Snap { pub p: V3, pub q: Q, pub n: V3, pub v: V3, pub edge: f64, pub crouch: f64, pub grab: f64 }
pub fn snap(r: &Rider) -> Snap { Snap { p: r.p, q: r.q, n: r.n, v: r.v, edge: r.edge, crouch: r.crouch, grab: r.grab } }
#[derive(Clone, Copy, Default)]
pub struct Seen { pub s: Snap, pub air: f64, pub rail: f64, pub down: f64, pub look: f64, pub twist: f64, pub legs: f64, pub gap: f64, pub sink: f64, pub reach: u8 }
impl Seen {
    pub fn new(r: &Rider) -> Seen { Seen { s: snap(r), look: 1.0, sink: r.v.y, ..Default::default() } }
    /// `a`: how far we are between the step before (`old`) and the newest one (`r`)
    pub fn see(&mut self, w: &World, old: &Snap, r: &Rider, a: f64, dt: f64) {
        self.s = Snap { p: old.p.lerp(r.p, a), q: old.q.toward(r.q, a), n: old.n.lerp(r.n, a).unit(), v: old.v.lerp(r.v, a), edge: mix(old.edge, r.edge, a), crouch: mix(old.crouch, r.crouch, a), grab: mix(old.grab, r.grab, a) };
        self.gap = self.s.p.y - w.height(self.s.p.x, self.s.p.z); let flying = r.state == State::Air && (self.gap > 0.4 || r.air > 0.25); if r.grab_name > 0 { self.reach = r.grab_name; } let on = |b: bool| if b { 1.0 } else { 0.0 };
        self.air = toward(self.air, on(flying), 8.0, dt); self.rail = toward(self.rail, on(r.state == State::Grind), 9.0, dt); self.down = toward(self.down, on(r.state == State::Down), 9.0, dt); self.look = toward(self.look, r.sw, 6.0, dt); self.twist = toward(self.twist, match r.state { State::Air => (r.w[0] / 7.0).clamp(-1.0, 1.0), State::Grind => r.turn * 0.5, _ => r.edge * 0.5 }, 7.0, dt);
        let jolt = self.s.v.y - self.sink; self.sink = toward(self.sink, self.s.v.y, 5.0, dt); self.legs = ((self.legs - jolt * dt * 1.3) * (-dt * 6.0).exp()).clamp(-0.30, 0.16);               // knees soak up bumps and landings
    }
}

pub struct Cam { pub eye: V3, pub f: V3, pub r: V3, pub u: V3, pub t: f64, pub aspect: f64, pub sx: f64, pub sy: f64, pub vp: [f64; 16] }
/// Everything is drawn relative to the eye, so far-away places never lose precision
pub fn camera(eye: V3, target: V3, fov: f64, aspect: f64, near: f64, far: f64, sx: f64, sy: f64, roll: f64) -> Cam {
    let f = (target - eye).unit(); let mut r = f.cross(UP).unit(); let mut u = r.cross(f); if roll != 0.0 { let (s, c) = roll.sin_cos(); let (a, b) = (r * c + u * s, u * c - r * s); r = a; u = b; }
    let t = (fov * RAD / 2.0).tan(); let (a, b) = (1.0 / (t * aspect), 1.0 / t); let (za, zb) = ((far + near) / (near - far), 2.0 * far * near / (near - far)); let (rr, uu, bb) = ([r.x, r.y, r.z, 0.0], [u.x, u.y, u.z, 0.0], [-f.x, -f.y, -f.z, 0.0]); let mut vp = [0.0; 16];
    for c in 0..4 { vp[c * 4] = rr[c] * a - sx * bb[c]; vp[c * 4 + 1] = uu[c] * b - sy * bb[c]; vp[c * 4 + 2] = bb[c] * za + if c == 3 { zb } else { 0.0 }; vp[c * 4 + 3] = -bb[c]; } Cam { eye, f, r, u, t, aspect, sx, sy, vp }
}

pub struct Rig { yaw: Glide, tilt: Glide, y: Option<Glide>, back: Glide, up: Glide, fov: Glide, roll: Glide, lift: Glide, side: Glide, peek: Glide, pub shake: f64, swoop: f64, pub rear: f64, pub look_back: bool, pub pov: f64, pub head: V3 }
/// What the camera is doing: showing the rider off, chasing, waiting at the helicopter's door, looking around for a photo, or looking back up at the line you rode
#[derive(Clone, Copy)]
pub enum Shot { Menu, Chair, Play, Over, Door(V3, f64), Photo(f64, f64, f64, f64), Back(V3, V3, f64), Fixed(V3, V3, f64, f64) }
#[derive(Clone, Copy)]
pub struct Look { pub dt: f64, pub clock: f64, pub aspect: f64, pub shot: Shot, pub calm: bool, pub near: f64, pub first: bool }
impl Rig {
    pub fn new(r: &Rider) -> Rig { let g = Glide::new; Rig { yaw: g(0.0), tilt: g(-0.28), y: Some(g(r.p.y)), back: g(5.4), up: g(1.9), fov: g(58.0), roll: g(0.0), lift: g(0.0), side: g(0.0), peek: g(0.0), shake: 0.0, swoop: 0.0, rear: 0.0, look_back: false, pov: 0.0, head: v(0.0, 1.6, 0.0) } }
    pub fn jump_in(&mut self) { self.swoop = 1.0; }
    fn chase(&mut self, w: &World, s: &Seen, r: &Rider, l: Look, tall: bool) -> (V3, V3) {
        let dt = l.dt; let sp = s.s.v.len(); let flat = s.s.v.flat(); let side = flat.len(); let air = s.air; let h = flat * (1.0 / side.max(1e-6)); let p = s.s.p;
        if side > 2.0 { let to = s.s.v.x.atan2(-s.s.v.z); let at = self.yaw.at; self.yaw.to(at + wrap(to - at), mix(0.34, 0.6, air), dt); }
        let (a, b) = (p + h * 16.0, p - h * 7.0); let slope = (w.height(a.x, a.z) - w.height(b.x, b.z)).atan2(23.0);                                              // the lie of the land, not every bump
        let open = w.mode == Mode::Peak; let slope = if r.wing { (s.s.v.y.atan2(side.max(1.0)) * 0.85).clamp(-0.8, 0.1) } else { slope }; self.tilt.to(slope.clamp(if open || r.wing { -0.80 } else { -0.62 }, 0.1), if open || r.wing { 0.5 } else { 0.7 }, dt); let y = self.y.get_or_insert(Glide::new(p.y)); y.to(p.y, mix(0.10, 0.16, air), dt); if (y.at - p.y).abs() > 4.0 { y.at = p.y + sign(y.at - p.y) * 4.0; } let y = y.at;
        self.back.to(if open { 0.9 } else { 0.0 } + if tall { 6.4 } else { 4.6 } + air * 1.0 + sp * 0.016 + if r.boost > 0.0 { 0.7 } else { 0.0 }, 0.55, dt); self.up.to(1.75 - if l.calm { 0.0 } else { 0.45 * ease(16.0, 36.0, sp) } + air * 0.6 + if open { 0.45 } else { 0.0 } + if r.wing { 0.5 } else { 0.0 }, 0.6, dt); self.fov.to(if tall { 70.0 } else { 60.0 } + if l.calm { 0.0 } else { (sp - 8.0).clamp(0.0, 34.0) * 0.50 + if r.boost > 0.0 { 7.0 } else { 0.0 } }, 0.45, dt); self.roll.to(if l.calm { 0.0 } else { -s.s.edge * 0.085 }, 0.26, dt); self.side.to(s.s.edge * (sp / 24.0).min(1.0) * 0.85, 0.5, dt); self.shake *= (-dt * 5.0).exp();
        let (sy, cy) = self.yaw.at.sin_cos(); let (st, ct) = self.tilt.at.sin_cos(); let f = v(sy * ct, st, -cy * ct); let right = v(cy, 0.0, sy); let base = v(p.x, y + 0.1, p.z); let rolling = r.state == State::Down && !r.buried && r.rolled > 2.0; let peek = self.peek.to(if rolling && !l.calm { 1.0 } else { 0.0 }, if rolling { 1.3 } else { 0.45 }, dt); let (sq, cq) = (self.yaw.at + peek * 0.85).sin_cos(); let g = v(sq * ct, st * (1.0 - 0.35 * peek), -cq * ct); let mut eye = base - g * (self.back.at + peek * 2.2) + UP * (self.up.at - 0.55 * peek) - right * (self.side.at * 0.35);                       // a rolling snowball is best seen from the side
        let floor = crate::rider::top_of(w, eye.x, eye.z); let toward = eye.lerp(base, 0.3); let near = crate::rider::top_of(w, toward.x, toward.z); let block = if near > w.height(toward.x, toward.z) + 0.02 && !r.on_rock { near + 0.9 - toward.y } else { 0.0 }; self.lift.to((floor + 1.1 - eye.y).max(block).clamp(0.0, 5.0), 0.22, dt); eye.y = (eye.y + self.lift.at).max(floor + 0.45); (eye, base + UP * (1.62 - 0.75 * peek) + f * (3.0 * (1.0 - peek)) + right * self.side.at)
    }
    /// Two cameras: the one that shows the rider off in the menu, and the one that chases. Pressing play swoops from one to the other
    pub fn look(&mut self, w: &World, s: &Seen, r: &Rider, l: Look) -> Cam {
        let tall = l.aspect < 1.0; let still = if l.calm { 0.0 } else { l.clock }; let p = s.s.p; let fwd = s.s.v.flat(); let yaw = if fwd.len() > 1.0 { fwd.x.atan2(-fwd.z) } else { r.h }; let around = |a: f64, d: f64, up: f64| p + v(-(a - yaw).sin() * d, up, (a - yaw).cos() * d); let far = if w.mode == Mode::Peak { 7000.0 } else { 1600.0 }; let clear = |mut e: V3, by: f64| { e.y = e.y.max(w.height(e.x, e.z) + by); e };
        if let Shot::Photo(a, b, d, side) = l.shot { let (sb, cb) = b.sin_cos(); let aim = p + UP * 0.95; let e = clear(aim + v(a.sin() * cb * d, sb * d, a.cos() * cb * d), 0.35); return camera(e, aim, if tall { 54.0 } else { 46.0 }, l.aspect, 0.2, far, if tall { 0.0 } else { side }, if tall { side * 1.1 } else { 0.0 }, 0.0); }
        if let Shot::Fixed(e, a, fov, side) = l.shot { return camera(e, a, if tall { fov * 1.12 } else { fov }, l.aspect, 0.12, far, if tall { 0.0 } else { side * 0.44 }, if tall { side * 0.42 } else { 0.0 }, 0.0); }
        if let Shot::Chair = l.shot {                                                  // from just ahead and to one side, looking back past the rider at the valley
            let up = heading(r.h); let right = v(-up.z, 0.0, up.x); let a = 0.75 + (l.clock * 0.16).sin() * 0.55; let e = p + (up * a.cos() - right * a.sin()) * 5.6 + UP * 1.9;                  // the outer side: the other cable's chairs never get in the way
            return camera(e, p + UP * 0.9, if tall { 62.0 } else { 52.0 }, l.aspect, 0.2, far, 0.0, 0.0, 0.0);
        }
        let play = matches!(l.shot, Shot::Play);
        let (eye, aim) = match l.shot {
            Shot::Over | Shot::Back(..) => { let a = -0.5 + (still * 0.18).sin() * 0.30; (around(a, 6.4, 2.0), p + UP * 1.2) }
            Shot::Door(h, _) => { let a = 2.55 + (still * 0.16).sin() * 0.42; let e = h + v(a.sin() * 11.5, 1.1 + (still * 0.23).sin() * 0.5, a.cos() * -11.5 * -1.0); (e, h.lerp(p, 0.35) - UP * 0.3) }
            _ => { let a = 0.62 + (still * 0.13).sin() * 0.20; (around(a, if tall { 5.4 } else { 4.1 }, 1.35 + (still * 0.21).sin() * 0.12), p + UP * if tall { 1.0 } else { 1.12 }) }
        };
        let eye = clear(eye, 0.75); let (mut ce, mut ca) = self.chase(w, s, r, l, tall); self.rear += (if self.look_back && matches!(l.shot, Shot::Play) { 1.0 } else { 0.0 } - self.rear).clamp(-l.dt * 5.0, l.dt * 5.0); if self.rear > 0.0 { let t = ease(0.0, 1.0, self.rear); let q = around(PI * t, 6.2, 2.1); let up = clear(q, 1.0); ce = ce.lerp(up, ease(0.0, 0.35, t)); ca = ca.lerp(p + UP * 1.7, ease(0.0, 0.6, t)); } let to = if play { 1.0 } else { 0.0 }; self.swoop += (to - self.swoop).clamp(-l.dt / 1.4, l.dt / 0.95); let k = self.swoop * self.swoop * (3.0 - 2.0 * self.swoop);
        let j = if l.calm { 0.0 } else { self.shake + l.near * 0.07 + if r.burning { 0.008 } else { 0.0 } + 0.011 * ease(22.0, 40.0, s.s.v.len()) * (1.0 - s.air) } * k; let jit = v((l.clock * 37.0).sin() * j, (l.clock * 31.0).cos() * j, 0.0); let rest = match l.shot { Shot::Menu => 1.0 - k, Shot::Door(_, side) => side * (1.0 - k), _ => 0.0 };
        let (mut e, mut a, mut fov) = (ce.lerp(eye, 1.0 - k) + jit, ca.lerp(aim, 1.0 - k) + jit * 0.5, mix(if tall { 62.0 } else { 52.0 }, self.fov.at, k));
        // through the rider's eyes: from where the head really is, looking where the ride is going. In the air it stays level and steady, so flips don't turn your stomach
        let want = if l.first && play && !matches!(r.state, State::Down | State::Perch | State::Done) && self.rear == 0.0 { 1.0 } else { 0.0 }; self.pov += (want - self.pov).clamp(-l.dt * 2.6, l.dt * 3.0); let pv = ease(0.0, 1.0, self.pov);
        if pv > 0.0 {
            let (sy, cy) = self.yaw.at.sin_cos(); let (st, ct) = (self.tilt.at - if r.wing { 0.08 } else { 0.31 + 0.06 * s.air }).clamp(-1.15, 0.2).sin_cos(); let f = v(sy * ct, st, -cy * ct);
            let pe = clear(p + self.head.lerp(v(0.0, 1.55, 0.0), if r.wing { 0.0 } else { s.air }) + v(sy, 0.0, -cy) * 0.11 + UP * 0.05, 0.45); let speed = if l.calm { 0.0 } else { (s.s.v.len() - 8.0).clamp(0.0, 34.0) * 0.30 + if r.boost > 0.0 { 6.0 } else { 0.0 } };
            e = e.lerp(pe + jit * 0.5, pv); a = a.lerp(pe + f * 6.0 + jit * 0.3, pv); fov = mix(fov, if tall { 86.0 } else { 72.0 } + speed, pv);
        }
        if let Shot::Back(be, ba, t) = l.shot { if t > 0.0 { let q = (e - a).unit(); let _ = q; e = clear(e.lerp(be, t), 2.0); a = a.lerp(ba, ease(0.0, 0.7, t)); fov = mix(fov, if tall { 64.0 } else { 46.0 }, t); } }
        let near = if w.mode == Mode::Peak { 0.35 } else { 0.25 }; camera(e, a, fov, l.aspect, mix(near, 0.18, pv), far, if tall { 0.0 } else { 0.42 * rest }, if tall { 0.52 * rest } else { 0.0 }, self.roll.at * k * (1.0 + pv * 0.9))
    }
}

// ---------------------------------------------------------------- the body: joints from a few simple rules, elbows and knees solved. Centimetres, board at the origin
const PEL: V3 = v(-9.0, 0.0, 88.0); const WAIST: V3 = v(-7.0, 0.0, 102.0); const NECK: V3 = v(2.0, 0.0, 146.0);
const fn side(p: V3, s: f64) -> V3 { v(p.x, p.y * s, p.z) }
const SH: V3 = v(0.0, 18.0, 139.0); const EL: V3 = v(4.0, 40.0, 121.0); const HA: V3 = v(14.0, 58.0, 106.0); const HP: V3 = v(-8.0, 10.0, 86.0); const KN: V3 = v(12.0, 28.0, 52.0); const AN: V3 = v(-3.5, 27.5, 13.0);
const X: V3 = v(1.0, 0.0, 0.0); const Y: V3 = v(0.0, 1.0, 0.0); const Z: V3 = v(0.0, 0.0, 1.0);
fn bend(a: V3, t: V3, l1: f64, l2: f64, pole: V3) -> (V3, V3) { let d = t - a; let l = d.len().clamp((l1 - l2).abs() + 1.0, l1 + l2 - 0.3); let d = d.unit(); let k = (l1 * l1 - l2 * l2 + l * l) / (2.0 * l); let p = (pole - d * pole.dot(d)).unit(); (a + d * k + p * (l1 * l1 - k * k).max(0.0).sqrt(), a + d * l) }
/// Keep a joint outside a tube of the body, so arms don't pass through the chest or legs
fn clear(p: V3, a: V3, b: V3, r: f64, fallback: V3) -> V3 {
    let d = b - a; let t = ((p - a).dot(d) / d.dot(d).max(1e-6)).clamp(0.0, 1.0); let q = a + d * t; let o = p - q; let l = o.len();
    if l >= r { p } else if l > 1.0 { q + o * (r / l) } else { q + fallback * r }
}
/// Bones: thirteen for the body, two for what the hands hold (ski poles, the outriggers of a sit-ski), and how far each ski moves when they tip side by side
pub const BONES: usize = 16;
/// How the body is standing: on what, in which style, and what it is playing at
#[derive(Clone, Copy, Default)]
pub struct Way { pub family: u8, pub style: u8, pub layback: f64, pub tweak: f64, pub pedal: f64, pub wing: bool, pub sit: bool, pub emote: u8, pub emote_t: f64, pub push: f64, pub push_t: f64 }
/// What the upper body does for an emote: where each hand goes (standing, chest towards +x, left hand at +y), and how the chest turns, bows, tips and bounces
#[derive(Clone, Copy, Default)] struct Act { l: Option<V3>, r: Option<V3>, turn: f64, bow: f64, tip: f64, hop: f64, nod: f64, w: f64 }
/// A shove to one side. `side`: plus is to the rider's right. `front`: 1 when the chest faces down the hill, 0 when it faces the right side of the trail
fn shove(side: f64, t: f64, front: bool, sw: f64) -> Act {
    if side == 0.0 { return Act::default(); } let back = ease(-0.18, -0.02, t) * (1.0 - ease(0.03, 0.12, t)); let out = ease(0.03, 0.14, t) * (1.0 - ease(0.28, 0.5, t)); let w = back.max(out); let far = (out - back * 0.45) / w.max(1e-3);
    if front { let y = -side; let one = v(20.0, y * (24.0 + 44.0 * far), 126.0); let two = v(26.0, y * (4.0 + 36.0 * far), 118.0); let (l, r) = if y > 0.0 { (one, two) } else { (two, one) }; return Act { l: Some(l), r: Some(r), turn: y * 0.55 * far, tip: -y * 0.22 * far, w, ..Default::default() }; }
    if side * sw > 0.0 { let x = 24.0 + 40.0 * far; Act { l: Some(v(x, 15.0, 126.0)), r: Some(v(x, -15.0, 126.0)), bow: 0.30 * far, w, ..Default::default() } } else { let x = -(12.0 + 48.0 * far); Act { l: Some(v(x, 22.0, 126.0)), r: Some(v(8.0, -26.0, 116.0)), bow: -0.20 * far, turn: 0.75 * far, w, ..Default::default() } }
}
fn act(id: u8, t: f64, look: f64) -> Act {
    if id == 0 { return Act::default(); } let long = crate::rider::EMOTES[id as usize % 9]; let w = ease(0.0, 0.22, t) * (1.0 - ease(long - 0.32, long, t)); let beat = |f: f64| (t * f).sin();
    let a = match id {
        1 => Act { r: Some(v(12.0, -38.0 + 15.0 * beat(8.5), 186.0 - 3.0 * beat(8.5).abs())), l: Some(v(8.0, 34.0, 100.0)), turn: 0.10 * beat(4.2), tip: 0.10, ..Default::default() },                    // wave
        2 => { let far = v(16.0, look * 62.0, 152.0 + 3.0 * beat(5.0)); let hip = v(4.0, -look * 24.0, 98.0); Act { l: Some(if look > 0.0 { far } else { hip }), r: Some(if look > 0.0 { hip } else { far }), turn: look * 0.28, bow: 0.05, ..Default::default() } }       // point down the hill
        3 => { let up = (t * 5.6).sin().abs(); Act { r: Some(v(16.0, -22.0, 146.0 + 42.0 * up)), l: Some(v(20.0, 22.0, 112.0)), bow: -0.10 * up, hop: 4.0 * up, nod: -0.15 * up, ..Default::default() } }                                              // fist pump
        4 => { let gap = 5.0 + 17.0 * beat(6.6).abs(); Act { l: Some(v(14.0, gap, 184.0)), r: Some(v(14.0, -gap, 184.0)), hop: 2.5 * beat(6.6).abs(), nod: -0.10, ..Default::default() } }                                                               // clap over the head
        5 => { let (a, b) = (beat(7.4), (t * 7.4).cos()); let roll = ease(1.7, 1.9, t % 2.6) * (1.0 - ease(2.4, 2.6, t % 2.6)); let one = Act { l: Some(v(20.0 + 6.0 * b, 30.0 + 16.0 * a, 118.0 + 22.0 * a.max(0.0))), r: Some(v(20.0 - 6.0 * b, -30.0 + 16.0 * a, 118.0 + 22.0 * (-a).max(0.0))), ..Default::default() };
            Act { l: one.l.map(|p| p.lerp(v(30.0 + 9.0 * a, 7.0, 126.0 + 9.0 * b), roll)), r: one.r.map(|p| p.lerp(v(30.0 - 9.0 * a, -7.0, 126.0 - 9.0 * b), roll)), turn: 0.34 * a, tip: 0.16 * a, hop: 4.0 * b.abs() - 3.0, nod: 0.08 * b, ..Default::default() } }                      // dance: swing, swing, roll the arms
        6 => { let s = beat(2.1); Act { l: Some(v(-2.0, 74.0, 140.0)), r: Some(v(-2.0, -74.0, 140.0)), tip: 0.34 * s, bow: 0.14, turn: 0.12 * s, ..Default::default() } }                                                           // aeroplane
        7 => { let b = ease(0.2, 0.7, t) * (1.0 - ease(1.7, 2.3, t)); Act { r: Some(v(17.0, 9.0, 112.0)), l: Some(v(-24.0, 46.0, 118.0)), bow: 0.86 * b, nod: 0.25 * b, ..Default::default() } }                                       // a bow
        _ => Act { l: Some(v(18.0, -13.0, 122.0)), r: Some(v(21.0, 13.0, 118.0)), bow: -0.14, nod: 0.10 * beat(3.2), turn: 0.05 * beat(1.6), ..Default::default() },                                                                // arms folded, nodding along
    }; Act { w, ..a }
}
/// Not something you ride: how you hold yourself in a wingsuit
const WING: u8 = 8;
/// Sitting on the chairlift
const CHAIR: u8 = 9;
fn set(out: &mut [f32], i: usize, q: Q, from: V3, to: V3) { let o = to - q.rot(from); for (k, x) in [q.v.x, q.v.y, q.v.z, q.w, o.x, o.y, o.z, 0.0].iter().enumerate() { out[i * 8 + k] = *x as f32; } }
pub fn pose(s: &Seen, t: f64, way: Way, out: &mut [f32]) {
    set(out, 15, Q::default(), V3::default(), V3::default());
    if way.sit { facing(s, t, Way { family: CHAIR, ..way }, out); return; }
    if way.wing { facing(s, t, Way { family: WING, ..way }, out); return; }
    if way.family == family::BOARD { sideways(s, t, way, out); set(out, 13, Q::default(), V3::default(), v(0.0, 0.0, -900.0)); set(out, 14, Q::default(), V3::default(), v(0.0, 0.0, -900.0)); } else { facing(s, t, way, out); }
}
/// Everything that rides facing down the hill: skis, a monoski, a skwal, a scoot, a bike, a sit-ski, lying on an airboard
fn facing(s: &Seen, t: f64, way: Way, out: &mut [f32]) {
    use family::*; let fam = way.family; let (c, g) = (s.s.crouch, s.s.grab); let air = s.air; let wob = (t * 2.1).sin() * 0.02;
    let on = (1.0 - s.air) * (1.0 - s.rail) * (1.0 - s.down); let local = s.s.q.conj().rot(s.s.n); let tip = local.x.atan2(local.z.max(0.2)).clamp(-1.3, 1.3) * on; let carve = ease(0.35, 1.05, tip.abs());
    // built facing +x with the left side at +y, then turned to face the nose (+y of the board)
    let turn = qa(Z, PI / 2.0); let low = v(-3.5, 0.0, 13.0); let stay = qa(Y, tip * match fam { SKIS | MONO | SKWAL => 0.34, _ => 0.06 }); let place = |p: V3| low + stay.rot(turn.rot(p) - low); let spin = stay * turn;
    let lay = way.layback; let inside = if tip > 0.0 { 1.0 } else { -1.0 };                      // which side of the board is in the snow; in the body's own frame +y is left, which is -x of the board
    let (mut pel, mut lean, mut feet, mut hands, knee_out, mut head_up);
    match fam {
        SKIS | MONO | SKWAL => {
            let fy = if fam == SKIS { 13.0 } else { 9.0 }; pel = v(-8.0 - c * 14.0 - g * 4.0 - lay * 8.0, 0.0, 87.0 - c * 30.0 - carve * 7.0 + s.legs * 100.0 - g * 8.0); lean = 0.14 + c * 0.50 + g * 0.30 - s.legs * 0.5 - lay * 0.3; knee_out = if fam == SKIS { 0.18 } else { 0.02 };
            feet = if fam == SKWAL { [v(17.0, 1.0, 13.0), v(-27.0, -1.0, 13.0)] } else { [v(-3.5, fy, 13.0), v(-3.5, -fy, 13.0)] };
            hands = [v(20.0 - c * 4.0, 37.0, 96.0 - c * 24.0), v(20.0 - c * 4.0, -37.0, 96.0 - c * 24.0)]; head_up = -0.05 - c * 0.25;
        }
        CHAIR => { pel = v(-8.0, 0.0, 56.0); lean = -0.05; feet = [v(30.0, 15.0, 15.0), v(30.0, -15.0, 15.0)]; hands = [v(19.0, 17.0, 69.0), v(19.0, -17.0, 69.0)]; knee_out = 0.1; head_up = 0.0; }
        WING => { pel = v(-4.0, 0.0, 87.0); lean = 0.06; feet = [v(-4.0, 26.0, 13.0), v(-4.0, -26.0, 13.0)]; hands = [v(-10.0, 72.0, 126.0), v(-10.0, -72.0, 126.0)]; knee_out = 0.1; head_up = -1.05; }
        SCOOT => { pel = v(-17.0 - c * 6.0, 0.0, 87.0 - c * 17.0 + s.legs * 70.0); lean = 0.34 + c * 0.35; feet = [v(-9.0, 9.0, 21.0), v(-27.0, -9.0, 21.0)]; hands = [v(21.0, 24.0, 101.0), v(21.0, -24.0, 101.0)]; knee_out = 0.25; head_up = -0.2; }
        BIKE => { pel = v(-15.0, 0.0, 60.0 - c * 6.0 + s.legs * 35.0); lean = 0.26 + c * 0.50; feet = [v(25.0, 20.0, 16.0), v(25.0, -20.0, 16.0)]; hands = [v(22.0, 23.0, 92.0), v(22.0, -23.0, 92.0)]; knee_out = 0.30; head_up = -0.25; }
        SIT => { pel = v(-7.0, 0.0, 41.0 + s.legs * 30.0); lean = 0.16 + c * 0.45; feet = [v(42.0, 8.0, 25.0), v(42.0, -8.0, 25.0)]; hands = [v(8.0, 46.0, 52.0 - c * 8.0), v(8.0, -46.0, 52.0 - c * 8.0)]; knee_out = 0.05; head_up = -0.1; }
        _ => { pel = v(-26.0, 0.0, 43.0 + s.legs * 20.0); lean = 1.36 - c * 0.08; feet = [v(-106.0, 17.0, 34.0), v(-106.0, -17.0, 34.0)]; hands = [v(34.0, 21.0, 36.0), v(34.0, -21.0, 36.0)]; knee_out = 0.1; head_up = -1.05; }
    }
    // the style: upright and loose, tucked and tidy, or sat back and flowing
    match way.style { 1 => { pel.z += 3.0; lean -= 0.06; for h in &mut hands { h.y *= 1.12; h.z += 5.0; } } 2 => { pel.z -= 6.0; lean += 0.16; head_up -= 0.10; for h in &mut hands { h.y *= 0.82; h.x += 6.0; } } 3 => { pel.x -= 6.0; lean -= 0.08; hands[0].z += 9.0; hands[1].z -= 6.0; } _ => {} }
    let poles = fam == SKIS || fam == MONO;
    for (k, h) in hands.iter_mut().enumerate() {
        let sd = if k == 0 { 1.0 } else { -1.0 };
        if fam == SKIS || fam == MONO || fam == SKWAL || fam == SIT { *h = *h + v((t * 1.7 + sd).sin() * 1.2, sd * 9.0 * air, 16.0 * air) + v((t * 9.0 + sd).sin() * 14.0, 0.0, (t * 8.0 - sd).cos() * 16.0) * s.down;
            // carving: the inside hand drops toward the snow, the outside one stays up and forward
            if carve > 0.0 && fam != SIT { let near_ = (sd < 0.0) == (inside > 0.0); let to = if near_ { v(2.0, sd * 52.0, 54.0 - lay * 30.0) } else { v(30.0, sd * 30.0, 100.0) }; *h = h.lerp(to, carve * (0.75 + 0.25 * lay)); } }
        // grabs reach for the board, the skis or the frame
        if g > 0.0 && fam != AIRBOARD { let want = match s.reach { 1 => (-1.0, v(14.0, -18.0, 26.0)), 2 => (1.0, v(-24.0, 20.0, 34.0)), 3 => (1.0, v(20.0, 26.0, 24.0)), _ => (-1.0, v(20.0, -26.0, 24.0)) }; let to = if fam >= SCOOT { v(want.1.x * 0.6, want.0 * 24.0, pel.z - 16.0) } else { want.1 };
            if want.0 == sd { *h = h.lerp(to + v(way.tweak * 8.0, 0.0, -way.tweak * 6.0), g); } else { *h = *h + v(-4.0, sd * (8.0 + way.tweak * 20.0), 20.0 + way.tweak * 24.0) * g; } }
    }
    // skis tip each about its own middle, side by side on the snow, so the inside leg folds and the outside one reaches. Boots stay flat on whatever they are clipped to
    let clipped = matches!(fam, SKIS | MONO | SKWAL); if clipped { let slide = if fam == SKIS { (v(tip.cos(), 0.0, -tip.sin()) - v(1.0, 0.0, 0.0)) * 13.0 } else { V3::default() }; set(out, 15, Q::default(), V3::default(), slide); for (k, f) in feet.iter_mut().enumerate() { let to = turn.rot(*f) + slide * if k == 0 { -1.0 } else { 1.0 }; *f = turn.conj().rot(low + stay.conj().rot(to - low)); } }
    let show = if way.push != 0.0 { shove(way.push, way.push_t, true, 1.0) } else if fam <= SKWAL { act(way.emote, way.emote_t, 1.0) } else { act(if way.emote == 7 { 0 } else { way.emote }, way.emote_t, 1.0) }; pel.z += show.hop * show.w; lean += show.bow * show.w * 0.8; head_up += show.nod * show.w - show.bow * show.w * 0.3; if fam == SKIS || fam == MONO || fam == SKWAL { hands[0].z += (t * 1.9).sin() * 0.8; }
    if way.tweak > 0.0 { pel.x += way.tweak * 9.0; for f in &mut feet { f.x -= way.tweak * 12.0; f.z += way.tweak * 16.0; } }
    let p = pel; let rp = qa(Y, lean.min(1.42)); let wa = p + rp.rot(WAIST - PEL); let twist = if fam == AIRBOARD { 0.0 } else { -s.twist * 0.28 };
    let rc = rp * qa(Z, twist + show.turn * show.w) * qa(X, wob + show.tip * show.w) * qa(Y, if fam == AIRBOARD { -0.08 } else { 0.05 + c * 0.14 + g * 0.2 }); let body = |j: V3| wa + rc.rot(j - WAIST);
    set(out, 0, spin * rp, PEL, place(p)); set(out, 1, spin * rc, WAIST, place(wa)); let hq = rc * qa(Y, head_up - c * 0.04); set(out, 2, spin * hq, NECK, place(body(NECK)));
    let (th, sh, ua, fa) = ((HP - KN).len(), (KN - AN).len(), (SH - EL).len(), (EL - HA).len());
    let mut legs = [(V3::default(), V3::default(), V3::default()); 2];
    for (k, sd) in [1.0, -1.0].into_iter().enumerate() {
        let j = |q: V3| side(q, sd); let hip = p + rp.rot(j(HP) - PEL); let (knee, foot) = bend(hip, feet[k], th, sh, if fam == AIRBOARD { v(0.2, sd * 0.3, -1.0) } else { v(1.0, sd * knee_out, 0.1) }); legs[k] = (hip, knee, foot);
        let thigh = if k == 0 { 7 } else { 9 }; set(out, thigh, spin * Q::swing(j(KN) - j(HP), knee - hip), j(HP), place(hip)); set(out, thigh + 1, spin * Q::swing(j(AN) - j(KN), foot - knee), j(AN), place(foot));
        // boots sit flat on whatever they stand on, toes forward
        set(out, if k == 0 { 11 } else { 12 }, if clipped { turn } else { spin * qa(Y, if fam == AIRBOARD { 1.45 } else { 0.0 }) }, j(AN), place(foot));
    }
    let chest = (p + rp.rot(v(1.0, 0.0, 6.0)), body(v(-1.0, 0.0, 134.0)));
    for (k, sd) in [1.0, -1.0].into_iter().enumerate() {
        let j = |q: V3| side(q, sd); let shoulder = body(j(SH)); let out_ = rc.rot(v(0.0, sd, 0.0)); let to = if k == 0 { show.l } else { show.r }; let aim = match to { Some(q) if fam != AIRBOARD => hands[k].lerp(body(q), show.w), _ => hands[k] }; let mut hand = clear(aim, chest.0, chest.1, 19.0, out_); for (hip, knee, foot) in legs { hand = clear(hand, hip, knee, 12.0, out_); hand = clear(hand, knee, foot, 10.0, out_); }
        let pole = if fam == AIRBOARD { v(-0.2, sd, -0.2) } else { v(-0.55, sd * 0.65, -0.35) }; let (elbow, _) = bend(shoulder, hand, ua, fa, rc.rot(pole)); let elbow = clear(elbow, chest.0, chest.1, 19.5, out_); let elbow = shoulder + (elbow - shoulder).unit() * ua; let end = elbow + (hand - elbow).unit() * fa;
        let arm = if k == 0 { 3 } else { 5 }; set(out, arm, spin * Q::swing(j(EL) - j(SH), elbow - shoulder), j(SH), place(shoulder)); set(out, arm + 1, spin * Q::swing(j(HA) - j(EL), end - elbow), j(EL), place(elbow));
        // the pole or outrigger hangs from the hand and trails back to the snow
        let h = place(end); if poles { let tip_ = stay.rot(turn.rot(v(-52.0 - air * 20.0 + g * 30.0, sd * (48.0 + air * 10.0), 2.0 + air * 50.0))); set(out, 13 + k, Q::swing(v(0.0, 0.0, -1.0), tip_ - h), V3::default(), h); }
        else if fam == SIT { let tip_ = stay.rot(turn.rot(v(14.0, sd * 58.0, 4.0))); set(out, 13 + k, Q::swing(v(0.0, 0.0, -1.0), tip_ - h), V3::default(), h); } else { set(out, 13 + k, Q::default(), V3::default(), v(0.0, 0.0, -900.0)); }
    }
}
/// Somebody on their own two feet: walking, bending, trying things on. `b`: see shop.rs. `feet`: where each ankle is, how the boot is tipped, and which way it points. Built facing +x
pub fn person(b: &[f64; 16], feet: &[(V3, f64, f64); 2], t: f64, emote: u8, emote_t: f64, out: &mut [f32]) {
    let show = act(emote, emote_t, 1.0); let w = show.w; let p = v(b[0], b[1], b[2] + show.hop * w); let rp = qa(Z, b[5]) * qa(X, b[4]) * qa(Y, b[3] + show.bow * w * 0.7); let wa = p + rp.rot(WAIST - PEL);
    let rc = rp * qa(Z, b[6] + show.turn * w) * qa(X, show.tip * w) * qa(Y, b[7] + show.bow * w * 0.3 + (t * 1.7).sin() * 0.008); let body = |j: V3| wa + rc.rot(j - WAIST);
    set(out, 0, rp, PEL, p); set(out, 1, rc, WAIST, wa); set(out, 2, qa(Z, b[5] + b[6] + b[8]) * qa(Y, b[9] + (show.nod + show.bow * 0.7) * w), NECK, body(NECK));
    let (th, sh, ua, fa) = ((HP - KN).len(), (KN - AN).len(), (SH - EL).len(), (EL - HA).len()); let mut legs = [(V3::default(), V3::default(), V3::default()); 2];
    for (k, sd) in [1.0, -1.0].into_iter().enumerate() {
        let j = |q: V3| side(q, sd); let (at, tip, yaw) = feet[k]; let hip = p + rp.rot(j(HP) - PEL); let out_ = qa(Z, yaw); let (knee, foot) = bend(hip, at, th, sh, out_.rot(v(1.0, sd * 0.10, 0.1))); legs[k] = (hip, knee, foot);
        let thigh = if k == 0 { 7 } else { 9 }; set(out, thigh, Q::swing(j(KN) - j(HP), knee - hip), j(HP), hip); set(out, thigh + 1, Q::swing(j(AN) - j(KN), foot - knee), j(AN), foot); set(out, 11 + k, out_ * qa(Y, tip), j(AN), foot);
    }
    let chest = (p + rp.rot(v(1.0, 0.0, 6.0)), body(v(-1.0, 0.0, 134.0)));
    for (k, sd) in [1.0, -1.0].into_iter().enumerate() {
        let j = |q: V3| side(q, sd); let shoulder = body(j(SH)); let away = rc.rot(v(0.0, sd, 0.0)); let i = 10 + k * 3; let own = v(b[i], b[i + 1], b[i + 2]); let aim = match if k == 0 { show.l } else { show.r } { Some(q) => own.lerp(body(q), w), _ => own };
        let mut hand = clear(aim, chest.0, chest.1, 18.0, away); for (hip, knee, _) in legs { hand = clear(hand, hip, knee, 11.0, away); } let (elbow, _) = bend(shoulder, hand, ua, fa, rc.rot(v(-0.75, sd * 0.42, -0.25))); let elbow = clear(elbow, chest.0, chest.1, 18.5, away); let elbow = shoulder + (elbow - shoulder).unit() * ua; let end = elbow + (hand - elbow).unit() * fa;
        let arm = if k == 0 { 3 } else { 5 }; set(out, arm, Q::swing(j(EL) - j(SH), elbow - shoulder), j(SH), shoulder); set(out, arm + 1, Q::swing(j(HA) - j(EL), end - elbow), j(EL), elbow); set(out, 13 + k, Q::default(), V3::default(), v(0.0, 0.0, -900.0));
    }
    set(out, 15, Q::default(), V3::default(), V3::default());
}
fn sideways(s: &Seen, t: f64, way: Way, out: &mut [f32]) {                // air, rail and down go smoothly from 0 to 1, so no pose ever snaps into another
    let (c, g, look) = (s.s.crouch, s.s.grab, s.look); let e = s.s.edge * look; let wob = (t * 2.1).sin() * 0.02; let mut set = |i: usize, q: Q, from: V3, to: V3| set(out, i, q, from, to);
    let lay = way.layback; let (up_, bent, arms) = match way.style { 1 => (3.0, -0.06, 6.0), 2 => (-6.0, 0.14, -7.0), 3 => (-2.0, -0.07, 3.0), _ => (0.0, 0.0, 0.0) };
    // on edge, the board tips far over but the body does not follow all the way: hips and chest stay over the snow
    let on = (1.0 - s.air) * (1.0 - s.rail) * (1.0 - s.down); let local = s.s.q.conj().rot(s.s.n); let tip = local.x.atan2(local.z.max(0.2)).clamp(-1.3, 1.3) * on; let carve = ease(0.35, 1.05, tip.abs()); let stay = qa(Y, tip * (0.42 + 0.16 * lay));
    let show = if way.push != 0.0 { shove(way.push, way.push_t, false, look) } else { act(way.emote, way.emote_t, look) };
    let ankle = v(-3.5, 0.0, 13.0); let lean = |p: V3| ankle + stay.rot(p - ankle);
    let p = lean(v(-9.0 - c * 11.0 - g * 4.0 + e * 5.0 - lay * 6.0, look * (c * 5.0 - if way.style == 3 { 5.0 } else { 0.0 }) + way.tweak * 8.0, (86.5 + up_ + show.hop * show.w + (t * 1.9).sin() * 0.5 - c * 29.0 - g * 6.0 - carve * 6.0 - lay * 10.0 + s.legs * 100.0).clamp(48.0, 94.0)));
    let rp = stay * qa(Z, look * 0.24) * qa(Y, (0.10 + bent + c * 0.42 + g * 0.22 - s.legs * 0.5 - lay * 0.3).clamp(-0.1, 0.72)); let wa = p + rp.rot(WAIST - PEL);
    let reach = match s.reach { 1 => Some((-1.0, v(16.0, -7.0, 5.0))), 2 => Some((1.0, v(-15.0, 7.0, 5.0))), 3 => Some((1.0, v(4.0, 66.0, 8.0))), 4 => Some((-1.0, v(4.0, -66.0, 8.0))), _ => None }; let tail = reach.map_or(0.0, |r| r.0);
    let rc = rp * qa(Z, look * 0.30 - s.twist * 0.55 + show.turn * show.w) * (qa(X, -tail * g * 0.36 + wob + s.s.edge * 0.08 + show.tip * show.w) * qa(Y, 0.04 + c * 0.22 + g * 0.28 + show.bow * show.w)); let body = |j: V3| wa + rc.rot(j - WAIST);
    set(0, rp, PEL, p); set(1, rc, WAIST, wa); set(2, stay * qa(Z, look * 1.12 - s.twist * 0.5) * qa(Y, 0.02 + c * 0.04 + (show.nod + show.bow * 0.7) * show.w), NECK, body(NECK));
    let (th, sh, ua, fa) = ((HP - KN).len(), (KN - AN).len(), (SH - EL).len(), (EL - HA).len());
    let mut legs = [(V3::default(), V3::default(), V3::default()); 2];
    for (k, (left, sd)) in [(true, 1.0), (false, -1.0)].into_iter().enumerate() {
        let j = |q: V3| side(q, sd); let hip = p + rp.rot(j(HP) - PEL); let foot = j(AN); let (knee, _) = bend(hip, foot, th, sh, v(1.0, sd * 0.55, 0.12)); legs[k] = (hip, knee, foot);
        set(if left { 7 } else { 9 }, Q::swing(j(KN) - j(HP), knee - hip), j(HP), hip); set(if left { 8 } else { 10 }, Q::swing(foot - j(KN), foot - knee), foot, foot); set(if left { 11 } else { 12 }, Q::default(), foot, foot);
    }
    let chest = (p + rp.rot(v(1.0, 0.0, 6.0)), body(v(-1.0, 0.0, 134.0)));
    for (left, sd) in [(true, 1.0), (false, -1.0)] {
        let j = |q: V3| side(q, sd); let shoulder = body(j(SH)); let up = s.air.max(s.rail); let lift = mix(4.0 + arms + s.s.edge.abs() * 11.0, 20.0, up) - s.legs * 45.0; let mut hand = body(j(HA)) + v(0.0, sd * 7.0 * up, lift - c * 4.0 + (t * 1.7 + sd).sin() * 1.5 + s.rail * (t * 5.0 + sd).sin() * 4.0) + v((t * 9.0 + sd).sin() * 14.0, 0.0, (t * 8.0 - sd).cos() * 16.0) * s.down;
        // laid over in a carve: the hand on the inside reaches for the snow, the other one lifts for balance
        if carve > 0.0 { let inside = if tip > 0.0 { 1.0 } else { -1.0 }; let drag = if (inside > 0.0) == (sd * look > 0.0) { 1.0 } else { 0.0 }; let to = if drag > 0.0 { v(inside * (50.0 + lay * 10.0), sd * 36.0, 66.0 - lay * 34.0) } else { body(j(HA)) + v(-inside * 8.0, sd * 4.0, 24.0) }; hand = hand.lerp(to, carve * (0.55 + 0.45 * drag)); }
        match reach { Some((k, to)) if k == sd => hand = hand.lerp(to + v(way.tweak * 6.0, 0.0, -way.tweak * 4.0), g), _ => hand = hand + v(-6.0, sd * (10.0 + way.tweak * 18.0), 22.0 + way.tweak * 26.0) * g }
        if let Some(q) = if left { show.l } else { show.r } { hand = hand.lerp(body(q), show.w); }
        let out_ = rc.rot(v(0.0, sd, 0.0));
        hand = clear(hand, chest.0, chest.1, 19.0, out_); for (hip, knee, foot) in legs { hand = clear(hand, hip, knee, 13.0, out_); hand = clear(hand, knee, foot, 11.0, out_); }
        let pole = v(-0.55, sd * 0.65, -0.35); let (elbow, _) = bend(shoulder, hand, ua, fa, rc.rot(pole)); let elbow = clear(elbow, chest.0, chest.1, 19.5, out_); let elbow = shoulder + (elbow - shoulder).unit() * ua; let end = elbow + (hand - elbow).unit() * fa;
        set(if left { 3 } else { 5 }, Q::swing(j(EL) - j(SH), elbow - shoulder), j(SH), shoulder); set(if left { 4 } else { 6 }, Q::swing(j(HA) - j(EL), end - elbow), j(EL), elbow);
    }
}

/// The wingsuit's cloth, as triangles: under each arm, and between the legs. Points in the rider's own centimetres
pub fn wings(bones: &[f32]) -> [V3; 18] {
    let at = |b: usize, p: V3| { let o = &bones[b * 8..b * 8 + 7]; Q { v: v(o[0] as f64, o[1] as f64, o[2] as f64), w: o[3] as f64 }.rot(p) + v(o[4] as f64, o[5] as f64, o[6] as f64) };
    let mut out = [V3::default(); 18]; let mut n = 0; let mut tri = |a: V3, b: V3, c: V3| { out[n] = a; out[n + 1] = b; out[n + 2] = c; n += 3; };
    let mut ankles = [V3::default(); 2]; let mut hips = [V3::default(); 2];
    for (k, sd) in [1.0, -1.0].into_iter().enumerate() {
        let j = |q: V3| side(q, sd); let (arm, leg) = if k == 0 { (3, 7) } else { (5, 9) };
        let (shoulder, hand, hip, knee, ankle) = (at(arm, j(SH)), at(arm + 1, j(HA)), at(leg, j(HP)), at(leg, j(KN)), at(leg + 1, j(AN)));
        tri(shoulder, hand, hip); tri(hip, hand, knee); hips[k] = hip; ankles[k] = ankle;
    }
    tri(hips[0], ankles[0], ankles[1]); tri(hips[0], ankles[1], hips[1]);
    out
}
