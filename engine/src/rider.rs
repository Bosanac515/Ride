//! The rider: carving, jumping, spinning, grinding, falling, and what it is all worth. Runs 120 times a second whatever the screen does.
use crate::drift::Cut;
use crate::math::*;
use crate::rocks;
use crate::world::*;

pub const G: f64 = 9.8;
const AIR: f64 = 12.6;                                           // a bit heavier in the air: jumps feel snappy instead of floaty

#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(u8)]
pub enum State { Ride, Grind, Air, Down, Done, Perch }
#[derive(Clone, Copy, Default)]
pub struct Keys { pub x: f64, pub y: f64, pub jump: bool, pub grab: bool, pub skill: bool }
/// Things the screen and the speakers want to know about. Numbers, so they can cross over to the page cheaply
#[derive(Clone, Copy, Debug)]
pub struct Event { pub kind: u8, pub a: f64, pub b: f64, pub c: f64, pub p: V3 }
/// What the board under you is good at. 1 is the ordinary one
#[derive(Clone, Copy, Debug)]
pub struct Stats { pub speed: f64, pub grip: f64, pub float: f64, pub pop: f64, pub spin: f64 }
impl Default for Stats { fn default() -> Stats { Stats { speed: 1.0, grip: 1.0, float: 1.0, pop: 1.0, spin: 1.0 } } }
pub mod ev { pub const CARVE: u8 = 21; pub const TRICK: u8 = 1; pub const LAND: u8 = 2; pub const CRASH: u8 = 3; pub const AIR: u8 = 4; pub const RAIL: u8 = 5; pub const BOLT: u8 = 6; pub const STICKER: u8 = 7; pub const PAD: u8 = 8; pub const CLOSE: u8 = 9; pub const SNOWMAN: u8 = 10; pub const DONE: u8 = 11; pub const CAUGHT: u8 = 12; pub const TIME: u8 = 13; pub const POP: u8 = 14; pub const DROP: u8 = 15; pub const CRACK: u8 = 16; pub const SAFE: u8 = 17; pub const AIRBAG: u8 = 18; pub const JUMP: u8 = 19; pub const LOST: u8 = 20; pub const SHOW: u8 = 23; pub const SHOVE: u8 = 24; pub const DOWNED: u8 = 25; pub const HIT: u8 = 26; pub const OUT: u8 = 27; pub const MISS: u8 = 28; pub const BUMP: u8 = 29; pub const STEP: u8 = 30; pub const BUCKLE: u8 = 31; pub const SPRAY: u8 = 32; pub const RACK: u8 = 33; pub const ARRIVE: u8 = 34; pub const ROCK: u8 = 35; pub const BALL: u8 = 36; pub const SKILL: u8 = 22; }
/// What you have learned. Each is a bit in `Rider::skills`; the page says which are unlocked
pub mod skill { pub const SLASH: u32 = 0; pub const BUTTER: u32 = 1; pub const TWEAK: u32 = 2; pub const LAYBACK: u32 = 3; pub const BIGPOP: u32 = 4; pub const WING: u32 = 5; }
/// What you are riding, which decides how you stand on it: a snowboard, two skis, a monoski, a skwal, a snowscoot, something with a seat, a sit-ski, an airboard
pub mod family { pub const BOARD: u8 = 0; pub const SKIS: u8 = 1; pub const MONO: u8 = 2; pub const SKWAL: u8 = 3; pub const SCOOT: u8 = 4; pub const BIKE: u8 = 5; pub const SIT: u8 = 6; pub const AIRBOARD: u8 = 7; }

/// One trick, small enough to send as a number: half turns, flips, which way, which grab, which grind
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Trick { pub half: u8, pub turns: u8, pub front: bool, pub back: bool, pub switch: bool, pub grab: u8, pub grind: u8, pub plain: bool }
impl Trick { pub fn code(&self) -> f64 { (self.half.min(15) as u32 | (self.turns.min(7) as u32) << 4 | (self.front as u32) << 7 | (self.back as u32) << 8 | (self.switch as u32) << 9 | (self.grab as u32) << 10 | (self.grind as u32) << 13 | (self.plain as u32) << 16) as f64 } fn empty(&self) -> bool { self.half == 0 && self.turns == 0 && self.grab == 0 && self.grind == 0 && !self.plain } }

pub struct Rider {
    pub p: V3, pub v: V3, pub h: f64, pub sw: f64, pub state: State, pub q: Q, pub n: V3, pub edge: f64, pub lean: f64, pub crouch: f64, pub charge: f64, pub slide: f64, pub w: [f64; 2], pub spin: f64, pub flip: f64, pub air: f64, pub grab: f64, pub grab_name: u8, pub grab_time: f64, pub down: f64, pub ghost: f64, pub boost: f64,
    pub rail: Option<Rail>, last_rail: u32, pub u: f64, off: V3, pub turn: f64, pub grind: f64, across: f64, press: f64, grind_name: u8, from: f64, held: Option<(Trick, f64)>, pub tip: V3, finish: bool,
    pub flow: f64, pub burning: bool, pub score: f64, pub combo: u32, pub chain: f64, last: Trick, pub best: f64, pub best_trick: f64, pub time: f64, pub got: [bool; 8], pub events: Vec<Event>, pub tricks: u32, pub falls: u32, pub top: f64, pub big_air: f64,
    pub sink: f64, pub packed: f64, pub steep: f64, from_y: f64, pub big_drop: f64, pub fresh: f64, pub fell_y: f64, pub first: bool, pub longest_grind: f64, pub clean: u32, pub grabs: u8, pub flee: bool,
    pub kit: Stats, pub trench: f64, pub groom: f64, hold: f64, pub carving: f64,
    pub family: u8, pub style: u8, pub skills: u32, pub butter: f64, buttering: bool, pub slash: f64, slash_way: f64, cool: f64, pub layback: f64, laid: f64, pub tweak: f64, tweaked: f64, skill_was: bool, pub wing: bool, jump_was: bool, soared: f64, pub emote: u8, pub emote_t: f64, showed: bool, pub push: f64, pub push_t: f64,
    stones: Vec<Prop>, pub on_rock: bool, rock_n: V3, rocked: f64,                 // rocks close by, whether the board is on one, which way its face points, and when it last was
    pub fell: f64, pub rolled: f64, pub ball: f64, pub roll: f64, slow: f64, pub hurry: bool, pub buried: bool, pub popped: bool,      // a fall: how long ago, how far it has rolled, how big the snowball is, how far it has turned
}
/// How high a rock stands at a place, if the place is on it
fn rock_top(t: &Prop, x: f64, z: f64) -> Option<f64> {
    let (s, c) = t.yaw.sin_cos(); let (dx, dz) = (x - t.p.x, z - t.p.z); let (lx, lz) = ((c * dx - s * dz) / t.scale, (s * dx + c * dz) / t.scale); let at = |v: f64| (v + rocks::R) / (2.0 * rocks::R) * (rocks::N - 1) as f64; let (a, b) = (at(lx), at(lz)); if a < 0.0 || b < 0.0 || a >= (rocks::N - 1) as f64 || b >= (rocks::N - 1) as f64 { return None; }
    let (i, j) = (a as usize, b as usize); let (u, w) = (a - i as f64, b - j as f64); let g = &rocks::TOP[(t.kind - 10).min(2) as usize]; let h = |i: usize, j: usize| g[j * rocks::N + i] as f64 * 0.01; let q = [h(i, j), h(i + 1, j), h(i, j + 1), h(i + 1, j + 1)]; if q.iter().any(|v| *v < -5.0) { return None; } Some(t.p.y + t.scale * mix(mix(q[0], q[1], u), mix(q[2], q[3], u), w))
}
/// The top of the snow at a spot, or of the rock standing there
pub fn top_of(w: &World, x: f64, z: f64) -> f64 {
    let mut top = w.height(x, z); if w.mode != Mode::Peak { return top; } let (ci, cj) = crate::peak::Peak::cell_of(x, z);
    for (a, b) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] { if let Some(c) = w.peak.cells.get(&(ci + a, cj + b)) { for t in c.props.iter() { if (10..=12).contains(&t.kind) && t.r > 0.0 && (t.p.x - x).abs() < t.scale * 1.1 && (t.p.z - z).abs() < t.scale * 1.1 { if let Some(h) = rock_top(t, x, z) { top = top.max(h); } } } } } top
}
/// How long each emote lasts. 0 is not doing one
pub const EMOTES: [f64; 9] = [0.0, 2.6, 2.4, 2.8, 3.0, 5.2, 3.6, 2.6, 3.4];
pub fn heading(h: f64) -> V3 { v(h.sin(), 0.0, -h.cos()) }                      // 0 is straight downhill
fn near(a: V3, b: V3, t: V3, r: f64) -> bool { if (b.z - t.z).abs() > r + 1.0 { return false; } let _ = a; (b + UP * 0.9 - t).len() < r }

