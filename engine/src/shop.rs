//! The Board Room, the shop at the top of the hill. You glide up to it, unclip, pick your board up, walk in, put it on the rack and step onto the stand. From there the page lets you try things on.
//! Distances here are in the shop's own frame: the middle of its front edge is 0,0,0, z comes out of the front, y is up. The model (work/assets/shop.py) uses the same numbers.
use crate::math::*;
use crate::rider::{ev, family, Event};
use crate::view::*;
use crate::world::*;

const AT: V3 = v(-9.0, 0.0, 20.0); const YAW: f64 = 1.94; const FLOOR: f64 = 0.22; const STAND: V3 = v(0.0, 0.0, -1.2); const TOP: f64 = 0.13; const SPOT: V3 = v(0.98, 0.0, -1.75);
/// Where you stop to unclip, and the way in
const STOP: V3 = v(0.5, 0.0, 5.0); const PACE: f64 = 1.42; const SOLE: f64 = 0.123;

/// How the body is held, before the feet have their say. Centimetres and radians: hips, lean, roll, hip turn, twist, bow, head turn, nod, left hand, right hand
type Held = [f64; 16];
const EASY: Held = [-3.5, 0.0, 95.5, 0.04, 0.0, 0.0, 0.0, 0.05, 0.0, 0.0, 6.0, 27.0, 95.0, 6.0, -27.0, 95.0];
fn blend(a: &Held, b: &Held, t: f64) -> Held { let mut o = *a; for i in 0..16 { o[i] = mix(a[i], b[i], t); } o }

#[derive(Clone, Copy, Default)] struct Foot { p: V3, yaw: f64, pitch: f64, from: V3, was: f64, to: V3, then: f64, t: f64 }
#[derive(Clone, Copy, PartialEq, Eq, Default)] pub enum Kind { #[default] Shut, Full, Short, There }

#[derive(Default)]
pub struct Shop {
    pub kind: Kind, t: f64, fam: u8, base: f64, p: V3, a: f64, held: Option<Held>, feet: [Foot; 2], gait: f64, walk: f64, speed: f64, stage: usize, stage_t: f64, turned: f64,
    ride: (V3, Q), from: (V3, Q), half: f64, flat: bool, pub focus: u8, pub spin: f64, spun: f64, react: (u8, f64), eye: V3, aim: V3, fov: f64, shift: f64, cut: bool, ticks: u32, pub here: bool, idle: f64, pub board: V3,
}
/// What happens in which order, and for how long
#[derive(Clone, Copy, PartialEq, Eq, Debug)] enum Do { Glide, Settle, First, Second, Out, Round, Lift, Walk, Rack, Turn, Stay }
const PLAN: [(Do, f64); 11] = [(Do::Glide, 1.55), (Do::Settle, 0.30), (Do::First, 1.10), (Do::Second, 1.0), (Do::Out, 0.85), (Do::Round, 0.68), (Do::Lift, 0.85), (Do::Walk, 99.0), (Do::Rack, 0.62), (Do::Turn, 1.05), (Do::Stay, f64::INFINITY)];

