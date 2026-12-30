//! The Grand Mountain: ten famous North American runs, side by side on one peak. These are game versions, shaped from
//! each run's published character (how steep, how narrow, where it drops), not survey copies
use crate::math::*;

/// One run. It begins `from` metres below the summit and eases out at `to`
pub struct Run {
    pub from: f64, pub to: f64, pub half: f64,             // half its width
    pub wind: f64,                                          // how far it snakes
    pub wall: f64,                                          // ridges down both sides: this makes a couloir
    pub bowl: f64,                                          // how dished it is
    pub bumps: f64,                                         // moguls
    pub steep: f64,                                         // extra metres of fall over its first third
    pub cliffs: &'static [(f64, f64)],                      // (where, how high)
}
pub const COUNT: usize = 10;
pub const APART: f64 = 170.0;
pub const RUNS: [Run; COUNT] = [
    Run { from: 140.0, to: 900.0, half: 28.0, wind: 8.0, wall: 3.0, bowl: 0.0, bumps: 0.85, steep: 14.0, cliffs: &[] },                                   // Al's Run
    Run { from: 120.0, to: 850.0, half: 70.0, wind: 0.0, wall: 0.0, bowl: 34.0, bumps: 0.0, steep: 40.0, cliffs: &[] },                                   // Highland Bowl
    Run { from: 130.0, to: 850.0, half: 34.0, wind: 14.0, wall: 5.0, bowl: 0.0, bumps: 0.45, steep: 36.0, cliffs: &[(330.0, 4.5), (560.0, 6.0)] },        // KT-22
    Run { from: 150.0, to: 620.0, half: 48.0, wind: 0.0, wall: 0.0, bowl: 24.0, bumps: 0.0, steep: 80.0, cliffs: &[] },                                   // Tuckerman Ravine
    Run { from: 150.0, to: 750.0, half: 40.0, wind: 6.0, wall: 10.0, bowl: 8.0, bumps: 0.0, steep: 55.0, cliffs: &[(178.0, 5.0)] },                       // Delirium Dive
    Run { from: 150.0, to: 900.0, half: 17.0, wind: 13.0, wall: 16.0, bowl: 0.0, bumps: 0.0, steep: 55.0, cliffs: &[] },                                  // Saudan Couloir
    Run { from: 160.0, to: 760.0, half: 13.0, wind: 4.0, wall: 19.0, bowl: 0.0, bumps: 0.0, steep: 70.0, cliffs: &[] },                                   // Big Couloir
    Run { from: 140.0, to: 560.0, half: 11.0, wind: 3.0, wall: 20.0, bowl: 0.0, bumps: 0.0, steep: 58.0, cliffs: &[(178.0, 7.0)] },                       // Corbet's Couloir
    Run { from: 140.0, to: 700.0, half: 30.0, wind: 8.0, wall: 8.0, bowl: 0.0, bumps: 0.0, steep: 36.0, cliffs: &[(240.0, 8.0), (390.0, 13.0), (530.0, 9.0)] }, // McConkey's
    Run { from: 160.0, to: 950.0, half: 15.0, wind: 18.0, wall: 14.0, bowl: 0.0, bumps: 0.0, steep: 60.0, cliffs: &[] },                                  // Christmas Chute
];

/// Where run `k` starts across the mountain
pub fn across(k: usize) -> f64 { (k as f64 - (COUNT as f64 - 1.0) / 2.0) * APART }
/// Where the middle of it is, this far down
pub fn middle(k: usize, s: f64) -> f64 { let r = &RUNS[k]; across(k) + r.wind * ((s - r.from) / 95.0).sin() * ease(r.from, r.from + 150.0, s) }
/// The run whose ground `x` falls on
pub fn near(x: f64) -> usize { (x / APART + (COUNT as f64 - 1.0) / 2.0).round().clamp(0.0, (COUNT - 1) as f64) as usize }

/// What the runs add to the height of the mountain, and how much of its own roughness they smooth away
pub fn shape(x: f64, s: f64) -> (f64, f64) {
    let k = near(x); let r = &RUNS[k]; if s < r.from - 60.0 || s > r.to + 480.0 { return (0.0, 0.0); }
    let d = x - middle(k, s); let a = d.abs(); if a > APART * 0.5 + 20.0 { return (0.0, 0.0); }
    let on = ease(r.from - 50.0, r.from + 20.0, s) * (1.0 - ease(r.to - 60.0, r.to + 60.0, s));
    let edge = 1.0 - ease((r.half + 20.0).min(APART * 0.5 - 12.0), APART * 0.5, a);                // every run has faded out before the next one begins
    let inside = 1.0 - ease(r.half, r.half + 14.0, a);
    let mut y = r.wall * on * ease(r.half - 2.0, r.half + 10.0, a) * (1.0 - ease(r.half + 22.0, r.half + 58.0, a)) * edge;
    y += r.bowl * on * (ease(0.0, r.half * 1.15, a) - 0.6) * edge;
    let turn = r.from + (r.to - r.from) * 0.35; y -= r.steep * inside * (ease(r.from, turn, s) - ease(turn, r.to + 250.0, s));
    for &(at, high) in r.cliffs { y -= high * inside * (ease(at - 1.3, at + 1.3, s) - ease(at + 1.3, at + 100.0, s)); }
    if r.bumps > 0.0 { y += r.bumps * on * inside * (d * 0.85 + (s * 0.11).sin() * 2.0).sin() * (s * 0.72).sin(); }
    // the mountain's own shapes come back slowly below the run, so there is never a wall at the way out
    let smooth = ease(r.from - 50.0, r.from + 20.0, s) * (1.0 - ease(r.to - 40.0, r.to + 470.0, s));
    (y, smooth * (1.0 - ease(r.half + 6.0, r.half + 34.0, a)))
}
