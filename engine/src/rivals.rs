//! Other riders to race. They are not simulated as carefully as you are: each one follows its own line down the hill,
//! flies off whatever it rides off, and is a little faster when behind and a little slower when ahead, so it stays a race.
//! They are solid, though. Everybody has a balance: bumps and shoves wear it down, and when it is gone you go down.
use crate::math::*;
use crate::rider::*;
use crate::view::*;
use crate::world::*;

pub const FOES: usize = 5;
const FINISH: f64 = END - 30.0;
const REACH: f64 = 3.0;                     // how far a shove carries, metres to the side
const SWING: f64 = 0.16;                    // seconds between raising the arms and landing the shove

/// Race: first to the front door. Knockout: whoever is last when the clock runs out is out. Takedown: knock over as many as you can. School: one patient rider to practise on
#[derive(Clone, Copy, PartialEq, Eq, Default)] pub enum Kind { #[default] Race, Knockout, Takedown, School, Online }
/// what each one rides, how fast it likes to go (m/s), where it likes to be across the trail, how much it weaves, and how quick it is to shove
struct Who { family: u8, top: f64, lane: f64, weave: f64, mean: f64 }
const WHO: [Who; FOES] = [
    Who { family: family::SKIS, top: 31.0, lane: -3.4, weave: 3.0, mean: 0.6 }, Who { family: family::BOARD, top: 33.6, lane: 3.4, weave: 4.2, mean: 1.0 }, Who { family: family::SKIS, top: 36.2, lane: -6.4, weave: 2.4, mean: 0.35 },
    Who { family: family::BOARD, top: 32.4, lane: 6.6, weave: 3.4, mean: 1.5 }, Who { family: family::BOARD, top: 34.8, lane: 0.8, weave: 4.8, mean: 0.8 },
];

pub struct Foe { pub net: Option<Heard>, pub r: Rider, pub seen: Seen, pub s: f64, speed: f64, d: f64, shoved: f64, vy: f64, pub done: f64, steady: f64, rest: f64, aim: f64, hurt: f64, pub out: f64, cap: f64 }
/// How many numbers go down the wire for one rider, several times a second
pub const NET: usize = 32;
/// A friend's rider as they last told us, and how long ago that was
#[derive(Clone, Copy)] pub struct Heard { p: V3, v: V3, q: Q, n: V3, age: f64 }
/// Put your own rider into the numbers to send
pub fn tell(r: &Rider, sit: bool, out: &mut [f32]) {
    let state = match r.state { State::Ride => 0, State::Grind => 1, State::Air => 2, State::Down => 3, State::Done => 4, State::Perch => 5 };
    let all = [r.p.x, r.p.y, r.p.z, r.v.x, r.v.y, r.v.z, r.q.v.x, r.q.v.y, r.q.v.z, r.q.w, r.n.x, r.n.y, r.n.z, r.edge, r.crouch, r.grab, r.air, r.sw, r.turn, r.w[0], r.push, r.push_t.min(9.0), r.emote as f64, r.emote_t, r.tweak, r.layback, r.slash,
        state as f64, r.grab_name as f64, r.family as f64, r.style as f64, if r.wing || sit { r.wing as u8 as f64 } else { 0.0 }];
    for (o, x) in out.iter_mut().zip(all) { *o = x as f32; }
}
#[derive(Default)]
pub struct Rivals {
    pub foes: Vec<Foe>, pub kind: Kind, pub clock: f64, pub mine: f64, pub steady: f64, bumped: f64, want: f64, swing: f64, rest: f64,
    pub took: u32, streak: u32, last_took: f64, pub fuse: f64, pub lost: bool, pub won: bool, rng: u32,
}
/// Something heavy happened to foe `k`: it loses some balance, and may go over
fn wear(f: &mut Foe, by: f64) -> bool { if f.r.state == State::Down || f.r.ghost > 0.0 || f.out > 0.0 { return false; } f.steady -= by; f.hurt = 0.35; if f.steady > 0.0 { return false; } knock(f); true }
fn knock(f: &mut Foe) { f.r.state = State::Down; f.r.down = 1.9; f.r.falls += 1; let side = sign(f.shoved); f.r.tip = v(-(f.speed * 0.05).min(1.6), 1.1 * side, -5.6 * side); f.vy = f.vy.max(1.1); f.r.push = 0.0; f.aim = 0.0; f.steady = f.cap; }