impl Shop {
    fn spot(&self, w: &World, x: f64, z: f64) -> f64 {                  // how high you stand here, in the shop's frame
        if x * x + (z - STAND.z) * (z - STAND.z) < 0.70 * 0.70 { return FLOOR + TOP; } if x.abs() < 3.95 && z < 1.64 && z > -4.3 { return FLOOR; } if x.abs() < 1.3 && z < 2.14 && z > 0.0 { return 0.13; }
        let q = self.out(v(x, 0.0, z)); w.height(q.x, q.z) - self.base
    }
    pub fn out(&self, p: V3) -> V3 { let (s, c) = YAW.sin_cos(); v(AT.x + c * p.x + s * p.z, self.base + p.y, AT.z - s * p.x + c * p.z) }
    fn way(a: V3) -> V3 { let (s, c) = YAW.sin_cos(); v(c * a.x + s * a.z, a.y, c * a.z - s * a.x) }
    /// The body's own axes: x ahead, y to the left, z up
    fn frame(a: f64) -> Q { let f = Shop::way(v(a.sin(), 0.0, a.cos())); Q::basis(f, UP.cross(f), UP) }
    pub fn prop(&self) -> (V3, f64) { (self.out(V3::default()), YAW) }
    fn boardish(&self) -> bool { self.fam == family::BOARD } fn clipped(&self) -> bool { self.fam <= family::SKWAL }
    /// `half`: half the length of what you ride, metres. `flat`: it has to stand on the floor the way it rides
    pub fn show(&mut self, half: f64, flat: bool, fam: u8) { self.half = half; self.flat = flat; self.fam = fam; }
    pub fn react(&mut self, kind: u8) { self.react = (kind, 0.0); }
    pub fn skip(&mut self, w: &World) { if self.here { return; } self.stage = 10; self.stage_t = 0.0; self.arrive(w); self.cut = true; }
    fn arrive(&mut self, w: &World) { self.here = true; self.p = v(STAND.x, FLOOR + TOP, STAND.z); self.a = 0.0; self.walk = 0.0; self.speed = 0.0; let (p, a) = (self.p, self.a); for k in 0..2 { let q = Shop::stance(p, a, k); self.feet[k] = Foot { p: v(q.x, self.spot(w, q.x, q.z), q.z), t: 1.0, yaw: a + if k == 0 { 0.16 } else { -0.16 }, ..Default::default() }; } }
    fn stance(p: V3, a: f64, k: usize) -> V3 { let sd = if k == 0 { 1.0 } else { -1.0 }; p + v(a.cos(), 0.0, -a.sin()) * (0.125 * sd) + v(a.sin(), 0.0, a.cos()) * -0.02 }