impl Rider {
    pub fn new(w: &World) -> Rider {
        let y = w.height(0.0, -2.0); let n = w.normal(0.0, -2.0); let f = (v(0.0, 0.0, -1.0) - n * -n.z).unit();
        Rider { p: v(0.0, y, -2.0), v: f * 9.0, h: 0.0, sw: 1.0, state: State::Ride, q: Q::basis(f.cross(n), f, n), n, edge: 0.0, lean: 0.0, crouch: 0.25, charge: 0.0, slide: 0.0, w: [0.0; 2], spin: 0.0, flip: 0.0, air: 0.0, grab: 0.0, grab_name: 0, grab_time: 0.0, down: 0.0, ghost: 0.0, boost: 0.0, rail: None, last_rail: 0, u: 0.0, off: V3::default(), turn: 0.0, grind: 0.0, across: 0.0, press: 0.0, grind_name: 0, from: 1.0, held: None, tip: V3::default(), finish: false, flow: 0.35, burning: false, score: 0.0, combo: 0, chain: 0.0, last: Trick::default(), best: 0.0, best_trick: 0.0, time: 0.0, got: [false; 8], events: vec![], tricks: 0, falls: 0, top: 0.0, big_air: 0.0, sink: 0.0, packed: 0.0, steep: 0.0, from_y: 0.0, big_drop: 0.0, fresh: 0.0, fell_y: 0.0, first: true, longest_grind: 0.0, clean: 0, grabs: 0, flee: false, kit: Stats::default(), trench: 0.0, groom: 0.0, hold: 0.0, carving: 0.0, family: 0, style: 0, skills: 0, butter: 0.0, buttering: false, slash: 0.0, slash_way: 1.0, cool: 0.0, layback: 0.0, laid: 0.0, tweak: 0.0, tweaked: 0.0, skill_was: false, wing: false, jump_was: false, soared: 0.0, emote: 0, emote_t: 0.0, showed: false, push: 0.0, push_t: 0.0, stones: vec![], on_rock: false, rock_n: UP, rocked: -9.0, fell: 0.0, rolled: 0.0, ball: 0.0, roll: 0.0, slow: 0.0, hurry: false, buried: false, popped: false }
    }
    /// Wave, dance and so on. In the air it is worth something, once a jump
    pub fn play(&mut self, id: u8) {
        if id == 0 || id as usize >= EMOTES.len() || !matches!(self.state, State::Ride | State::Air | State::Grind | State::Done) || self.grab > 0.0 { return; }
        self.emote = id; self.emote_t = 0.0; if self.state == State::Air && !self.showed && self.air < 9.0 && !self.first { self.showed = true; self.score += 120.0; self.flow = (self.flow + 0.10).min(1.0); self.say(ev::SHOW, id as f64, 120.0, 0.0); }
    }
    fn say(&mut self, kind: u8, a: f64, b: f64, c: f64) { let p = self.p; self.events.push(Event { kind, a, b, c, p }); }
    pub fn lift_off(&mut self) { self.from_y = self.p.y; self.state = State::Air; self.charge = 0.0; self.spin = 0.0; self.flip = 0.0; self.air = 0.0; self.w = [0.0; 2]; self.grab = 0.0; self.grab_name = 0; self.grab_time = 0.0; self.from = self.sw; self.burning = false; self.wing = false; self.showed = false; self.popped = false; self.drop_skills(); }
    fn drop_skills(&mut self) { if self.buttering { self.butter = wrap(self.butter); } self.buttering = false; self.slash = 0.0; self.layback = 0.0; self.laid = 0.0; self.tweak = 0.0; self.tweaked = 0.0; }
    pub fn can(&self, k: u32) -> bool { self.skills >> k & 1 == 1 }
    fn seated(&self) -> bool { self.family >= family::SCOOT }
    /// How far the board is turned away from where you are going, while it is being played with
    /// How what you ride meets the snow: which edge is down, how steeply it is tipped, where it points, and how far either side of the middle each part of it sits
    pub fn contact(&self) -> (Cut, V3, f64, usize) {
        use family::*; let q = qa(self.n, -self.yaw()) * self.q; let up = q.rot(v(0.0, 0.0, 1.0)); let flat = q.rot(UP).flat().unit(); let right = v(-flat.z, 0.0, flat.x); let t = (up - self.n * up.dot(self.n)).dot(right); let edge = ease(0.3, 1.2, self.edge.abs()); let free = self.yaw().abs() < 0.2;
        let (half, apart, long, feet) = match self.family { BOARD => (0.125, 0.0, 0.72, 1), SKIS => (0.048, 0.13, 0.80, 2), MONO => (0.125, 0.0, 0.84, 1), SKWAL => (0.062, 0.0, 0.88, 1), SCOOT => (0.095, 0.0, 0.70, 1), SIT => (0.066, 0.0, 0.74, 1), AIRBOARD => (0.30, 0.0, 0.60, 1), _ => (0.075, 0.0, 0.80, 1) };
        // a board bent into a clean turn follows its own nose round, so the whole edge runs through the same groove
        let go = self.v.flat(); let nose = if free && go.len() > 3.0 { let go = go.unit(); flat.lerp(go * sign(go.dot(flat)), edge * 0.94).unit() } else { flat }; let tan = if self.family == AIRBOARD { 0.0 } else { t.abs() / up.dot(self.n).max(0.3) };
        (Cut { half, tan, side: if t >= 0.0 { 1.0 } else { -1.0 }, deep: self.trench.max(0.045), long: mix(long, long * 0.72, edge), push: 0.45 + 0.55 * self.edge.abs().min(1.0) }, nose, apart, feet)
    }
    pub fn yaw(&self) -> f64 { self.butter + if self.slash > 0.0 { self.slash_way * (std::f64::consts::PI * (self.slash / 0.55).min(1.0)).sin() * 1.25 } else { 0.0 } }
    pub fn slash_way_out(&self) -> f64 { self.slash_way }
    fn won(&mut self, which: u32, points: f64, extra: f64) { let won = (points / 10.0).round() * 10.0; self.score += won; self.flow = (self.flow + 0.06).min(1.0); self.say(ev::SKILL, which as f64, won, extra); }
    /// The things the skill button does on the snow. Turning is used up while you are buttering
    fn snow_skills(&mut self, mut keys: Keys, sp: f64, dt: f64) -> Keys {
        let pressed = keys.skill && !self.skill_was; self.cool = (self.cool - dt).max(0.0);
        if pressed && keys.y < -0.4 && self.can(skill::SLASH) && self.cool == 0.0 && sp > 8.0 { self.slash = 1e-3; self.slash_way = sign(if keys.x != 0.0 { keys.x } else { self.edge + 1e-3 }); self.cool = 1.3; self.buttering = false; self.won(skill::SLASH, sp * 7.0, sp); self.v = self.v * 0.9; }
        if self.slash > 0.0 { self.slash += dt; if self.slash >= 0.55 { self.slash = 0.0; } keys.y = keys.y.max(0.0); }
        let lay = keys.skill && self.can(skill::LAYBACK) && !self.buttering && !self.seated() && self.edge.abs() > 0.75 && sp > 10.0 && keys.x * self.edge > 0.0;
        self.layback = toward(self.layback, if lay { 1.0 } else { 0.0 }, 6.0, dt); if lay { self.laid += dt; self.score += sp * dt * 3.0; } else if self.laid > 0.0 { let t = self.laid; self.laid = 0.0; if t > 0.6 { self.won(skill::LAYBACK, t * 220.0, t); } }
        if keys.skill && keys.x != 0.0 && self.can(skill::BUTTER) && self.family <= family::SKWAL && !lay && self.laid == 0.0 && self.slash == 0.0 && sp > 3.0 && (self.buttering || self.edge.abs() < 0.8) { if !self.buttering { self.buttering = true; self.butter = 0.0; } }
        if self.buttering { if keys.skill { self.butter += keys.x * 7.5 * dt; keys.x = 0.0; } else { self.settle_butter(); } } else { self.butter *= (-dt * 14.0).exp(); }
        keys
    }
    /// Let go of a butter: the board comes round to the nearest half turn, and counts it
    fn settle_butter(&mut self) {
        let halves = (self.butter / std::f64::consts::PI).round(); self.buttering = false; if halves == 0.0 { return; }
        self.won(skill::BUTTER, halves.abs() * 130.0, halves.abs() * 180.0); if halves.abs() as i64 % 2 == 1 { self.sw = -self.sw; } self.butter -= halves * std::f64::consts::PI;
    }
    pub fn big(&self) -> bool { self.v.y > 3.0 || self.flip != 0.0 }
    pub fn times(&self) -> f64 { (1.0 + 0.5 * self.combo.saturating_sub(1) as f64).min(5.0) }

