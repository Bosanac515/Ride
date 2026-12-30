//! The base camp chairlift: one long line of towers from the village to just under the summit, and the ride up it
use crate::math::*;
use crate::peak::FOOT;
use crate::rider::{heading, Rider, State};
use crate::world::{Lift, World};

pub const TOP: f64 = 60.0;                 // metres below the summit where you get off
pub const FOOT_OF_LIFT: f64 = FOOT - 90.0;
const APART: f64 = 36.0;                   // between towers
const HANG: f64 = 3.48;                    // cable to the rider's feet

/// `d`: metres ridden from the bottom station
#[derive(Clone, Copy, Default)]
pub struct Chairlift { pub riding: bool, pub d: f64, pub len: f64, pub speed: f64, held: bool }

impl Chairlift {
    pub fn board(w: &mut World) -> Chairlift {
        let (x0, x1) = (16.0, w.peak.home.x + 40.0);
        w.peak.string_lift(x0, TOP, x1, FOOT_OF_LIFT);
        let n = ((FOOT_OF_LIFT - TOP) / APART).ceil() as usize + 1;
        let mut tops: Vec<V3> = (0..n).map(|j| { let t = j as f64 / (n - 1) as f64; let (x, s) = (mix(x0, x1, t), mix(TOP, FOOT_OF_LIFT, t)); v(x, w.height(x, -s) + 10.55, -s) }).collect();
        // where the ground humps up between two towers, make both taller
        for _ in 0..3 { for j in 0..n - 1 { let (a, b) = (tops[j], tops[j + 1]); let right = v(a.z - b.z, 0.0, b.x - a.x).unit(); let mut short: f64 = 0.0;
            for k in 1..12 { let t = k as f64 / 12.0; for side in [-2.6, 2.6] { let p = a + (b - a) * t + right * side; short = short.max(w.height(p.x, p.z) + HANG + 2.5 - (p.y - 4.0 * t * (1.0 - t))); } }
            tops[j].y += short; tops[j + 1].y += short; } }
        let len = tops.windows(2).map(|p| (p[1] - p[0]).flat().len()).sum();
        w.lifts.clear(); w.lifts.push_back(Lift { s0: TOP, side: 1.0, tops });
        Chairlift { riding: true, d: 30.0, len, speed: 4.0, held: true }
    }
    /// Where the chair that has ridden `d` metres hangs, and which way is up the hill
    fn chair(&self, w: &World) -> (V3, V3) {
        let tops = &w.lifts[0].tops; let n = tops.len() - 1; let along = ((1.0 - self.d / self.len).clamp(0.0, 1.0) * n as f64).min(n as f64 - 1e-6); let (j, t) = (along as usize, along.fract());
        let (a, b) = (tops[j], tops[j + 1]); let down = b - a; let right = v(-down.z, 0.0, down.x).unit();
        (a + down * t + right * 2.6 - UP * (4.0 * t * (1.0 - t)), down.flat().unit() * -1.0)
    }
    fn seat(&self, w: &World, r: &mut Rider) {
        let (p, up) = self.chair(w); r.state = State::Perch; r.p = p - UP * HANG + up * 0.05; r.v = V3::default(); r.h = up.x.atan2(-up.z); r.n = UP; r.q = Q::basis(up.cross(UP), up, UP); r.crouch = 0.5; r.first = true;
    }
    /// One step up the hill. True on the step where the rider slides off at the top
    pub fn step(&mut self, w: &World, r: &mut Rider, jump: bool, dt: f64) -> bool {
        let skip = jump && !self.held && self.d < self.len - 130.0; self.held = jump; if skip { self.d = self.len - 110.0; }
        self.speed = (4.0 + self.d * 0.5).min(68.0).min(4.0 + (self.len - self.d) * 0.45); self.d += self.speed * dt;
        if self.d < self.len - 3.0 { self.seat(w, r); return false; }
        self.riding = false; self.d = self.len;                                                                       // hop off to the side and point them downhill
        let (p, _) = self.chair(w); let (x, z) = (p.x + 5.0, p.z - 5.0); r.p = v(x, w.height(x, z), z); r.h = 0.0; r.v = heading(0.0) * 9.0; r.n = w.normal(x, z); let f = heading(0.0); r.q = Q::basis(f.cross(r.n), f, r.n); r.state = State::Ride; r.first = false; r.ghost = 1.5;
        true
    }
    pub fn start_at(&self, w: &World, r: &mut Rider) { self.seat(w, r); }
}