    pub fn open(&mut self, w: &World, kind: Kind) {
        let mut hi: f64 = -1e9; self.base = 0.0; for x in -2..=2 { for z in 0..=3 { let q = self.out(v(x as f64 * 1.9, 0.0, z as f64 * -1.4)); hi = hi.max(w.height(q.x, q.z)); } } let keep = (self.half, self.flat, self.fam, self.focus);
        *self = Shop { kind, base: hi - 0.10, spin: 0.0, cut: true, half: keep.0.max(0.3), flat: keep.1, fam: keep.2, focus: keep.3, a: 0.0, ..Default::default() };
        match kind {
            Kind::Shut => {}
            Kind::There => { self.stage = 10; self.arrive(w); }
            Kind::Short => { self.stage = 7; self.a = PI; self.p = v(0.25, 0.0, 3.1); self.plant(w); }
            Kind::Full => {
                self.p = STOP; self.stage = if self.boardish() { 0 } else if self.clipped() { 1 } else { 7 }; self.a = if self.boardish() { 0.0 } else { PI / 2.0 }; if !self.clipped() { self.a = PI; self.p = STOP + v(-0.9, 0.0, -0.3); }
                self.plant(w); let y = self.spot(w, STOP.x, STOP.z); self.ride = (v(STOP.x, y, STOP.z), Shop::frame(if self.boardish() { 0.0 } else { 0.0 }));          // the ride's x is to its right and y is its nose: facing out of the shop, the nose points along the shop front
            }
        }
        if kind != Kind::Full { self.ride = self.rack(); } self.from = self.ride; self.p.y = self.spot(w, self.p.x, self.p.z);
    }
    fn plant(&mut self, w: &World) { let (p, a) = (self.p, self.a); for k in 0..2 { let q = Shop::stance(p, a, k); self.feet[k] = Foot { p: v(q.x, self.spot(w, q.x, q.z), q.z), t: 1.0, yaw: a, ..Default::default() }; } }
    /// Where the board stands while you look around: on its tail, turning a little when you are choosing one
    fn rack(&self) -> (V3, Q) {
        let th = if self.flat { 0.75 } else { -0.30 } + self.spun; let x = Shop::way(v(th.cos(), 0.0, -th.sin()));
        if self.flat { (v(SPOT.x + 0.14, FLOOR + 0.03, SPOT.z + 0.1), Q::basis(x, UP.cross(x), UP)) } else { (v(SPOT.x, FLOOR + 0.08 + self.half, SPOT.z), Q::basis(x, UP, x.cross(UP))) }
    }
    /// Under the right arm, nose first
    fn carried(&self) -> (V3, Q) { let q = Shop::frame(self.a); let up = 0.05 * (self.gait * TAU * 2.0).sin() * self.walk; let c = q.rot(v(0.07, -0.262, 1.10 + 0.10 * up)); let tip = qa(v(0.0, 1.0, 0.0), 0.06 + 0.02 * up); (self.p + self.back(c), q * tip * Q::basis(v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0))) }
    /// A direction in the world, in the shop's frame
    fn back(&self, d: V3) -> V3 { let (s, c) = YAW.sin_cos(); v(c * d.x - s * d.z, d.y, s * d.x + c * d.z) }

    pub fn step(&mut self, w: &World, dt: f64, said: &mut Vec<Event>) {
        if self.kind == Kind::Shut || dt <= 0.0 { return; } self.t += dt; self.idle += dt; let (what, long) = PLAN[self.stage]; self.stage_t += dt; let t = self.stage_t; let u = (t / long).clamp(0.0, 1.0); let out = |s: &Shop, p: V3| s.out(p); let here = out(self, self.p); let mut say = |kind: u8, a: f64| said.push(Event { kind, a, b: 0.0, c: 0.0, p: here });
        let mut want = EASY; let mut done = t >= long; let mut rate = 8.0; let mut walking = false; let y0 = 13.0; let _ = y0;
        self.react.1 += dt; self.spun += wrap(self.spin * if self.focus == 4 { 1.0 } else { 0.0 } - self.spun) * k(6.0, dt);
        match what {
            Do::Glide => {                                              // slide in, throw the board across, stop
                let go = v(0.78, 0.0, -0.62).unit(); let left = 6.6 * (1.0 - u) * (1.0 - u); self.p = STOP - go * left; let across = ease(0.52, 0.86, u); self.a = mix(-0.672, 0.0, across) + 0.16 * ease(0.6, 0.8, u) * (1.0 - ease(0.85, 1.0, u));
                want = [-13.0 - 5.0 * across, -3.0, 74.0 - 9.0 * across, 0.28, 0.0, 0.10, 0.25, 0.12, 0.85, 0.12, 12.0, 52.0, 104.0, 10.0, -54.0, 100.0]; if u > 0.55 && self.ticks == 0 { self.ticks = 1; say(ev::SPRAY, 1.0); }
            }
            Do::Settle => { want = EASY; want[8] = 0.5 * (1.0 - u); want[9] = 0.35 * u; if self.clipped() && !self.boardish() { want[10] = 14.0; want[13] = 14.0; } }
            Do::First | Do::Second => {                                 // bend down, two pulls on the ratchet, and the foot is free
                let sd = if what == Do::First { 1.0 } else { -1.0 }; let wide = if self.boardish() { 27.5 } else { 13.0 }; let tug = (ease(0.42, 0.52, u) - ease(0.55, 0.62, u) + ease(0.66, 0.76, u) - ease(0.80, 0.88, u)).max(0.0);
                want = [-19.0, sd * wide * 0.34, 60.0, 0.86, sd * -0.10, sd * 0.18, sd * 0.20, 0.34, sd * 0.45, 0.95, 15.0, sd * wide + 7.0, 27.0, 15.0, sd * wide - 6.0, 26.0]; let near = if sd > 0.0 { 13 } else { 10 }; want[near] += 5.0 * tug; want[near + 2] += 15.0 * tug; if sd > 0.0 { want[10] = 12.0; want[11] = wide + 12.0; want[12] = 34.0; } else { want[13] = 12.0; want[14] = -wide - 12.0; want[15] = 34.0; } rate = 6.5;
                let n = (u > 0.44) as u32 + (u > 0.68) as u32 + (u > 0.90) as u32; if n > self.ticks { self.ticks = n; say(ev::BUCKLE, if n == 3 { 1.0 } else { 0.0 }); }
            }
            Do::Out => {                                                // one foot, then the other
                let go = v(self.a.sin(), 0.0, self.a.cos()); if self.ticks == 0 { self.ticks = 1; let q = STOP + go * 0.42; for k in 0..2 { let s = Shop::stance(q, self.a, k); let f = &mut self.feet[k]; f.from = f.p; f.was = f.yaw; f.to = v(s.x, 0.0, s.z); f.then = self.a; } }
                for k in 0..2 { let y = self.spot(w, self.feet[k].to.x, self.feet[k].to.z); let f = &mut self.feet[k]; let q = ((u - 0.46 * k as f64) / 0.44).clamp(0.0, 1.0); let was = f.t; f.t = q; let e = ease(0.0, 1.0, q); f.p = f.from.lerp(v(f.to.x, y, f.to.z), e) + UP * (0.13 * (PI * q).sin()); f.yaw = mix(f.was, f.then, e); f.pitch = 0.35 * (PI * q).sin(); if was < 1.0 && q >= 1.0 { say(ev::STEP, 0.0); } }
                self.p = STOP + go * (0.42 * ease(0.10, 0.95, u)); want[9] = 0.45; want[1] = if u < 0.46 { -7.0 } else { 6.0 }; want[2] = 91.0; want[0] = 0.0; want[10] = 16.0; want[11] = 34.0; want[12] = 104.0; want[14] = -36.0; want[15] = 104.0;
            }
            Do::Round => { if self.boardish() { self.a = PI * ease(0.0, 0.9, u); want[8] = 0.5 * (1.0 - u); want[9] = 0.30; self.shuffle(w, dt, &mut say); } else { done = true; } }
            Do::Lift => {                                               // down to the board, and up with it under one arm
                if !self.boardish() { done = true; } else { let down = ease(0.0, 0.30, u) * (1.0 - ease(0.42, 0.85, u)); want = blend(&EASY, &[-22.0, -4.0, 58.0, 1.05, 0.0, -0.10, -0.15, 0.30, -0.1, 0.9, 34.0, 12.0, 34.0, 40.0, -20.0, 22.0], down); rate = 11.0; if u > 0.4 { want[13] = 13.0; want[14] = -29.0; want[15] = 97.0; } let up = ease(0.36, 0.86, u); let (a, b) = (self.from, self.carried()); self.ride = (a.0.lerp(b.0, up) + UP * (0.10 * (PI * up).sin()), a.1.toward(b.1, up)); self.shuffle(w, dt, &mut say); if up > 0.0 && self.ticks == 0 { self.ticks = 1; say(ev::BUCKLE, 2.0); } }
            }
            Do::Walk => {
                walking = true; let to = STAND + v(0.0, 0.0, 0.10); let d = (to - self.p).flat(); let left = d.len(); let quick = PACE * ease(-0.10, 0.75, left).max(0.35); self.speed = toward(self.speed, quick, 5.0, dt); let steer = d.x.atan2(d.z); self.a += wrap(steer - self.a).clamp(-2.6 * dt, 2.6 * dt); let on = self.speed * dt * wrap(steer - self.a).cos().max(0.2); self.p = self.p + v(self.a.sin(), 0.0, self.a.cos()) * on.min(left); done = left < 0.06;
                let step = self.gait; self.gait += self.speed * dt / 1.24; for n in [0.0, 0.5] { if (step + n).floor() != (self.gait + n).floor() { say(ev::STEP, if self.p.z < 2.2 { 1.0 } else { 0.0 }); } }
                let g = self.gait * TAU; let big = self.speed / PACE; let s = g.sin() * big; want = EASY; want[0] = -3.0; want[1] = 2.2 * g.cos(); want[2] = 92.0 + 1.6 * (g * 2.0 + 0.6).cos() * big; want[3] = 0.085; want[5] = -0.13 * s; want[6] = 0.26 * s; want[4] = 0.03 * g.cos(); want[9] = -0.02; want[8] = 0.0;
                want[10] = 5.0 - 23.0 * s; want[11] = 26.0; want[12] = 97.0 + 7.0 * s * s - 3.0 * s; want[13] = 5.0 + 23.0 * s; want[14] = -26.0; want[15] = 97.0 + 7.0 * s * s + 3.0 * s; rate = 22.0;
                if self.kind == Kind::Full && self.boardish() { want[13] = 13.0 + 1.5 * s; want[14] = -29.0; want[15] = 97.0; self.ride = self.carried(); }
            }
            Do::Rack => {
                if self.kind == Kind::Full && self.boardish() { let (a, b) = (self.carried(), self.rack()); let e = ease(0.05, 0.95, u); self.ride = (a.0.lerp(b.0, e) + UP * (0.12 * (PI * e).sin()), a.1.toward(b.1, e)); let o = (1.0 - ease(0.7, 1.0, u)) * 1.0; want[13] = mix(EASY[13], 34.0, o); want[14] = mix(EASY[14], -44.0, o); want[15] = mix(EASY[15], 112.0, o); want[8] = -0.6 * o; want[5] = -0.25 * o; if u > 0.85 && self.ticks == 0 { self.ticks = 1; say(ev::RACK, 0.0); } } else { done = true; } self.shuffle(w, dt, &mut say);
            }
            Do::Turn => { self.a = PI + PI * ease(0.0, 0.9, u); self.p = self.p.lerp(v(STAND.x, self.p.y, STAND.z), k(5.0, dt)); want[8] = 0.55 * (1.0 - ease(0.5, 1.0, u)); self.shuffle(w, dt, &mut say); if done { self.a = 0.0; for f in &mut self.feet { f.yaw = wrap(f.yaw); f.then = wrap(f.then); } self.here = true; say(ev::ARRIVE, 0.0); } }
            Do::Stay => {
                let i = self.idle; want[1] = 3.2 * (i * 0.42).sin(); want[4] = -0.035 * (i * 0.42).sin(); want[5] = 0.05 * (i * 0.31).sin(); want[8] = 0.30 * (i * 0.23).sin() * ease(0.2, 0.7, (i * 0.23 + 1.0).sin().abs()); want[9] = 0.05 * (i * 0.37).cos(); want[10] = 7.0; want[13] = 6.0; want[2] += 0.5 * (i * 1.9).sin(); rate = 6.0;
                let (what, t) = self.react; let long = 1.5; if what > 0 && t < long { let e = ease(0.0, 0.25, t) * (1.0 - ease(long - 0.4, long, t)); let f = (t * 9.0).sin();
                    let to: Held = match what {
                        1 => [-4.5, 0.0, 95.0, 0.02, 0.0, 0.0, 0.10 * (t * 4.0).sin(), -0.02, 0.1, 0.55, 21.0, 10.0 + 1.5 * f, 122.0, 21.0, -10.0 - 1.5 * f, 122.0],                          // tug the jacket straight
                        2 => [-3.5, 0.0, 95.5, 0.03, 0.05, 0.0, 0.0, 0.0, 0.22 * (t * 3.0).sin(), 0.0, 10.0, 18.0, 172.0, 10.0, -18.0, 172.0],                                             // settle the helmet
                        3 => [-11.0, 3.0, 88.0, 0.40, 0.0, 0.14, 0.0, 0.18, 0.10, 0.85, 15.0, 18.0, 80.0 + 5.0 * f, 15.0, -18.0, 80.0 - 5.0 * f],                                                               // brush the pants down
                        4 => [-3.5, 0.0, 95.5, 0.05, 0.0, 0.0, 0.0, 0.06, 0.12 * (t * 4.0).sin(), 0.50, 34.0, 11.0, 133.0 + 3.0 * f, 34.0, -11.0, 133.0 - 3.0 * f],                                                      // look at the gloves
                        5 => [-3.5, 0.0, 95.5, 0.03, 0.0, 0.25, 0.50, 0.0, 0.65, 0.10, 2.0, 30.0, 104.0, 16.0, -22.0, 106.0],                                                               // over the shoulder
                        _ => [-3.5, 2.0, 95.0, 0.04, -0.03, 0.18, 0.24, 0.02, 0.55, 0.15, 20.0, 47.0, 128.0, 7.0, -27.0, 97.0],                                                          // there it is
                    }; want = blend(&want, &to, e); rate = 11.0; }
                self.p = STAND + UP * (FLOOR + TOP); self.ride = self.rack(); let to = if self.focus == 5 { PI } else { 0.0 } + if self.focus == 4 { 0.0 } else { self.spin }; self.a += wrap(to - self.a) * k(5.0, dt); self.turned = self.a;
            }
        }
        // feet: planted while riding, a walk while walking, and careful little steps in between. On the stand they turn with it
        let on_ride = matches!(what, Do::Glide | Do::Settle | Do::First | Do::Second); self.walk = toward(self.walk, walking as u8 as f64, 9.0, dt);
        if on_ride { let y = self.spot(w, self.p.x, self.p.z); let ground = v(self.p.x, y, self.p.z); let q = Shop::frame(self.a); let wide = if self.boardish() { 0.275 } else { 0.13 }; for k in 0..2 { let sd = if k == 0 { 1.0 } else { -1.0 }; let c = ground + self.back(q.rot(v(-0.035, wide * sd, 0.007))); self.feet[k] = Foot { p: c, yaw: self.a, t: 1.0, ..Default::default() }; } if self.boardish() { self.ride = (ground, q); } self.from = self.ride; }
        else if what == Do::Stay { let y = FLOOR + TOP; for k in 0..2 { let c = Shop::stance(self.p, self.a, k); self.feet[k] = Foot { p: v(c.x, y, c.z), yaw: self.a + if k == 0 { 0.20 } else { -0.20 }, t: 1.0, ..Default::default() }; } }
        else if walking {
            for k in 0..2 { let sd = if k == 0 { 1.0 } else { -1.0 }; let h = (self.gait + 0.5 * k as f64).rem_euclid(1.0); let big = self.speed / PACE; let far = 0.345 * big; let (f, up, tip) = if h < 0.58 { let q = h / 0.58; (mix(far, -far, q), 0.10 * ease(0.62, 1.0, q), 0.62 * ease(0.60, 1.0, q) - 0.26 * (1.0 - ease(0.0, 0.18, q))) } else { let q = (h - 0.58) / 0.42; (mix(-far, far, ease(-0.08, 1.05, q)), mix(0.10, 0.0, q) + 0.09 * (PI * q).sin(), mix(0.62, -0.26, ease(0.0, 0.8, q))) };
                let c = self.p + v(self.a.sin(), 0.0, self.a.cos()) * (f - 0.02) + v(self.a.cos(), 0.0, -self.a.sin()) * (0.095 * sd); let y = self.spot(w, c.x, c.z); let ground = if h < 0.58 { y } else { toward(self.feet[k].p.y - up, y, 14.0, dt).max(y - 0.02) }; let to = v(c.x, ground + up * big, c.z); let near = self.walk; let foot = &mut self.feet[k]; foot.p = foot.p.lerp(to, (near * 1.3).min(1.0)); foot.yaw += wrap(self.a - foot.yaw) * near; foot.pitch = mix(foot.pitch, tip * big, near); foot.t = 1.0; }
        } else { for f in &mut self.feet { if f.t >= 1.0 { f.pitch *= (-dt * 14.0).exp(); f.p.y = toward(f.p.y, 0.0_f64.max(f.p.y), 1.0, dt); } } }
        let y = (self.spot(w, self.p.x, self.p.z) * 0.5 + self.feet[0].p.y.min(self.feet[1].p.y) * 0.5).max(self.feet[0].p.y.min(self.feet[1].p.y) - 0.02); self.p.y = if self.held.is_none() || on_ride || self.here { self.spot(w, self.p.x, self.p.z) } else { toward(self.p.y, y, 9.0, dt) };
        self.held = Some(match &self.held { Some(b) => blend(b, &want, k(rate, dt)), None => want });
        if done && self.stage < 10 { self.stage += 1; self.stage_t = 0.0; self.ticks = 0; self.from = self.ride; if self.stage == 5 && !self.boardish() { self.stage = 7; } if self.stage == 8 { self.speed = 0.0; } }
        self.film(what, u, dt);
    }
    /// Little steps to stay under yourself while turning on the spot
    fn shuffle(&mut self, w: &World, dt: f64, say: &mut dyn FnMut(u8, f64)) {
        for k in 0..2 {
            let other = self.feet[1 - k].t; let c = Shop::stance(self.p, self.a, k); let y = self.spot(w, c.x, c.z); let f = &mut self.feet[k];
            if f.t >= 1.0 { let off = (c - f.p).flat().len(); let turn = wrap(self.a - f.yaw).abs(); if other >= 1.0 && (off > 0.13 || turn > 0.42) { f.from = f.p; f.was = f.yaw; f.t = 0.0; } else { continue; } }
            f.t += dt / 0.24; let e = ease(0.0, 1.0, f.t); f.p = f.from.lerp(v(c.x, y, c.z), e) + UP * (0.075 * (PI * f.t.min(1.0)).sin()); f.yaw = f.was + wrap(self.a - f.was) * e; f.pitch = 0.22 * (PI * f.t.min(1.0)).sin(); if f.t >= 1.0 { f.t = 1.0; f.pitch = 0.0; say(ev::STEP, if self.p.z < 2.2 { 1.0 } else { 0.0 }); }
        }
    }
    /// The camera: low and close for the unclipping, over the shoulder on the way in, then a picture window onto the stand
    fn film(&mut self, what: Do, u: f64, dt: f64) {
        let p = self.p; let (eye, aim, fov, shift, quick) = match what {
            Do::Glide => (v(3.5, 1.05, 9.3), p + UP * 0.80, 44.0, 0.0, 4.0), Do::Settle => (v(3.0, 0.95, 8.7), p + UP * 0.72, 42.0, 0.0, 1.8),
            Do::First | Do::Second => (v(2.35, 0.85, 7.9), p + UP * 0.55, 40.0, 0.0, 1.9), Do::Out | Do::Round | Do::Lift => (v(2.9, 1.25, 8.7), p + UP * 0.85, 44.0, 0.0, 1.8),
            Do::Walk if self.kind == Kind::Full && p.z > 1.0 => (v(p.x * 0.6 + 1.5, 1.75, (p.z + 3.4).max(4.2)), p + v(0.0, 1.10, -0.9), 46.0, 0.0, 1.9),
            _ => { let head = 1.60 + FLOOR + TOP; let s = STAND; let r = self.rack().0; match self.focus {
                1 => (v(0.25, head, 0.75), v(s.x, head, s.z), 34.0, 1.0, 3.2), 2 => (v(0.35, 1.62, 1.35), v(s.x, 1.55, s.z), 36.0, 1.0, 3.2), 3 => (v(0.35, 1.05, 1.55), v(s.x, 0.88, s.z), 36.0, 1.0, 3.2), 4 => (v(0.55, 1.35, 2.35), v(r.x - 0.46, 1.06, r.z), 40.0, 1.0, 3.2), 5 => (v(0.35, 1.65, 1.55), v(s.x, 1.52, s.z), 36.0, 1.0, 3.2), 6 => (v(0.30, 1.50, 1.20), v(s.x, 1.28, s.z), 36.0, 1.0, 3.2),
                _ => (v(0.45, 1.42, 2.95), v(s.x + 0.12, 1.18, s.z), 37.0, 1.0, if self.here { 3.2 } else { 1.7 }) } }
        }; let _ = u;
        if self.cut { self.cut = false; self.eye = eye; self.aim = aim; self.fov = fov; self.shift = shift; } else { let n = k(quick, dt); self.eye = self.eye.lerp(eye, n); self.aim = self.aim.lerp(aim, k(quick * 1.5, dt)); self.fov = mix(self.fov, fov, n); self.shift = mix(self.shift, shift, n); }
    }
    /// Eye, target, how wide, and how far to one side the picture sits to leave room for the page
    pub fn view(&self, tall: bool) -> (V3, V3, f64, f64) { let back = if tall { (self.eye - self.aim) * mix(0.34, 0.62, self.shift) } else { V3::default() }; (self.out(self.eye + back), self.out(self.aim), self.fov, self.shift) }
    /// Everybody else's numbers: where you are, which way, and how high the floor is
    pub fn stand(&self) -> (V3, Q) { (self.out(self.p), Shop::frame(self.a)) }
    pub fn riding(&self) -> (V3, Q) { (self.out(self.ride.0), self.ride.1) }
    /// While you are still clipped in, a skier's skis and poles belong to the body
    pub fn pose(&self, clock: f64, emote: u8, emote_t: f64, out: &mut [f32]) {
        let q = Shop::frame(self.a); let mut feet = [(V3::default(), 0.0, 0.0); 2]; for k in 0..2 { let f = &self.feet[k]; let d = Shop::way(f.p - self.p); let c = q.conj().rot(d); feet[k] = (v(c.x, c.y, c.z + SOLE) * 100.0, f.pitch, wrap(f.yaw - self.a)); }
        person(&self.held.unwrap_or(EASY), &feet, clock, emote, emote_t, out);
    }
}