    pub fn step(&mut self, w: &mut World, keys: Keys, dt: f64) {
        if self.push != 0.0 { self.push_t += dt; if self.push_t > 0.5 || self.state == State::Down { self.push = 0.0; } }
        if self.emote > 0 { self.emote_t += dt; if self.emote_t > EMOTES[self.emote as usize] || self.state == State::Down || self.grab > 0.0 { self.emote = 0; } }
        if self.state == State::Done { return; } if self.state == State::Perch { if keys.jump { self.lift_off(); self.v = v(0.0, 1.2, -3.2); self.say(ev::JUMP, 0.0, 0.0, 0.0); } return; } self.time += dt; self.boost = (self.boost - dt).max(0.0); self.ghost = (self.ghost - dt).max(0.0); let was = self.p; if self.combo > 0 && self.state == State::Ride { self.chain -= dt / 7.0; if self.chain <= 0.0 { self.combo = 0; } }
        if w.mode == Mode::Peak { self.look_for_rocks(w); }
        match self.state { State::Ride if w.mode == Mode::Peak => self.surf(w, keys, dt), State::Ride => self.ride(w, keys, dt), State::Grind => self.slide_rail(keys, dt), State::Air => { if self.fly(w, keys, dt) { return; } } _ => self.tumble(w, keys, dt) }
        self.top = self.top.max(self.v.len());
        if matches!(self.state, State::Ride | State::Air) { self.catch_rail(w); }
        for i in 0..w.bolts.len() { let b = w.bolts[i]; if !b.got && near(was, self.p, b.p, 2.6) { w.bolts[i].got = true; self.boost = self.boost.max(1.0); self.flow = (self.flow + 0.10).min(1.0); self.score += 50.0; self.events.push(Event { kind: ev::BOLT, a: 0.0, b: 0.0, c: 0.0, p: b.p }); } }
        for i in 0..w.stickers.len() { let t = w.stickers[i].1; if !self.got[i] && near(was, self.p, t, 4.0) { self.got[i] = true; self.score += 500.0; self.flow = 1.0; let n = self.got.iter().filter(|g| **g).count() as f64; self.events.push(Event { kind: ev::STICKER, a: i as f64, b: n, c: 0.0, p: t }); } }
        if matches!(self.state, State::Ride | State::Air) { self.bump(w); } self.skill_was = keys.skill; self.jump_was = keys.jump;
    }

    /// Hold a turn at speed and the board goes further over, until only the edge is left in the snow
    fn lean_for(&mut self, keys: Keys, sp: f64, from: f64, dt: f64) -> f64 {
        let held = keys.x != 0.0 && keys.y > -0.4 && sp > 9.0 && self.edge * keys.x > 0.45; self.hold = if held { self.hold + dt } else { (self.hold - dt * 4.0).max(0.0) };
        keys.x * (sp / from).clamp(0.42, 1.0) * (1.0 + 0.42 * ease(0.12, 0.85, self.hold) + 0.20 * self.layback)
    }
    /// The snow pushes back: the faster the ride, the longer it takes to roll the board onto its edge. How much of the spring is left, and of its damping
    fn heft(sp: f64) -> (f64, f64) { let k = mix(0.88, 0.60, ease(10.0, 34.0, sp)); (k, k.sqrt()) }
    fn carved(&mut self, sp: f64, dt: f64) {
        if self.edge.abs() > 1.08 && sp > 10.0 && self.state == State::Ride { self.carving += dt; self.flow = (self.flow + dt * 0.045 * self.edge.abs()).min(1.0); self.score += sp * dt * 2.2; }
        else if self.carving > 0.0 { let t = self.carving; self.carving = 0.0; if t > 0.55 { let won = (t * 90.0 / 10.0).round() * 10.0; self.score += won; self.say(ev::CARVE, t, won, 0.0); } }
    }

