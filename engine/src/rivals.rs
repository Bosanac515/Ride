//! Other riders to race. They are not simulated as carefully as you are: each one follows its own line down The Run,
//! flies off whatever it rides off, and is a little faster when behind and a little slower when ahead, so it stays a race.
use crate::math::*;
use crate::rider::*;
use crate::view::*;
use crate::world::*;

pub const FOES: usize = 3;
const FINISH: f64 = END - 30.0;
/// what each one rides, how fast it likes to go (m/s), where it likes to be across the trail, and how much it weaves
const WHO: [(u8, f64, f64, f64); FOES] = [(family::SKIS, 31.0, -3.4, 3.0), (family::BOARD, 33.8, 3.4, 4.2), (family::SKIS, 36.4, -6.2, 2.4)];

pub struct Foe { pub r: Rider, pub seen: Seen, pub s: f64, speed: f64, d: f64, vy: f64, pub done: f64 }
pub struct Rivals { pub foes: Vec<Foe>, pub clock: f64, pub mine: f64, bumped: f64 }

impl Rivals {
    pub fn none() -> Rivals { Rivals { foes: vec![], clock: 0.0, mine: 0.0, bumped: 0.0 } }
    pub fn line_up(w: &World, n: usize) -> Rivals {
        let foes = WHO.iter().take(n.min(FOES)).map(|&(family, _, d, _)| { let mut r = Rider::new(w); r.family = family; let s = 2.0; r.p = w.spot(s, d, 0.0); let seen = Seen::new(&r); Foe { r, seen, s, speed: 9.0, d, vy: 0.0, done: 0.0 } }).collect();
        Rivals { foes, clock: 0.0, mine: 0.0, bumped: 0.0 }
    }
    /// One physics step. `you`: the player, who can be bumped into
    pub fn step(&mut self, w: &World, you: &mut Rider, dt: f64) -> bool {
        if self.foes.is_empty() { return false; }
        self.clock += dt; let ys = -you.p.z; if self.mine == 0.0 && ys >= FINISH { self.mine = self.clock; }
        self.bumped = (self.bumped - dt).max(0.0); let mut hit = false;
        for (k, f) in self.foes.iter_mut().enumerate() {
            let (_, top, lane, weave) = WHO[k];
            let want = if f.s > FINISH + 22.0 { 0.0 } else { top * (1.0 + ((ys - f.s) / 220.0).clamp(-0.09, 0.14)) };
            f.speed += (want - f.speed).clamp(-9.0 * dt, 6.0 * dt); f.s += f.speed * dt;
            if f.s < ys - 170.0 { f.s = ys - 170.0; }                            // never so far back that the snow under them is gone
            let room = (w.row(f.s).w - 3.0).max(2.0); let to = (lane + weave * (f.s / (27.0 + 6.0 * k as f64) + k as f64 * 2.1).sin()).clamp(-room, room);
            let was = f.d; f.d += (to - f.d).clamp(-7.0 * dt, 7.0 * dt); let across = (f.d - was) / dt;
            let x = w.course(f.s) + f.d; let ground = w.height(x, -f.s); let p = f.r.p;
            f.vy -= 12.6 * dt; let mut y = p.y + f.vy * dt; if y <= ground + 0.02 { f.vy = ((ground - p.y) / dt).clamp(-24.0, 8.0); y = ground; }
            let old = snap(&f.r);
            let np = v(x, y, -f.s); let flying = y - ground > 0.3; f.r.v = if f.speed > 0.1 { (np - p) * (1.0 / dt) } else { V3::default() }; f.r.p = np;
            let n = if flying { UP } else { w.normal(x, -f.s) }; f.r.n = f.r.n.lerp(n, (dt * 8.0).min(1.0)).unit();
            let fwd = v((w.course(f.s + 2.0) - w.course(f.s - 2.0)) * 0.25 + across / f.speed.max(6.0), 0.0, -1.0).unit(); let fwd = (fwd - f.r.n * fwd.dot(f.r.n)).unit();
            f.r.q = Q::basis(fwd.cross(f.r.n), fwd, f.r.n);
            f.r.edge += ((across * 0.2 + (to - f.d) * 0.25).clamp(-1.0, 1.0) - f.r.edge) * (dt * 6.0).min(1.0);
            f.r.state = if flying { State::Air } else { State::Ride }; f.r.air = if flying { f.r.air + dt } else { 0.0 };
            f.r.grab = toward(f.r.grab, if f.r.air > 0.4 { 1.0 } else { 0.0 }, 5.0, dt); f.r.grab_name = if f.r.grab > 0.2 { 1 + k as u8 } else { 0 };
            f.r.crouch = toward(f.r.crouch, if flying { 0.6 } else { 0.22 + f.r.edge.abs() * 0.3 + if (f.speed - top).abs() < 1.0 { 0.12 } else { 0.0 } }, 5.0, dt);
            if f.done == 0.0 && f.s >= FINISH { f.done = self.clock; }
            f.seen.see(w, &old, &f.r, 1.0, dt);
            // shoulder to shoulder
            let off = (you.p - f.r.p).flat(); if self.bumped == 0.0 && off.len() < 0.95 && (you.p.y - f.r.p.y).abs() < 1.2 && you.state == State::Ride && !flying {
                let side = if off.x >= 0.0 { 1.0 } else { -1.0 }; you.v.x += side * 3.0; f.d -= side * 0.7; self.bumped = 0.5; hit = true;
            }
        }
        hit
    }
    /// Where you are in the race: 1 is in front. After you cross the line it stays put
    pub fn place(&self, s: f64) -> usize { 1 + self.foes.iter().filter(|f| if self.mine > 0.0 { f.done > 0.0 && f.done < self.mine } else { f.done > 0.0 || f.s > s }).count() }
    /// Metres to whoever leads, or if that is you, minus your lead
    pub fn gap(&self, s: f64) -> f64 { self.foes.iter().map(|f| f.s).fold(f64::MIN, f64::max) - s }
}