impl Rivals {
    pub fn none() -> Rivals { Rivals { steady: 1.0, rng: 7, ..Default::default() } }
    pub fn line_up(w: &World, n: usize, kind: Kind) -> Rivals { Rivals::line_up_from(w, n, kind, 0.0) }
    /// `from`: how far down the hill you are already
    pub fn line_up_from(w: &World, n: usize, kind: Kind, from: f64) -> Rivals {
        let foes = WHO.iter().take(n.min(FOES)).enumerate().map(|(k, q)| { let mut r = Rider::new(w); r.family = q.family; let (s, d) = if kind == Kind::Takedown { (22.0 + 13.0 * k as f64, q.lane) } else { (2.0 + (k % 2) as f64 * 1.6, [-3.2, 3.2, -6.0, 6.0, -8.8][k]) }; let (s, d) = if kind == Kind::School { (from + 14.0, 3.0) } else { (s, d) }; r.p = w.spot(s, d, 0.0); let seen = Seen::new(&r); Foe { net: None, r, seen, s, speed: 9.0, d, shoved: 0.0, vy: 0.0, done: 0.0, steady: 1.0, rest: 5.0 + k as f64 * 1.3, aim: 0.0, hurt: 0.0, out: 0.0, cap: if kind == Kind::Takedown { 0.62 } else { 1.0 } } }).collect();
        Rivals { foes, kind, steady: 1.0, fuse: 26.0, rng: 7 + (w.seed & 0xffff) * 2, ..Default::default() }
    }
    /// Friends over the wire: five places, all empty until somebody is heard from
    pub fn friends(w: &World) -> Rivals {
        let mut a = Rivals::line_up(w, FOES, Kind::Race); a.kind = Kind::Online; for f in a.foes.iter_mut() { f.out = 10.0; f.r.p = v(0.0, -9e3, 9e3); } a
    }
    /// News of friend `k`. Anything that is not a number is thrown away
    pub fn hear(&mut self, w: &World, k: usize, a: &[f32]) {
        if self.kind != Kind::Online || k >= self.foes.len() || a.len() < NET || a.iter().any(|x| !x.is_finite() || x.abs() > 1e6) { return; }
        let g = |i: usize| a[i] as f64; let f = &mut self.foes[k];
        let p = v(g(0), g(1), g(2)); let mut vel = v(g(3), g(4), g(5)); if vel.len() > 90.0 { vel = vel.unit() * 90.0; }
        let q = Q { v: v(g(6), g(7), g(8)), w: g(9) }.unit(); let n = v(g(10), g(11), g(12)).unit();
        let fresh = f.out > 0.0 || (f.r.p - p).len() > 12.0;
        f.net = Some(Heard { p, v: vel, q, n, age: 0.0 }); f.out = 0.0;
        let r = &mut f.r; r.edge = g(13).clamp(-2.0, 2.0); r.crouch = g(14).clamp(0.0, 1.0); r.grab = g(15).clamp(0.0, 1.0); r.air = g(16).max(0.0); r.sw = g(17).clamp(-1.0, 1.0); r.turn = g(18); r.w[0] = g(19).clamp(-20.0, 20.0);
        r.push = g(20).clamp(-1.0, 1.0); r.push_t = g(21); r.emote = g(22).clamp(0.0, 8.0) as u8; r.emote_t = g(23); r.tweak = g(24).clamp(-1.0, 1.0); r.layback = g(25).clamp(0.0, 1.0); r.slash = g(26).clamp(0.0, 2.0);
        r.state = match g(27) as i32 { 1 => State::Grind, 2 => State::Air, 3 => State::Down, 4 => State::Done, 5 => State::Perch, _ => State::Ride };
        r.grab_name = g(28).clamp(0.0, 4.0) as u8; r.family = (g(29).max(0.0) as u8).min(9); r.style = g(30).clamp(0.0, 9.0) as u8; r.wing = g(31) > 0.5;
        if fresh { r.p = p; r.v = vel; r.q = q; r.n = n; f.seen = Seen::new(r); f.seen.see(w, &snap(r), r, 1.0, 0.016); }
        f.s = -p.z;
    }
    pub fn gone(&mut self, k: usize) { if self.kind == Kind::Online && k < self.foes.len() { let f = &mut self.foes[k]; f.out = 10.0; f.net = None; f.r.p = v(0.0, -9e3, 9e3); } }
    /// Between the news each friend is carried on along the way they were going, and eased towards where they said they were
    fn follow(&mut self, w: &World, dt: f64) {
        for f in self.foes.iter_mut() {
            let Some(mut h) = f.net else { continue; }; if f.out > 0.0 { continue; }
            h.age += dt; f.net = Some(h); if h.age > 6.0 { f.out = 10.0; f.net = None; continue; }                       // nothing for six seconds: they have gone
            let old = snap(&f.r); let going = h.age < 0.4; let vel = if going { h.v } else { V3::default() }; let to = h.p + h.v * h.age.min(0.4); let k = 1.0 - (-dt * 10.0).exp();
            f.r.p = (f.r.p + vel * dt).lerp(to, k); f.r.v = vel; f.r.q = f.r.q.toward(h.q, k); f.r.n = f.r.n.lerp(h.n, k).unit(); f.r.push_t += dt; f.r.emote_t += dt; if f.r.state == State::Air { f.r.air += dt; }
            f.s = -f.r.p.z; f.seen.see(w, &old, &f.r, 1.0, dt);
        }
    }
    fn dice(&mut self) -> f64 { self.rng ^= self.rng << 13; self.rng ^= self.rng >> 17; self.rng ^= self.rng << 5; self.rng as f64 / u32::MAX as f64 }
    pub fn shove(&mut self) { if !self.foes.is_empty() { self.want = 0.25; } }
    /// Who is close enough to shove, and on which side of you: plus is right
    pub fn near(&self, you: &Rider) -> Option<(usize, f64)> { self.within(you, REACH + 0.2, 2.8) }
    fn within(&self, you: &Rider, wide: f64, long: f64) -> Option<(usize, f64)> {
        let ys = -you.p.z; let mut best = (wide, None); for (k, f) in self.foes.iter().enumerate() { if f.out > 0.0 || f.r.state == State::Down || f.r.ghost > 0.0 { continue; } let dx = f.r.p.x - you.p.x; if (f.s - ys).abs() < long && dx.abs() < best.0 && (f.r.p.y - you.p.y).abs() < 2.2 { best = (dx.abs(), Some((k, sign(dx)))); } } best.1
    }
    /// One physics step. `you`: the player, who can be bumped into. Says how hard the camera should shake
    pub fn step(&mut self, w: &World, you: &mut Rider, dt: f64) -> f64 {
        if self.foes.is_empty() { return 0.0; }
        if self.kind == Kind::Online { self.follow(w, dt); return 0.0; }
        self.clock += dt; let ys = -you.p.z; let mut shake: f64 = 0.0; if self.mine == 0.0 && ys >= FINISH && !w.endless() { self.mine = self.clock; }
        self.bumped = (self.bumped - dt).max(0.0); self.want = (self.want - dt).max(0.0); self.rest = (self.rest - dt).max(0.0); self.steady = (self.steady + dt * 0.16).min(1.0); let live = you.state == State::Ride && you.ghost <= 0.0;
        self.drive(w, you, ys, dt);

        // your shove: the arms go up first, and land a moment later
        if self.want > 0.0 && self.rest == 0.0 && you.state == State::Ride { let to = self.within(you, 5.2, 4.2); let side = to.map_or(if you.edge >= 0.0 { 1.0 } else { -1.0 }, |n| n.1); if let Some((k, _)) = to { let f = &self.foes[k]; you.v.x += ((f.r.p.x - you.p.x).abs() - 1.4).clamp(0.0, 3.0) * side * 3.2; you.v.z -= (f.s - ys).clamp(-1.0, 3.0) * 1.2; }          // lean in: a shove closes the last bit of distance
            you.push = side; you.push_t = 0.0; self.swing = SWING; self.rest = 0.62; self.want = 0.0; }
        if self.swing > 0.0 { self.swing -= dt; if self.swing <= 0.0 && you.state == State::Ride {
            if let Some((k, side)) = self.near(you).filter(|n| n.1 == sign(you.push)) {
                let hard = 0.62 + if you.boost > 0.0 { 0.40 } else { 0.0 }; let f = &mut self.foes[k]; f.shoved += side * 7.0; let down = wear(f, hard); you.v.x -= side * 1.1; shake = 0.06; let p = f.r.p; you.events.push(Event { kind: ev::SHOVE, a: k as f64, b: down as u8 as f64, c: 0.0, p }); if down { self.score(you, k, true); }
            } else { let p = you.p; you.events.push(Event { kind: ev::MISS, a: 0.0, b: 0.0, c: 0.0, p }); }
        } }

        // shoulder to shoulder, and into the back of whoever is in front
        for k in 0..self.foes.len() {
            let f = &mut self.foes[k]; if f.out > 0.0 || f.r.state == State::Down || f.r.ghost > 0.0 || !live { continue; }
            let off = (you.p - f.r.p).flat(); let near = v(off.x, 0.0, off.z * 0.72); if near.len() > 1.02 || (you.p.y - f.r.p.y).abs() > 1.25 { continue; }
            let n = if off.len() > 0.05 { off.unit() } else { v(1.0, 0.0, 0.0) }; let close = -(you.v - f.r.v).dot(n); let gap = 1.02 - near.len(); you.p = you.p + n * (gap * 0.5); f.d -= n.x * gap * 0.5;
            if close <= 0.0 { continue; }
            let hit = close * 0.55 + 0.9; you.v = you.v + n * (hit * if n.z.abs() > 0.7 { 0.5 } else { 1.0 }); f.shoved -= n.x * hit * 1.25; f.speed = (f.speed + n.z * hit * 0.8).max(4.0); if self.bumped > 0.0 { continue; } self.bumped = 0.34;
            // the one who drives into it comes off better, and boosting helps
            let mine = -you.v.flat().dot(n); let theirs = f.r.v.flat().dot(n); let lead = if mine > theirs { 1.0 } else { 0.45 } * if you.boost > 0.0 { 1.7 } else { 1.0 }; let hurt = (close * 0.075).clamp(0.05, 0.75);
            let down = wear(f, hurt * lead); let p = f.r.p; self.steady -= hurt * 0.42 / lead.max(0.5); you.events.push(Event { kind: ev::BUMP, a: close, b: k as f64, c: 0.0, p }); shake = shake.max((close * 0.014).min(0.16)); if down { self.score(you, k, true); }
        }

        // their shoves. They raise their arms first, so you can see it coming and get away
        if live && self.kind != Kind::School { for k in 0..self.foes.len() {
            let luck = self.dice(); let mean = WHO[k].mean * if self.kind == Kind::Race { 1.0 } else { 1.5 }; let f = &mut self.foes[k]; if f.out > 0.0 || f.r.state != State::Ride || f.r.ghost > 0.0 { f.aim = 0.0; continue; }
            let dx = you.p.x - f.r.p.x; let by = (f.s - ys).abs() < 1.9 && dx.abs() < REACH;
            if f.aim > 0.0 { f.aim -= dt; if f.aim <= 0.0 { f.rest = 4.4 / mean.max(0.3) + luck * 2.5; if by && sign(dx) == sign(f.r.push) { let side = sign(dx); you.v.x += side * 4.4; f.shoved -= side * 1.0; self.steady -= 0.36; shake = 0.12; let p = you.p; let fell = self.steady <= 0.0; you.events.push(Event { kind: ev::HIT, a: k as f64, b: fell as u8 as f64, c: side, p }); } } }
            else if f.rest <= 0.0 && by && luck < 0.03 { f.aim = 0.34; f.r.push = sign(dx); f.r.push_t = -0.18; }
        } }
        if self.steady <= 0.0 { self.steady = 1.0; if live { you.fall(); } }
        self.jostle(); self.count(w, you, ys, dt); shake
    }
    /// A rider is down and it was your doing
    fn score(&mut self, you: &mut Rider, k: usize, yours: bool) {
        if !yours { return; } self.streak = if self.clock - self.last_took < 5.0 { (self.streak + 1).min(5) } else { 1 }; self.last_took = self.clock; self.took += 1; let won = 250.0 * self.streak as f64; you.score += won; you.flow = (you.flow + 0.35).min(1.0); you.boost = you.boost.max(0.8); self.steady = (self.steady + 0.4).min(1.0); let p = self.foes[k].r.p; you.events.push(Event { kind: ev::DOWNED, a: k as f64, b: won, c: self.streak as f64, p });
    }
    /// They get in each other's way too
    fn jostle(&mut self) {
        for i in 0..self.foes.len() { for j in i + 1..self.foes.len() { let (a, b) = self.foes.split_at_mut(j); let (a, b) = (&mut a[i], &mut b[0]); if a.out > 0.0 || b.out > 0.0 || (a.s - b.s).abs() > 1.7 || (a.r.p.y - b.r.p.y).abs() > 1.2 { continue; } let dx = a.d - b.d; if dx.abs() > 1.05 { continue; }
            let side = if dx == 0.0 { 1.0 } else { sign(dx) }; let hit = 1.1 + (a.speed - b.speed).abs() * 0.12; a.d += side * 0.01; b.d -= side * 0.01; if a.shoved.abs() < 1.2 { a.shoved += side * hit; } if b.shoved.abs() < 1.2 { b.shoved -= side * hit; } if a.hurt <= 0.0 && b.hurt <= 0.0 { let (x, y) = ((a.s as i64 & 3) == 0, (b.s as i64 & 3) == 1); wear(a, if x { 0.4 } else { 0.12 }); wear(b, if y { 0.4 } else { 0.12 }); } } }
    }
    /// Everybody rides their own line
    fn drive(&mut self, w: &World, you: &Rider, ys: f64, dt: f64) {
        let kind = self.kind; let clock = self.clock; let edge = w.made_to() - 40.0; let left = self.foes.iter().filter(|f| f.out == 0.0).count();
        for (k, f) in self.foes.iter_mut().enumerate() {
            let q = &WHO[k]; if f.out > 0.0 { f.out += dt; if f.out > 6.0 { continue; } } f.rest = (f.rest - dt).max(0.0); f.hurt = (f.hurt - dt).max(0.0); f.r.ghost = (f.r.ghost - dt).max(0.0); f.steady = (f.steady + dt * 0.09).min(f.cap); f.r.push_t += dt; if f.r.push_t > 0.5 { f.r.push = 0.0; }
            let ahead = f.s - ys; let pace = -you.v.z; let want = match kind {
                Kind::Race if f.s > FINISH + 22.0 => 0.0, Kind::Race => q.top * (1.0 + (-ahead / 220.0).clamp(-0.09, 0.14)),
                Kind::Knockout => (26.3 + (q.top - 31.0) * 0.45 + 0.55 * (FOES - left) as f64) * (1.0 + (-ahead / 120.0).clamp(-0.16, 0.26)),
                Kind::Takedown => pace.max(13.0) * (1.0 - 0.20 * ease(1.0, 26.0, ahead) + 0.20 * ease(1.0, 20.0, -ahead)),
                Kind::Online => 0.0,
                Kind::School => pace.max(5.0) * (1.0 - 0.35 * ease(0.4, 6.0, ahead) + 0.35 * ease(0.4, 6.0, -ahead)),
            };
            let old = snap(&f.r); let down = f.r.state == State::Down; if down { f.speed *= (-dt * 0.95).exp(); } else { f.speed += (want - f.speed).clamp(-9.0 * dt, 6.0 * dt); }
            f.s = (f.s + f.speed * dt).min(edge); if f.s < ys - 170.0 { f.s = ys - 170.0; }                            // never so far back that the snow under them is gone
            if kind == Kind::Takedown && f.out == 0.0 && f.s < ys - 34.0 { f.s = (ys + 62.0 + 9.0 * k as f64).min(edge); f.speed = you.v.len().max(12.0); f.d = q.lane; f.r.state = State::Ride; f.r.down = 0.0; f.r.ghost = 0.0; f.steady = f.cap; f.vy = 0.0; f.shoved = 0.0; f.r.p = v(w.course(f.s) + f.d, w.height(w.course(f.s) + f.d, -f.s), -f.s); f.seen = Seen::new(&f.r); }          // passed them: here come the next ones
            let row = w.row(f.s); let room = (row.w - 3.0).max(2.0); let mut to = (q.lane + q.weave * (f.s / (27.0 + 6.0 * k as f64) + k as f64 * 2.1).sin()).clamp(-room, room);
            if let Some(l) = w.slalom_line(f.s + 12.0) { to = l + 0.9 * (k as f64 - 2.0); } if matches!(kind, Kind::Takedown | Kind::School) && ahead.abs() < 9.0 { let mine = you.p.x - w.course(ys); to = mine + if f.d >= mine { 1.9 } else { -1.9 }; } else if q.mean > 0.7 && ahead.abs() < 4.0 && f.rest <= 0.0 { let mine = you.p.x - w.course(ys); to = mine + if f.d >= mine { 1.7 } else { -1.7 }; }
            if w.endless() { to = w.clear_of(f.s, to, 7.0 + f.speed * 0.8); }
            f.shoved *= (-dt * if down { 1.4 } else { 3.2 }).exp(); let was = f.d; let steer = if down { 0.0 } else { (to - f.d).clamp(-7.0 * dt, 7.0 * dt) * (1.0 - (f.shoved.abs() * 0.3).min(1.0)) }; f.d += steer + f.shoved * dt; let across = (f.d - was) / dt;
            if f.d.abs() > row.w + 4.5 && !down && f.done == 0.0 { f.d = f.d.clamp(-row.w - 4.5, row.w + 4.5); wear(f, 2.0); }                       // shoved right off the piste
            let x = w.course(f.s) + f.d; let ground = w.height(x, -f.s); let p = f.r.p;
            f.vy -= 12.6 * dt; let mut y = p.y + f.vy * dt; let floor = ground + if down { 0.20 * ease(1.9, 1.5, f.r.down) } else { 0.0 }; if y <= floor + 0.02 { f.vy = ((floor - p.y) / dt).clamp(-24.0, 8.0); y = floor; }                       // lying down, the middle of you is off the snow
            let np = v(x, y, -f.s); let flying = y - ground > 0.3; f.r.v = if f.speed > 0.1 { (np - p) * (1.0 / dt) } else { V3::default() }; f.r.p = np;
            let n = if flying { UP } else { w.normal(x, -f.s) }; f.r.n = f.r.n.lerp(n, (dt * 8.0).min(1.0)).unit();
            if down {
                f.r.tip = f.r.tip * (-dt * 3.1).exp(); let l = f.r.tip.len(); if l > 1e-6 { f.r.q = (qa(f.r.tip * (1.0 / l), l * dt) * f.r.q).unit(); } f.r.crouch += (0.8 - f.r.crouch) * dt * 8.0; f.r.grab = 0.0; f.r.edge *= 0.98; f.r.down -= dt;
                if f.r.down <= 0.0 && f.out == 0.0 { f.r.state = State::Ride; f.r.ghost = 1.4; f.speed = f.speed.max(8.0); f.shoved = 0.0; f.steady = f.cap; }
            } else {
                let fwd = v((w.course(f.s + 2.0) - w.course(f.s - 2.0)) * 0.25 + (across - f.shoved * 0.8) / f.speed.max(6.0), 0.0, -1.0).unit(); let fwd = (fwd - f.r.n * fwd.dot(f.r.n)).unit(); let to_q = Q::basis(fwd.cross(f.r.n), fwd, f.r.n); f.r.q = if f.r.ghost > 0.9 { f.r.q.toward(to_q, (dt * 9.0).min(1.0)) } else { f.r.q.toward(to_q, (dt * 22.0).min(1.0)) };
                f.r.edge += ((across * 0.2 + (to - f.d) * 0.25).clamp(-1.0, 1.0) - f.r.edge) * (dt * 6.0).min(1.0);
                f.r.state = if flying { State::Air } else { State::Ride }; f.r.air = if flying { f.r.air + dt } else { 0.0 };
                f.r.grab = toward(f.r.grab, if f.r.air > 0.4 { 1.0 } else { 0.0 }, 5.0, dt); f.r.grab_name = if f.r.grab > 0.2 { 1 + (k % 4) as u8 } else { 0 };
                f.r.crouch = toward(f.r.crouch, if flying { 0.6 } else { 0.22 + f.r.edge.abs() * 0.3 + f.hurt * 0.8 + if (f.speed - q.top).abs() < 1.0 { 0.12 } else { 0.0 } }, 5.0, dt);
            }
            if f.done == 0.0 && f.s >= FINISH && !w.endless() { f.done = clock; }
            f.seen.see(w, &old, &f.r, 1.0, dt);
        }
    }
    /// The knockout clock
    fn count(&mut self, _w: &World, you: &mut Rider, ys: f64, dt: f64) {
        if self.kind != Kind::Knockout || self.lost || self.won { return; } self.fuse -= dt; if self.fuse > 0.0 { return; } self.fuse = 18.0;
        let last = self.foes.iter().enumerate().filter(|(_, f)| f.out == 0.0).map(|(k, f)| (k, f.s)).min_by(|a, b| a.1.total_cmp(&b.1)); let Some((k, s)) = last else { return; }; let p = you.p;
        if ys <= s { self.lost = true; you.events.push(Event { kind: ev::OUT, a: -1.0, b: self.left() as f64, c: 0.0, p }); return; }
        let f = &mut self.foes[k]; f.out = 0.01; f.shoved = sign(f.d) * 5.0; knock(f); f.r.down = 9.0; let left = self.left(); you.events.push(Event { kind: ev::OUT, a: k as f64, b: left as f64, c: 0.0, p }); if left == 1 { self.won = true; }
    }
    /// How many are still in it, you included
    pub fn left(&self) -> usize { 1 + self.foes.iter().filter(|f| f.out == 0.0).count() }
    /// Where you are in the race: 1 is in front. After you cross the line it stays put
    pub fn place(&self, s: f64) -> usize { 1 + self.foes.iter().filter(|f| f.out == 0.0 && if self.mine > 0.0 { f.done > 0.0 && f.done < self.mine } else { f.done > 0.0 || f.s > s }).count() }
    /// Metres to whoever leads, or if that is you, minus your lead
    pub fn gap(&self, s: f64) -> f64 { self.foes.iter().filter(|f| f.out == 0.0).map(|f| f.s).fold(f64::MIN, f64::max).max(-1e6) - s }
    /// Which of them is in front: the first one home, or whoever is furthest down
    pub fn first(&self) -> usize { let best = |k: &usize| { let f = &self.foes[*k]; if f.out > 0.0 { -1e9 } else if f.done > 0.0 { 1e6 - f.done } else { f.s } }; (0..self.foes.len()).max_by(|a, b| best(a).total_cmp(&best(b))).unwrap_or(0) }
    /// Metres to whoever is last, not counting you: below zero and you are the one in danger
    pub fn behind(&self, s: f64) -> f64 { s - self.foes.iter().filter(|f| f.out == 0.0).map(|f| f.s).fold(f64::MAX, f64::min).min(1e6) }
}