    fn ride(&mut self, w: &World, keys: Keys, dt: f64) {
        let sp = self.v.len(); let n = w.normal(self.p.x, self.p.z); let s = -self.p.z; let row = w.row(s); let d = self.p.x - row.x; if keys.jump { self.charge = (self.charge + dt / 0.4).min(1.0); }
        let keys = self.snow_skills(keys, sp, dt); self.burning = keys.grab && self.flow > 0.0 && keys.y > -0.5; if self.burning { self.flow = (self.flow - dt * 0.30).max(0.0); self.boost = self.boost.max(0.12); }                       // hold grab on the snow: spend what tricks earned
        let want = self.lean_for(keys, sp, 9.0, dt); let (hk, hd) = Self::heft(sp); self.lean += ((want - self.edge) * 150.0 * hk - self.lean * 24.0 * hd) * dt; self.edge += self.lean * dt; let kit = self.kit; self.groom = 1.0;                                  // the lean eases in and out like a real one
        self.h += (self.edge.clamp(-1.0, 1.0) + (self.edge - self.edge.clamp(-1.0, 1.0)) * 0.45) * mix(2.45, 1.18, (sp / 34.0).clamp(0.0, 1.0)) * mix(1.0, kit.grip, 0.5) * dt; if keys.x == 0.0 { self.h += wrap(-self.h) * 0.5 * dt * (8.0 / (sp + 1.0)).clamp(0.0, 1.0); }
        let hv = heading(self.h); let f = (hv - n * hv.dot(n)).unit(); let side = f.cross(n); let tuck = keys.y.max(0.0); let brake = (-keys.y).max(0.0); let off = (d.abs() - row.w).max(0.0); let end = if w.endless() { 0.0 } else { ease(END - 25.0, END + 15.0, s) };
        let quick = if w.mode == Mode::Endless { 24.0 + 7.0 * (s / 6000.0).min(1.0) } else { 24.0 };
        let (vf, vs) = (self.v.dot(f), self.v.dot(side)); let quick = quick * kit.speed; let push = if end > 0.0 { 0.0 } else { (1.0 - vf / quick).max(0.0) * 9.0 * (1.0 - brake) + if self.boost > 0.0 { 15.0 * ((quick + 15.0 - vf) / 9.0).clamp(0.0, 1.0) } else { 0.0 } };
        self.v = self.v + (v(0.0, -G, 0.0) + f * (push - sign(vf) * (0.15 + mix(0.0050, 0.0034, tuck) * vf * vf + brake * 8.0 + off * 0.05 + end * 11.0))) * dt;
        let before = self.v.len(); self.v = self.v - side * (vs * k(mix(8.0 * kit.grip, 3.0, brake), dt)); if brake == 0.0 { let l = self.v.len().max(1e-9); self.v = self.v * mix(1.0, before / l, 0.85); }                       // carving turns speed, it doesn't eat it
        self.slide = mix(self.slide, (vs.abs() / 7.0 + brake * 0.7 + self.edge.abs() * sp / 72.0).clamp(0.0, 1.0), k(8.0, dt));
        for r in w.rails.iter() { if s > r.s - 24.0 && s < r.s && r.a.z != 0.0 { let x = r.top(0.0).x - self.p.x; if x.abs() < if w.school { 4.6 } else { 2.2 } { let way = r.way(0.0); self.v.x += (x * 9.0 - (self.v.x - self.v.z * -(way.x / -way.z)) * 3.0) * dt * (1.0 - keys.x.abs()); } } }                        // lining up with a rail gets a little help
        self.p = self.p + self.v * dt; let y = w.height(self.p.x, self.p.z); let m = w.normal(self.p.x, self.p.z); let out = self.v.dot(m); let mut up = false;
        if !keys.jump && self.charge > 0.0 { let c = self.charge; let big = self.big_pop(keys); self.v = self.v + (m + UP).unit() * (3.0 + 2.4 * c) * self.kit.pop * big; self.p.y = self.p.y.max(y) + 0.02; up = true; self.say(ev::POP, c, 0.0, 0.0); }
        else if self.p.y <= y { self.p.y = y; if out < 0.0 { self.v = self.v - m * out; } }
        else if out > 1.2 { up = true; if self.charge > 0.0 { let c = self.charge; self.v = self.v + m * (1.4 + 2.0 * c); self.say(ev::POP, c, 0.0, 0.0); } }                       // held jump all the way off the lip: that counts as a pop
        else { self.p.y = y; }
        self.n = (self.n + (m - self.n) * k(13.0, dt)).unit(); let hv = heading(self.h); let fw = (hv - self.n * hv.dot(self.n)).unit(); let r = fw.cross(self.n); let roll = self.edge * 0.74 * (sp / 13.0).clamp(0.3, 1.0); let u = self.n * roll.cos() + r * roll.sin(); let nose = fw * self.sw; self.trench = mix(self.trench, 0.02 + 0.05 * ease(0.2, 1.3, self.edge.abs()), k(10.0, dt));
        self.q = self.q.toward(Q::basis(nose.cross(u), nose, u), k(18.0, dt)); self.carved(sp, dt); self.crouch += ((0.2 + self.charge * 0.55 + tuck * 0.45 + self.edge.abs() * 0.34 + brake * 0.2 + if self.boost > 0.0 { 0.15 } else { 0.0 }).clamp(0.0, 1.0) - self.crouch) * k(8.0, dt);
        for p in w.pads.iter() { if s > p.s && s < p.s + 6.0 && (d - p.d).abs() < 2.0 { if self.boost < 1.3 { let q = self.p; self.events.push(Event { kind: ev::PAD, a: 0.0, b: 0.0, c: 0.0, p: q }); } self.boost = 1.6; } }
        if up { self.lift_off(); self.last_rail = 0; self.say(ev::AIR, 0.0, 0.0, 0.0); } if !w.endless() { if s > END - 30.0 { self.finish = true; } if self.finish && self.v.len() < 0.8 { self.state = State::Done; self.say(ev::DONE, 0.0, 0.0, 0.0); } }
    }

    /// Riding deep snow. Gravity does the work: the steeper the faster, the deeper the slower, and turning costs speed
    /// The rocks within reach. You can ride up most of them and off the top
    fn look_for_rocks(&mut self, w: &World) {
        self.stones.clear(); let (ci, cj) = crate::peak::Peak::cell_of(self.p.x, self.p.z); for (a, b) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] { let Some(c) = w.peak.cells.get(&(ci + a, cj + b)) else { continue }; for t in c.props.iter() { if (10..=12).contains(&t.kind) && t.r > 0.0 && (t.p.x - self.p.x).abs() < t.scale * 1.1 + 1.5 && (t.p.z - self.p.z).abs() < t.scale * 1.1 + 1.5 { self.stones.push(*t); } } }
    }
    fn under(&self, w: &World, x: f64, z: f64) -> (f64, bool) { let y = w.height(x, z); let mut top = y; for t in &self.stones { if let Some(h) = rock_top(t, x, z) { top = top.max(h); } } (top, top > y + 0.015) }
    /// What a board lying along `dir` rests on here: a board is stiff, so it bridges whatever is under its middle. Says nothing when there is only snow
    fn plank(&self, w: &World, p: V3, dir: V3) -> Option<(f64, V3)> {
        if self.stones.is_empty() { return None; } let d = dir.flat().unit() * 0.62; let (a, b, c) = (self.under(w, p.x + d.x, p.z + d.z), self.under(w, p.x - d.x, p.z - d.z), self.under(w, p.x, p.z)); if !(a.1 || b.1 || c.1) { return None; }
        let y = c.0.max((a.0 + b.0) * 0.5); let t = (d * 2.0 + UP * (a.0 - b.0)).unit(); let right = v(-d.z, 0.0, d.x).unit(); Some((y, right.cross(t).unit()))
    }
    fn surf(&mut self, w: &World, keys: Keys, dt: f64) {
        let pk = &w.peak; let sp = self.v.len(); let keys = self.snow_skills(keys, sp, dt); let n = if self.on_rock { self.rock_n } else { pk.normal(self.p.x, self.p.z, 0.8) }; if keys.jump { self.charge = (self.charge + dt / 0.4).min(1.0); } self.steep = n.y.clamp(-1.0, 1.0).acos(); self.burning = false;
        let kit = self.kit; let groom = pk.groom(self.p.x, self.p.z); self.groom = groom; let deep = pk.depth(self.p.x, self.p.z) * (1.0 - 0.65 * self.packed); let float = (sp / 14.0).clamp(0.0, 1.0).powf(1.25) * kit.float.min(1.3); let want = deep * (0.96 - 0.50 * float.min(1.0)) * (2.0 - kit.float).clamp(0.6, 1.4) + self.edge.abs() * deep * 0.16; self.sink = toward(self.sink, want, 5.5, dt);                      // speed lifts the board out of the snow
        let want = self.lean_for(keys, sp, 7.0, dt); let (hk, hd) = Self::heft(sp); self.lean += ((want - self.edge) * mix(105.0, 140.0, groom) * hk - self.lean * mix(20.0, 23.0, groom) * hd) * dt; self.edge += self.lean * dt; self.h += (self.edge.clamp(-1.0, 1.0) + (self.edge - self.edge.clamp(-1.0, 1.0)) * 0.45) * mix(mix(2.30, 2.45, groom), mix(0.98, 1.18, groom), (sp / 32.0).clamp(0.0, 1.0)) * mix(1.0, kit.grip, 0.5) * dt; let fall = n.x.atan2(-n.z); let lazy = wrap(fall - self.h); if keys.x == 0.0 && self.steep > 0.12 { self.h += lazy * 0.28 * dt; }
        self.h = wrap(self.h); let hv = heading(self.h); let f = (hv - n * hv.dot(n)).unit(); let side = f.cross(n); let (tuck, brake) = (keys.y.max(0.0), (-keys.y).max(0.0)); let (vf, vs) = (self.v.dot(f), self.v.dot(side)); let home = (self.p.x - pk.home.x).hypot(self.p.z - pk.home.z); let end = if home < 24.0 { 1.0 } else { 0.0 };
        let skate = (1.0 - vf / 6.5).max(0.0) * (1.6 + 3.4 * tuck) * (1.0 - brake) * (1.0 - end); let slow = 0.10 + mix(0.0042, 0.0029, tuck) / (kit.speed * kit.speed) * vf * vf + self.sink * (0.9 + 0.058 * vf.abs()) + brake * 6.5 + end * 9.0; self.v = self.v + (v(0.0, -G, 0.0) + f * (skate - sign(vf) * slow)) * dt;
        let before = self.v.len(); self.v = self.v - side * (vs * k(mix(mix(5.2, 8.6, groom) * kit.grip, 2.0, brake), dt)); if brake == 0.0 { let l = self.v.len().max(1e-9); self.v = self.v * mix(1.0, before / l, mix(0.62, 0.86, groom)); }
        self.slide = mix(self.slide, (vs.abs() / 5.0 + brake * 0.7 + self.edge.abs() * sp / mix(34.0, 68.0, groom)).clamp(0.0, 1.0), k(8.0, dt)); if self.packed < 0.25 && self.sink > 0.05 { self.fresh += sp * dt; self.score += sp * dt * (0.45 + self.slide * 1.3); }                       // untouched snow is what it's all about
        let old = self.p; self.p = self.p + self.v * dt; let _ = old; let (y, m) = match self.plank(w, self.p, self.v) {
            Some((y, m)) => { let bite = -self.v.dot(m) / self.v.len().max(1e-6); if self.p.y < y + 0.04 {
                if !self.on_rock { self.on_rock = true; let hard = bite * self.v.len(); if self.time - self.rocked > 0.6 { self.say(ev::ROCK, hard, 0.0, 0.0); } if bite > 0.80 && hard > 9.0 && self.ghost <= 0.0 { self.v = self.v * 0.25 + m * 2.5; self.p.y = self.p.y.max(y); self.fall(); return; } }                       // straight into a wall of it: that one hurts
                self.rocked = self.time; self.sink = 0.0; self.trench = 0.0; } self.rock_n = m; (y, m) }
            None => { self.on_rock = false; (pk.height(self.p.x, self.p.z), pk.normal(self.p.x, self.p.z, 0.8)) }
        }; let out = self.v.dot(m); let mut up = false;
        if !keys.jump && self.charge > 0.0 { let c = self.charge; let big = self.big_pop(keys); self.v = self.v + (m + UP).unit() * (2.8 + 2.6 * c) * self.kit.pop * big; self.p.y = self.p.y.max(y) + 0.02; up = true; self.say(ev::POP, c, 0.0, 0.0); } else if self.p.y <= y { self.p.y = y; if out < 0.0 { self.v = self.v - m * out; } } else if out > 2.1 { up = true; if self.charge > 0.0 { let c = self.charge; self.v = self.v + m * (1.4 + 2.0 * c); self.say(ev::POP, c, 0.0, 0.0); } } else { self.p.y = y; if out > 0.0 { self.v = self.v - m * out * k(9.0, dt); } }
        self.n = (self.n + (m - self.n) * k(9.0, dt)).unit(); let hv = heading(self.h); let fw = (hv - self.n * hv.dot(self.n)).unit(); let r = fw.cross(self.n); let roll = self.edge * 0.74 * (sp / 11.0).clamp(0.3, 1.0); let cut = ease(0.15, 1.3, self.edge.abs()); let edge = ease(0.3, 1.2, self.edge.abs()); let _ = cut; self.trench = mix(self.trench, mix(self.sink * 1.3 + 0.03, (self.sink * 0.8 - 0.04).max(0.0) + mix(0.15, 0.105, groom), edge), k(12.0, dt));                       // flat, the whole base packs the snow; on edge, only the edge bites
         self.carved(sp, dt); let u = self.n * roll.cos() + r * roll.sin(); let nose = (fw * self.sw + self.n * 0.10 * (1.0 - float * 0.6)).unit(); let u = (u - nose * u.dot(nose)).unit();
        self.q = self.q.toward(Q::basis(nose.cross(u), nose, u), k(14.0, dt)); self.crouch += ((0.28 + self.charge * 0.5 + tuck * 0.4 + self.edge.abs() * 0.34 + brake * 0.2).clamp(0.0, 1.0) - self.crouch) * k(7.0, dt);
        if self.v.y > 9.5 { let v0 = self.v.len(); self.v.y = 9.5; let _ = v0; } if up { if self.time - self.rocked < 0.25 && sp > 6.0 { self.rocked = -9.0; self.score += 80.0; self.flow = (self.flow + 0.06).min(1.0); self.say(ev::ROCK, 0.0, 80.0, 0.0); } self.on_rock = false; self.lift_off(); self.last_rail = 0; self.say(ev::AIR, 0.0, 0.0, 0.0); } let s = -self.p.z; if (end > 0.0 || s > crate::peak::FOOT - 40.0) && self.v.len() < 1.0 || s > crate::peak::FOOT + 160.0 { self.state = State::Done; self.say(ev::DONE, home, 0.0, 0.0); }
    }

    fn big_pop(&mut self, keys: Keys) -> f64 { if keys.skill && self.can(skill::BIGPOP) && self.charge > 0.8 { self.won(skill::BIGPOP, 120.0, 0.0); 1.28 } else { 1.0 } }

    fn slide_rail(&mut self, keys: Keys, dt: f64) {
        let Some(rail) = self.rail else { self.state = State::Air; return }; let way = rail.way(self.u); let sp = (self.v.dot(way) + (-G * way.y - 0.5 + if self.boost > 0.0 { 8.0 } else { 0.0 }) * dt).clamp(5.0, 40.0); self.u += sp * dt * way.x.hypot(way.z) / rail.l; self.off = self.off * (-dt * 14.0).exp(); self.p = rail.top(self.u) + self.off; self.v = way * sp;
        self.turn += (keys.x * 1.5 - self.turn) * k(8.0, dt); self.press += (keys.y * 0.2 - self.press) * k(8.0, dt); self.grind += dt; self.longest_grind = self.longest_grind.max(self.grind); if self.turn.abs() > 0.8 { self.across += dt; } if keys.jump { self.charge = (self.charge + dt / 0.3).min(1.0); } self.edge *= (-dt * 6.0).exp(); self.lean = 0.0; self.slide = 0.0;
        let level = way.flat().unit(); let right = v(-level.z, 0.0, level.x); let u = right.cross(way).unit(); let nose0 = way * self.turn.cos() + right * self.turn.sin(); let nose = qa(right, -self.press * self.turn.cos()).rot(nose0 * self.sw); let up = (u - nose * u.dot(nose)).unit();
        self.q = self.q.toward(Q::basis(nose.cross(up), nose, up), k(16.0, dt)); self.n = u; self.crouch += (0.45 + self.charge * 0.4 - self.crouch) * k(8.0, dt); let pop = !keys.jump && self.charge > 0.0;
        if self.u >= 1.0 || pop { self.grind_name = if self.across > self.grind * 0.4 { 2 } else if self.press.abs() > 0.1 { if self.press > 0.0 { 3 } else { 4 } } else { 1 }; let c = self.charge; self.lift_off(); self.v.y += if pop { (3.4 + 2.0 * c) * self.kit.pop } else { 1.2 }; self.last_rail = rail.id; self.rail = None; if pop { self.say(ev::POP, c, 0.0, 0.0); } }
    }

    /// The wingsuit: a long fast glide. Steer with left and right, push forward to dive for speed, pull back to float
    fn soar(&mut self, w: &World, keys: Keys, dt: f64) {
        self.air += dt; let h = self.v.x.atan2(-self.v.z) + keys.x * 1.15 * dt;
        let (fast, sink) = if keys.y > 0.2 { (45.0, 25.0) } else if keys.y < -0.2 { (22.0, 6.0) } else { (32.0, 12.5) };
        // left alone, the suit settles towards the mountain: skim it, or pull back to stay high
        let over = self.p.y - w.height(self.p.x, self.p.z); let sink = sink + if keys.y < -0.2 { 0.0 } else { ((over - 22.0) * 0.16).clamp(0.0, 9.0) };
        let sp = self.v.flat().len(); let sp = sp + (fast - sp) * k(0.9, dt); let vy = self.v.y + (-sink - self.v.y) * k(2.0, dt);
        let f = heading(h); self.v = f * sp + v(0.0, vy, 0.0); self.p = self.p + self.v * dt; self.h = h;
        let y = w.height(self.p.x, self.p.z); if self.p.y < y { self.p.y = y; } let gap = self.p.y - y;
        self.edge = toward(self.edge, keys.x * 0.75, 4.0, dt); let right = v(-f.z, 0.0, f.x); let tip = 1.22 + keys.y * 0.16;                  // lying forward into the wind, banked into turns
        let to = qa(f, self.edge * 0.6) * qa(right, -tip) * Q::basis(f.cross(UP), f, UP); self.q = self.q.toward(to, k(6.0, dt));
        self.w = [0.0; 2]; self.grab = 0.0; self.tweak = 0.0; self.lean = 0.0; self.slide = 0.0; self.n = UP; self.crouch = toward(self.crouch, 0.1, 6.0, dt); self.soared += sp * dt;
        if gap < 12.0 { self.score += sp * dt * 1.2; self.flow = (self.flow + dt * 0.10).min(1.0); }                                             // skimming the mountain pays
        if gap < 3.2 || keys.jump && !self.jump_was && self.air > 0.6 {                                                                           // fold it away, and come down on your feet
            self.wing = false; self.v.y = self.v.y.max(-5.0); self.first = true; self.air = 0.0;
            if self.soared > 20.0 { let far = self.soared; self.won(skill::WING, far * 1.5, far); }
        }
    }

    fn fly(&mut self, w: &World, keys: Keys, dt: f64) -> bool {
        if !self.wing && keys.jump && !self.jump_was && self.air > 0.25 && self.can(skill::WING) && !self.seated() && self.p.y - w.height(self.p.x, self.p.z) > 3.5 { self.wing = true; self.soared = 0.0; self.from_y = self.p.y; self.say(ev::JUMP, 0.0, 0.0, 0.0); }
        if self.wing { self.soar(w, keys, dt); return false; }
        self.air += dt; let live = ease(0.10, 0.30, self.air); let (kx, ky) = (keys.x * live, keys.y * live); self.v.y -= AIR * dt;
        if w.mode != Mode::Peak { let s = -self.p.z; let a = 34.0; let d = self.p.x - w.course(s); let go = (w.course(s + a) + d.clamp(-9.0, 9.0) - self.p.x).atan2(a); let now = self.v.x.atan2(-self.v.z); let (q, c) = wrap(go - now).clamp(-0.4 * dt, 0.4 * dt).sin_cos(); self.v = v(self.v.x * c - self.v.z * q, self.v.y, self.v.z * c + self.v.x * q); }      // big jumps bend with the trail
        self.p = self.p + self.v * dt; let t = self.v.flat().unit(); let rock = if w.mode == Mode::Peak && !self.first { self.plank(w, self.p, t) } else { None }; let y = rock.map_or_else(|| w.height(self.p.x, self.p.z), |r| r.0); let right = v(-t.z, 0.0, t.x); let gap = self.p.y - y;
        self.hold = 0.0; self.carving = 0.0; self.w[0] += (kx * 8.8 * self.kit.spin - self.w[0]) * k(if kx != 0.0 { 7.0 } else { 3.6 }, dt); self.w[1] += (ky * 7.1 * self.kit.spin - self.w[1]) * k(if ky != 0.0 { 7.0 } else { 4.4 }, dt);
        self.q = (qa(right, -self.w[1] * dt) * self.q * qa(v(0.0, 0.0, 1.0), -self.w[0] * dt)).unit(); self.spin += self.w[0] * dt; self.flip += self.w[1] * dt;
        if keys.grab && self.air > 0.12 { if self.grab_name == 0 { self.grab_name = if keys.y < -0.4 { 2 } else if keys.x < -0.4 { 3 } else if keys.x > 0.4 { 4 } else { 1 }; } self.grab = (self.grab + dt / 0.2).min(1.0); if self.grab == 1.0 { self.grab_time += dt; } } else { self.grab = (self.grab - dt / 0.22).max(0.0); }
        if keys.skill && self.grab > 0.6 && self.can(skill::TWEAK) && self.family <= family::SKWAL { self.tweak = toward(self.tweak, 1.0, 9.0, dt); self.tweaked += dt; } else { self.tweak = toward(self.tweak, 0.0, 9.0, dt); }
        self.crouch += (if keys.grab { 1.0 } else { 0.5 } - self.crouch) * k(7.0, dt); self.edge *= (-dt * 4.0).exp(); self.lean = 0.0; self.slide = 0.0;
        let n = rock.map_or_else(|| w.normal(self.p.x, self.p.z), |r| r.1); let fall = if self.v.y < 0.0 { gap / (-self.v.dot(n)).max(1.0) } else { 9.0 };                                              // hands off near the ground: help line the board up
        let nose = self.q.rot(UP); let sg = if nose.dot(t) < 0.0 { -1.0 } else { 1.0 }; let f = (t - n * t.dot(n)).unit(); let sg = if self.seated() { 1.0 } else { sg }; let help = if kx != 0.0 || ky != 0.0 { 0.35 } else { 1.0 } * (1.0 - ease(0.10, 0.75, fall)); if help > 0.0 { let q = f * sg; self.q = self.q.toward(Q::basis(q.cross(n), q, n), k(9.5 * help, dt)); }
        if gap > 0.0 { return false; }
        let up = self.q.rot(v(0.0, 0.0, 1.0)).dot(n); let line = self.q.rot(UP).dot(f); let line = if self.seated() { line } else { line.abs() }; self.p.y = y; let hit = -self.v.dot(n);
        if w.mode == Mode::Peak {                                                          // deep snow forgives a lot, hard snow doesn't
            let drop = self.from_y - y; let soft = 13.5 + 11.0 * w.peak.depth(self.p.x, self.p.z); if hit > soft && !self.first { self.fall(); return true; } let first = self.first; self.first = false; self.sink = (self.sink + hit * 0.035).min(0.8); self.v = self.v * (1.0 - 0.22 * ease(0.45, 1.0, hit / soft));
            if drop > 7.0 && self.air > 0.7 && !first && !self.popped { self.big_drop = self.big_drop.max(drop); let won = (drop * 45.0 / 10.0).round() * 10.0; self.score += won; self.say(ev::DROP, drop, won, 0.0); }
        }
        if self.air > 0.35 && (up < 0.35 || line < 0.38 && self.v.len() > 9.0) { self.fall(); return true; }
        self.v = self.v + n * hit; let fast = self.v.len(); if fast > 38.0 { self.v = self.v * ((38.0 + (fast - 38.0) * 0.4) / fast); } self.sw = sg; if self.air > 0.35 { self.h = t.x.atan2(-t.z); } self.state = State::Ride; self.n = (n * 0.5 + self.q.rot(v(0.0, 0.0, 1.0)) * 0.5).unit(); self.charge = 0.0; self.w = [0.0; 2]; self.big_air = self.big_air.max(self.air); if self.seated() { self.sw = 1.0; } if self.tweaked > 0.2 { let t = self.tweaked.min(1.4); self.won(skill::TWEAK, t * 320.0, t); } self.tweak = 0.0; self.tweaked = 0.0; let clean = up > 0.94 && line > 0.965; let air = self.air; self.say(ev::LAND, hit, air, clean as u8 as f64); self.bank(clean); self.last_rail = 0; false
    }

    /// Off your feet. First you go head over heels; then, if the hill is long enough, the snow sticks and you are the middle of a growing snowball. It ends when it stops, when it hits something, or when you press Jump
    fn tumble(&mut self, w: &World, keys: Keys, dt: f64) {
        let open = w.mode == Mode::Peak; self.down -= dt; self.fell += dt; let sp = self.v.len(); let n = w.normal(self.p.x, self.p.z); let old = self.p;
        if self.buried { self.v = self.v * (-dt * if open { 0.75 } else { 1.1 }).exp(); self.v.y -= G * dt; self.p = self.p + self.v * dt; let y = w.height(self.p.x, self.p.z); if self.p.y < y { self.p.y = y; let o = self.v.dot(n); if o < 0.0 { self.v = self.v - n * (o * 1.2); } } self.n = n; self.tip = self.tip * (-dt * 1.3).exp(); let l = self.tip.len(); if l > 1e-6 { self.q = (qa(self.tip * (1.0 / l), l * dt) * self.q).unit(); } self.crouch += (0.8 - self.crouch) * dt * 8.0; return; }
        self.v.y -= G * dt; self.p = self.p + self.v * dt; let y = self.under(w, self.p.x, self.p.z).0; let touch = self.p.y < y + 0.02;
        if self.p.y < y { self.p.y = y; let o = self.v.dot(n); if o < 0.0 { self.v = self.v - n * (o * if o < -5.0 { 1.22 } else { 1.0 }); } }
        if touch { let along = self.v.len(); let drag = 0.5 + 0.013 * along * along + if self.fell < 0.7 { 0.22 * along } else { 0.0 }; if along > 1e-6 { self.v = self.v * (1.0 - (drag * dt / along).min(1.0)); } self.rolled += (self.p - old).len(); }
        // the ball: nothing for the first few metres, then it packs on
        let want = if self.rolled > 3.0 { (0.46 + (self.rolled - 3.0) * 0.017).min(1.28) } else { 0.0 }; self.ball = toward(self.ball, want, 4.5, dt); let dir = self.v.flat().unit(); let axis = UP.cross(dir); let spin = (sp / self.ball.max(0.62)).min(10.5); self.roll = (self.roll + sp / self.ball.max(0.45) * dt).rem_euclid(TAU);
        let first = 1.0 - ease(0.15, 0.55, self.fell); self.tip = self.tip * (-dt * 1.6).exp(); let l = self.tip.len(); if l > 1e-6 && first > 0.0 { self.q = (qa(self.tip * (1.0 / l), l * first * dt) * self.q).unit(); } if sp > 0.3 && first < 1.0 { self.q = (qa(axis, spin * (1.0 - first) * dt) * self.q).unit(); }
        self.n = n; if sp > 1.0 { self.h = dir.x.atan2(-dir.z); } self.crouch += (1.0 - self.crouch) * k(7.0, dt); self.slow = if sp < 1.8 && self.fell > 0.6 { self.slow + dt } else { 0.0 }; let hit = self.fell > 0.35 && sp > 2.5 && self.into_something(w); let up = keys.jump && !self.jump_was && self.fell > 0.22;
        if up || hit || self.slow > 0.35 || self.down <= 0.0 { self.get_up(w, if up { 1.0 } else if hit { 2.0 } else { 0.0 }); }
    }
    /// Is there a tree in the way of the snowball?
    fn into_something(&self, w: &World) -> bool {
        let open = w.mode == Mode::Peak; let reach = self.ball.max(0.4) * 0.8; let test = |t: &Prop| t.r > 0.0 && t.kind != shape::SNOWMAN && !(open && (10..=13).contains(&t.kind)) && (t.p.x - self.p.x).hypot(t.p.z - self.p.z) < t.r + reach && self.p.y < t.p.y + t.h && (t.p.x - self.p.x) * self.v.x + (t.p.z - self.p.z) * self.v.z > 0.0;
        if w.mode == Mode::Peak { let (ci, cj) = crate::peak::Peak::cell_of(self.p.x, self.p.z); return [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|(a, b)| w.peak.cells.get(&(ci + a, cj + b)).is_some_and(|c| c.props.iter().any(test))); }
        let i = ((-self.p.z - START) / LONG).floor() as i64; (i - 1..=i + 1).any(|q| { let k = q.rem_euclid(SLABS as i64) as usize; q >= 0 && w.slab_of[k] == q && w.slab_props[k].iter().any(test) })
    }
    fn get_up(&mut self, w: &World, how: f64) {
        let open = w.mode == Mode::Peak; let s = -self.p.z; let far = self.rolled; if far > 12.0 { let won = (far * 2.0 / 10.0).round() * 10.0; self.score += won; self.say(ev::BALL, far, won, how); } else { self.say(ev::BALL, 0.0, 0.0, how); }
        self.state = State::Ride; self.h = if open { let m = w.peak.normal(self.p.x, self.p.z, 5.0); m.x.atan2(-m.z) } else { (w.course(s + 26.0) - self.p.x).atan2(26.0).clamp(-1.0, 1.0) }; self.sw = 1.0; self.ghost = 1.6; let keep = self.v.flat().len(); self.v = heading(self.h) * if how == 1.0 { keep.clamp(if open { 8.0 } else { 12.0 }, 22.0) } else if open { 6.0 } else { 10.0 };
        self.charge = 0.0; self.edge = 0.0; self.lean = 0.0; self.ball = 0.0; self.sink = 0.0; self.on_rock = false; self.down = 0.0;
        if how == 1.0 { let m = w.normal(self.p.x, self.p.z); let f = heading(self.h); let f = (f - m * f.dot(m)).unit(); self.q = Q::basis(f.cross(m), f, m); self.v.y = f.y * keep + 3.4; self.p.y += 0.03; self.lift_off(); self.first = false; self.popped = true; }                                              // up and out of it with a hop
    }
    pub fn fall(&mut self) { self.state = State::Down; self.down = if self.hurry { 2.6 } else { 9.0 }; self.fell = 0.0; self.rolled = 0.0; self.ball = 0.0; self.roll = 0.0; self.slow = 0.0; self.buried = false; self.on_rock = false; let c = |q: f64| q.clamp(-7.0, 7.0); self.tip = v(c(self.v.z * 0.30), c(if self.w[0] != 0.0 { self.w[0] } else { 0.5 } * 0.6), c(self.v.x * -0.30)); self.combo = 0; self.chain = 0.0; self.grab = 0.0; self.hold = 0.0; self.carving = 0.0; self.w = [0.0; 2]; self.boost = 0.0; self.burning = false; self.wing = false; self.drop_skills(); self.butter = 0.0; self.grind_name = 0; self.held = None; self.falls += 1; self.say(ev::CRASH, 0.0, 0.0, 0.0); }

    fn catch_rail(&mut self, w: &World) {
        if self.seated() { return; }
        for r in w.rails.iter() {                                                          // close enough to a rail, from above or off its ramp: hop on
            if r.a.z == 0.0 { continue; } let u = (-self.p.z - r.s) / r.l; if !(-0.01..=0.93).contains(&u) || r.id == self.last_rail { continue; } let top = r.top(u); let o = self.p - top; let way = r.way(u); let sink = self.v.y - way.y * self.v.len();
            if o.x.abs() < 1.15 && o.y > -0.42 && o.y < 0.55 && sink < 3.5 { self.state = State::Grind; self.rail = Some(*r); self.u = u; self.off = o; self.turn = 0.0; self.press = 0.0; self.grind = 0.0; self.across = 0.0; self.charge = 0.0; self.grab = 0.0; if self.air > 0.35 { self.grind_name = 0; let (t, pts) = self.trick(); if pts > 20.0 && !t.plain && !t.empty() { self.held = Some((t, pts)); } } self.air = 0.0; self.say(ev::RAIL, (r.kind == Kind::Log) as u8 as f64, 0.0, 0.0); break; }
        }
    }
    fn bump(&mut self, w: &mut World) {
        if w.mode == Mode::Peak {
            let (ci, cj) = crate::peak::Peak::cell_of(self.p.x, self.p.z); for (a, b) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
                let Some(c) = w.peak.cells.get_mut(&(ci + a, cj + b)) else { continue }; for t in c.props.iter_mut() {
                    if t.r <= 0.0 { continue; } let (dx, dz) = (t.p.x - self.p.x, t.p.z - self.p.z); if dx.abs() > t.r + 3.0 || dz.abs() > t.r + 3.0 { continue; } let gap = dx.hypot(dz) - t.r; let below = self.p.y < t.p.y + t.h; if (10..=13).contains(&t.kind) { if !t.near && self.time - self.rocked > 0.8 && gap > 0.0 && gap < 1.5 && below && self.v.len() > 11.0 && self.v.x * dx + self.v.z * dz < 0.0 { t.near = true; self.score += 40.0; self.events.push(Event { kind: ev::CLOSE, a: 40.0, b: 0.0, c: 0.0, p: t.p }); } continue; }                       // rocks are ground, not obstacles
                    if t.kind == shape::SNOWMAN { if gap < 0.7 && self.p.y < t.p.y + 2.6 { let p = t.p; t.p.y -= 500.0; t.r = 0.0; self.score += 150.0; self.events.push(Event { kind: ev::SNOWMAN, a: 150.0, b: 0.0, c: 0.0, p }); return; } continue; }
                    if self.ghost <= 0.0 && gap < 0.3 && below { let away = v(-dx, 0.0, -dz).unit(); self.v = self.v * 0.12 + away * 3.0 + UP * 2.0; self.fall(); return; }
                    if !t.near && gap < 1.5 && below && self.v.len() > 11.0 && self.v.x * dx + self.v.z * dz < 0.0 && t.kind <= shape::ROCK_FAR { t.near = true; self.score += 40.0; self.events.push(Event { kind: ev::CLOSE, a: 40.0, b: 0.0, c: 0.0, p: t.p }); }
                }
            } return;
        }
        let i = ((-self.p.z - START) / LONG).floor() as i64;
        for q in i - 1..=i + 1 {
            if q < 0 { continue; } let slot = q.rem_euclid(SLABS as i64) as usize; if w.slab_of[slot] != q { continue; }
            for j in 0..w.slab_props[slot].len() {
                let t = w.slab_props[slot][j]; if t.r <= 0.0 { continue; } let (dx, dz) = (t.p.x - self.p.x, t.p.z - self.p.z); if dz.abs() > t.r + 3.0 { continue; } let gap = dx.hypot(dz) - t.r; let below = self.p.y < t.p.y + t.h;
                if t.kind == shape::SNOWMAN { if gap < 0.7 && self.p.y < t.p.y + 2.6 { w.slab_props[slot].remove(j); self.score += 150.0; self.flow = (self.flow + 0.15).min(1.0); self.boost = self.boost.max(0.5); self.events.push(Event { kind: ev::SNOWMAN, a: 150.0, b: 0.0, c: 0.0, p: t.p }); return; } continue; }
                if self.ghost <= 0.0 && gap < 0.3 && below { self.v = self.v * -0.25 + v(sign(self.p.x - t.p.x) * 3.0, 2.0, 0.0); self.fall(); return; }
                if !t.near && gap < 1.35 && dz > 0.0 && below && self.v.len() > 13.0 && t.kind <= shape::ROCK_FAR { w.slab_props[slot][j].near = true; self.score += 40.0; self.flow = (self.flow + 0.06).min(1.0); self.events.push(Event { kind: ev::CLOSE, a: 40.0, b: 0.0, c: 0.0, p: t.p }); }
            }
        }
    }

    /// What was that, and what is it worth
    pub fn trick(&self) -> (Trick, f64) {
        let half = (self.spin.abs() / PI).round(); let turns = (self.flip.abs() / TAU).round(); let sw = self.from < 0.0; let held = self.grab_time > 0.18;
        let mut t = Trick { half: half as u8, turns: turns as u8, front: (self.spin < 0.0) != sw, back: self.flip < 0.0, switch: sw, grab: if held { self.grab_name } else { 0 }, grind: self.grind_name, plain: false };
        let mut pts = half * 100.0 * (1.0 + 0.12 * (half - 1.0)) + turns * 420.0 * (1.0 + 0.25 * (turns - 1.0)) + if half > 0.0 && turns > 0.0 { 150.0 } else { 0.0 } + if held { 90.0 + self.grab_time.min(2.0) * 160.0 } else { 0.0 } + (self.air - 0.9).max(0.0) * 110.0;
        if self.grind_name > 0 { pts += 140.0 + self.grind * 320.0 + if self.grind_name == 1 { 0.0 } else { 120.0 }; if let Some(h) = self.held { pts += h.1; } }
        if t.empty() && self.air > 1.3 { t.plain = true; } (t, pts.max(0.0))
    }
    fn bank(&mut self, clean: bool) {
        let (t, pts) = self.trick(); let held = self.held.take(); self.grind_name = 0; if t.empty() || pts < 20.0 { return; }
        let again = t == self.last; self.combo += 1; self.chain = 1.0; let times = self.times(); let won = (pts * times * if again { 0.5 } else { 1.0 } * if clean { 1.2 } else { 1.0 } / 10.0).round() * 10.0; self.last = t; self.score += won; self.tricks += 1; if clean { self.clean += 1; } if t.grab > 0 { self.grabs |= 1 << t.grab; } if won > self.best { self.best = won; self.best_trick = t.code(); }
        self.flow = (self.flow + pts / 3200.0).min(1.0); if pts > 250.0 { self.boost = self.boost.max((0.4 + pts / 2200.0).min(1.3)); }                          // landing something good gives speed
        self.say(ev::TRICK, t.code() + if clean { 131072.0 } else { 0.0 }, held.map_or(0.0, |h| h.0.code()), won * 16.0 + (times * 2.0).round());
    }
}
