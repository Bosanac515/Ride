//! Rides every kind of mountain with bots and checks that nothing breaks. Run with: cargo test --release -- --nocapture
use ride::{bot, math, peak, rider::*, world::*, Game, STEP};

fn mph(v: f64) -> i64 { (v * 2.237).round() as i64 }
struct Told { t: f64, s: f64, top: f64, score: f64, falls: u32, tricks: u32, n: [u32; 40], done: bool, big: f64 }
fn go(mode: Mode, seed: u32, max: f64, mut steer: impl FnMut(&World, &Rider) -> Keys) -> Told {
    let mut g = Game::new(); g.start(mode, seed); let mut n = [0; 40]; let mut last = g.rider.p; let mut t = 0.0; let mut names = vec![];
    while t < max && !g.over { let keys = steer(&g.world, &g.rider); g.tick(STEP * 1.0001, keys, false); t += STEP; while g.build.work(&mut g.world, -g.rider.p.z, 400) { if g.build.waiting() { g.build.taken(); } }
        let r = &mut g.rider; assert!(r.p.x.is_finite() && r.p.y.is_finite() && r.q.w.is_finite(), "not a number"); assert!((r.p - last).len() < 1.0, "jumped {last:?} -> {:?} {:?} {:?}", r.p, r.state, r.v); last = r.p; let h = g.world.height(last.x, last.z); assert!(last.y > h - 0.06, "under the snow at {}", -last.z);
        for e in r.events.drain(..) { n[e.kind as usize] += 1; if e.kind == ev::TRICK { names.push((e.a as u32, (e.c / 16.0) as u32)); } } }
    let r = &g.rider; Told { t, s: -r.p.z, top: r.top, score: r.score, falls: r.falls, tricks: r.tricks, n, done: g.over, big: r.big_air }
}
fn show(name: &str, o: &Told) { println!("{name:14} {:4.0}s {:6.0}m  avg {:3} top {:3} mph  score {:7}  falls {:2}  tricks {:3}  rails {:2} bolts {:3} close {:2} snowmen {} stickers {} longest air {:.1}s  {}", o.t, o.s, mph(o.s / o.t), mph(o.top), o.score, o.falls, o.tricks, o.n[5], o.n[6], o.n[9], o.n[10], o.n[7], o.big, if o.done { "finished" } else { "still going" }); }

#[test] fn the_run() { let o = go(Mode::Run, 1, 300.0, bot::drive); show("run", &o); assert!(o.done, "reaches the front door"); assert!(o.falls <= 6 && o.t < 150.0); }
#[test] fn every_sticker_can_be_had() {
    let mut got = [false; 8]; let o = go(Mode::Run, 1, 300.0, |w, r| { got = r.got; let s = -r.p.z; let mut k = Keys::default(); if r.state == State::Ride { let a = 10.0 + r.v.len() * 0.5; let t = w.stickers.iter().enumerate().find(|(i, t)| !r.got[*i] && t.0 > s - 1.0 && t.0 < s + 85.0); let d = t.map_or(0.0, |(_, t)| t.1.x - w.course(t.0)); k.x = (((w.course(s + a) + d - r.p.x).atan2(a) - r.h) * 2.4).clamp(-1.0, 1.0); } k });
    show("stickers", &o); assert_eq!(o.n[7], 8, "all eight: {got:?}");
}
#[test] fn endless_goes_on() { for seed in 1..=8 { let o = go(Mode::Endless, seed * 77, 900.0, bot::drive); show(&format!("endless {seed}"), &o); assert!(o.s > 500.0); } }
#[test] fn jam_lasts_two_minutes() { for seed in 1..=4 { let o = go(Mode::Jam, seed * 31, 200.0, bot::drive); show(&format!("jam {seed}"), &o); assert!(o.done && (118.0..126.0).contains(&o.t)); } }
#[test] fn free_never_ends() { let o = go(Mode::Free, 5, 1500.0, bot::drive); show("free", &o); assert!(!o.done && o.s > 20000.0); }
#[test] fn mashing_buttons_is_safe() { for seed in 1..=3 { let mut t = 0.0; let o = go(Mode::Free, seed, 300.0, |_, _| { t += STEP; Keys { x: (t * 1.7f64).sin() * 1.2, y: (t * 0.9).sin(), jump: (t * 1.3) as i64 % 2 == 0, grab: t as i64 % 3 == 0, ..Default::default() } }); show("masher", &o); } }
#[test] fn standing_still_loses_to_the_avalanche() { let o = go(Mode::Endless, 3, 200.0, |_, _| Keys { y: -1.0, ..Default::default() }); show("brakes on", &o); assert!(o.done && o.n[12] == 1); }
#[test] fn the_run_kept_its_shape() {                                    // compared with the first version of the game
    let mut w = World::new(); w.reset(Mode::Run, 1); let mut all: Vec<Vec<f64>> = include_str!("old_heights.txt").lines().map(|l| l.split_whitespace().map(|x| x.parse().unwrap()).collect()).collect(); all.sort_by(|a, b| b[1].total_cmp(&a[1])); for q in all { w.extend(-q[1] + 200.0); let h = w.height(q[0], q[1]); assert!((h - q[2]).abs() < 0.02, "{} {} was {} now {h}", q[0], q[1], q[2]); }
}

// ---------------------------------------------------------------- the open mountain, ridden through the same door the page uses
struct Peaked { t: f64, falls: u32, top: f64, big: f64, score: f64, fresh: f64, home: f64, done: bool, ev: [u32; 40], miss: (usize, usize), hid: f64, slow: f64, mean: f64, drop: f64 }
fn heli(seed: u32, max: f64) -> Peaked {
    let mut g = Game::new(); g.start(Mode::Peak, seed); g.robot = true; let mut t = 0.0; let mut ev = [0; 40]; let mut miss = vec![]; let (mut hid, mut all) = (0u64, 0u64); let mut last = g.rider.p; let mut times = vec![]; let mut home = 0.0;
    g.frame(1.0 / 60.0, 1.78, 1, false, 1.0); while g.tiles.work(&g.world.peak) > 0 || g.tiles.done.is_some() { g.tiles.taken(); if miss.len() > 100_000 { break; } miss.push(0); if miss.len() % 40 == 0 { g.frame(1.0 / 60.0, 1.78, 1, false, 1.0); } if miss.len() > 1200 { break; } } miss.clear();
    while t < max && !g.over { t += 1.0 / 60.0; let mut left = 90; while left > 0 { let w = g.tiles.work(&g.world.peak); if w == 0 { break; } left -= w; if g.tiles.done.is_some() { g.tiles.taken(); break; } }
        let before = std::time::Instant::now(); g.frame(1.0 / 60.0, 1.78, 1, false, 1.0); times.push(before.elapsed().as_secs_f64() * 1000.0); miss.push(g.tiles.missing); hid += g.hidden.0 as u64; all += g.hidden.1 as u64; let r = &g.rider; assert!(r.p.x.is_finite() && r.p.y.is_finite() && r.q.w.is_finite(), "not a number"); assert!((r.p - last).len() < 2.6, "jumped {:?} -> {:?} {:?} {:?}", last, r.p, r.state, r.v); last = r.p; assert!(r.p.y > g.world.height(r.p.x, r.p.z) - 0.1, "under the snow"); for e in g.happened() { ev[e.0 as usize] += 1; if e.0 == ev::DONE { home = e.1; } } }
    miss.sort(); times.sort_by(|a, b| a.total_cmp(b)); let r = &g.rider; Peaked { t, falls: r.falls, top: r.top, big: r.big_drop, score: r.score, fresh: r.fresh, home, done: g.over, ev, miss: (miss[miss.len() / 2], miss[miss.len() * 99 / 100]), hid: hid as f64 / all.max(1) as f64, slow: times[times.len() * 99 / 100], mean: times.iter().sum::<f64>() / times.len() as f64, drop: g.world.peak.drop }
}
#[test] fn every_random_mountain_can_be_ridden() { let mut home = 0; for seed in 1..=12 { let o = heli(seed * 1009, 420.0); println!("peak {:2} {:4.0} m down in {:3.0}s  top {:2} mph  falls {}  biggest drop {:4.1} m  fresh {:4.0} m  score {:6.0}  drops {} slides {} got away {} airbag {} buried {}  finish {:3.0} m from the helicopter  tiles missing {:?}  hidden {:.0}%  frame {:.2} ms, worst 1% {:.2}  {}", seed, o.drop, o.t, mph(o.top), o.falls, o.big, o.fresh, o.score, o.ev[15], o.ev[16], o.ev[17], o.ev[18], o.ev[12], o.home, o.miss, o.hid * 100.0, o.mean, o.slow, if o.done { "done" } else { "still going" }); assert!(o.done, "gets down"); if o.home < 60.0 { home += 1; } } assert!(home >= 6, "most rides end near the helicopter: {home}"); }
#[test] fn big_air_is_big() { let mut most: f64 = 0.0; for seed in 1..=3 { let o = go(Mode::Big, seed * 17, 90.0, bot::drive); show(&format!("big air {seed}"), &o); most = most.max(o.big); } assert!(most > 3.6, "{most}"); }
/// Pour water on the mountain: how deep are the deepest hollows it would fill, and where
fn pits(p: &peak::Peak) -> Vec<(f64, f64, f64)> {
    let (c, w, h) = (8.0, 120usize, 345usize); let at = |i: usize, j: usize| ((i as f64 - 60.0) * c, j as f64 * c); let y: Vec<f64> = (0..w * h).map(|k| { let (x, s) = at(k % w, k / w); p.height(x, -s) }).collect(); let mut fill = vec![f64::MAX; w * h]; let mut q = std::collections::BinaryHeap::new(); for i in 0..w { let k = (h - 1) * w + i; fill[k] = y[k]; q.push((std::cmp::Reverse((y[k] * 1000.0) as i64), k)); } for j in 0..h { for i in [0, w - 1] { let k = j * w + i; if fill[k] == f64::MAX { fill[k] = y[k]; q.push((std::cmp::Reverse((y[k] * 1000.0) as i64), k)); } } }
    let mut seen = vec![false; w * h]; while let Some((_, k)) = q.pop() { if seen[k] { continue; } seen[k] = true; let (i, j) = (k % w, k / w); for (a, b) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1), (1, 1), (1, -1), (-1, 1), (-1, -1)] { let (i2, j2) = (i as i32 + a, j as i32 + b); if i2 < 0 || j2 < 0 || i2 >= w as i32 || j2 >= h as i32 { continue; } let m = j2 as usize * w + i2 as usize; if seen[m] { continue; } let f = y[m].max(fill[k]); if f < fill[m] { fill[m] = f; q.push((std::cmp::Reverse((f * 1000.0) as i64), m)); } } }
    let mut out: Vec<(f64, f64, f64)> = (0..w * h).filter(|k| k % w > 2 && k % w < w - 3).map(|k| { let (x, s) = at(k % w, k / w); (fill[k] - y[k], x, s) }).filter(|q| q.0 > 1.2 && q.2 < 2600.0).collect(); out.sort_by(|a, b| b.0.total_cmp(&a.0)); out
}
#[test] fn no_hollow_holds_a_rider() { let mut w = World::new(); let mut bad = 0; for seed in 1..=24u32 { w.reset(Mode::Peak, seed * 1009); let q = pits(&w.peak); println!("hollows {:2}: {:4} squares, deepest {:?}", seed, q.len(), q.first().map(|a| (a.0.round(), a.1, a.2))); if q.first().is_some_and(|a| a.0 > 3.0) { bad += 1; } } assert!(bad == 0, "{bad}"); }
#[test] fn a_cape_hangs_down() { let mut g = Game::new(); g.start(Mode::Run, 1); g.cloth.kind = 2; g.cloth.reset(); g.photo = (0.5, 0.1, 4.0, 0.42); for i in 0..400 { g.frame(if i < 200 { 0.05 } else { 1.0 / 60.0 }, 1.78, 4, false, 1.0); if i % 20 == 0 || i == 399 { let t = g.cloth.tip(); println!("cape {i}: tip {:.2} m under the shoulders, {:.2} m behind", -t.y, t.flat().len()); } } let t = g.cloth.tip(); assert!(t.y < -0.5, "{t:?}"); }
#[test] fn mashing_buttons_on_the_open_mountain_is_safe() { for seed in 1..=4u32 { let mut g = Game::new(); g.start(Mode::Peak, seed * 77); let mut r = math::Rng(seed); let mut keys = Keys::default(); let mut t = 0.0; let mut n = 0; while t < 240.0 && !g.over { t += 1.0 / 60.0; n += 1; if n % 14 == 1 { let q = r.f(); keys = Keys { x: if q < 0.33 { -1.0 } else if q < 0.66 { 1.0 } else { 0.0 }, y: if r.f() < 0.25 { 1.0 } else if r.f() < 0.12 { -1.0 } else { 0.0 }, jump: r.f() < 0.3, grab: r.f() < 0.3, skill: r.f() < 0.3 }; } g.keys = keys; g.frame(1.0 / 60.0, 1.78, 1, false, 1.0); let p = g.rider.p; assert!(p.x.is_finite() && p.y.is_finite() && g.rider.q.w.is_finite() && p.y > g.world.height(p.x, p.z) - 0.1); } println!("mashing on mountain {seed}: {:.0} m along after {t:.0} s, {} falls", -g.rider.p.z, g.rider.falls); assert!(-g.rider.p.z > 500.0, "stuck at {:?}", g.rider.p); } }
#[test] fn every_ride_and_skill_holds_together() {
    let mut said = [0u32; 5];
    for fam in 0..8u8 { for (mode, seed) in [(Mode::Free, 9u32), (Mode::Peak, 4242), (Mode::Jam, 31)] {
        let mut g = Game::new(); g.gear = (Stats::default(), fam, fam % 4, 31); g.start(mode, seed); assert_eq!(g.rider.family, fam); let mut r = math::Rng(seed + fam as u32); let mut keys = Keys::default(); let mut n = 0;
        if mode == Mode::Peak { g.keys = Keys { jump: true, ..Default::default() }; g.frame(1.0 / 60.0, 1.78, 1, false, 1.0); }
        while n < 60 * 90 && !g.over { n += 1; if n % 22 == 1 { let q = r.f(); keys = Keys { x: if q < 0.33 { -1.0 } else if q < 0.66 { 1.0 } else { 0.0 }, y: if r.f() < 0.2 { 1.0 } else if r.f() < 0.2 { -1.0 } else { 0.0 }, jump: r.f() < 0.25, grab: r.f() < 0.35, skill: r.f() < 0.5 }; }
            g.keys = keys; g.frame(1.0 / 60.0, 1.78, 1, false, 1.0); let p = g.rider.p; assert!(p.x.is_finite() && p.y.is_finite() && p.z.is_finite() && g.rider.q.w.is_finite() && g.rider.yaw().is_finite(), "family {fam}: not a number"); assert!(g.sound_bones(), "family {fam}: broken body");
            for (k, a) in g.happened() { if k == ev::SKILL { said[a as usize] += 1; } } }
    } }
    println!("skills used: slash {} butter {} tweak {} layback {} big pop {}", said[0], said[1], said[2], said[3], said[4]); assert!(said[0] > 0 && said[1] > 0);
}

#[test] fn a_race_is_a_race() {
    for seed in [1u32, 7, 23, 51] {
        for (name, tuck) in [("steady", false), ("flat out", true)] {
            let mut g = Game::new(); g.start(Mode::Run, seed); g.rivals = ride::rivals::Rivals::line_up(&g.world, 5, ride::rivals::Kind::Race); let mut t = 0.0;
            while t < 300.0 && !g.over { let mut keys = bot::drive(&g.world, &g.rider); if tuck && g.rider.state == State::Ride { keys.y = 1.0; keys.grab = g.rider.flow > 0.3; } g.tick(STEP * 1.0001, keys, false); t += STEP; while g.build.work(&mut g.world, -g.rider.p.z, 400) { if g.build.waiting() { g.build.taken(); } } for f in &g.rivals.foes { assert!(f.r.p.x.is_finite() && f.r.p.y.is_finite()); } g.rider.events.clear(); }
            let mine = g.rivals.mine; for _ in 0..(60.0 / STEP) as usize { let (rv, w, you) = (&mut g.rivals, &g.world, &mut g.rider); rv.step(w, you, STEP); } let r = &g.rivals; let _ = mine; println!("race {seed} {name}: you {:.1}s, them {:?}, place {}", r.mine, r.foes.iter().map(|f| (f.done * 10.0).round() / 10.0).collect::<Vec<_>>(), r.place(-g.rider.p.z)); assert!(r.mine > 0.0);
        }
    }
}
/// Open the wingsuit high over the mountain: it should carry a long way and put you down on your feet
#[test] fn the_wingsuit_glides_and_lands() {
    for (seed, fold) in [(3u32, 6.0), (11, 12.0), (29, 99.0), (41, 99.0)] {
        let mut g = Game::new(); g.start(Mode::Peak, seed); g.place(250.0); g.rider.skills = 1 << skill::WING;
        let r = &mut g.rider; r.state = State::Air; r.p.y += 45.0; r.v = math::v(0.0, 0.0, -18.0); r.air = 0.5; r.first = false;
        let from = r.p; let mut t = 0.0; let mut opened = false; let mut shut_at = None; let mut falls = 0; let mut top: f64 = 0.0;
        while t < 90.0 {
            let keys = Keys { jump: t < 0.05 || (t > fold && t < fold + 0.05), ..Default::default() };
            g.tick(STEP * 1.0001, keys, false); t += STEP; while g.build.work(&mut g.world, -g.rider.p.z, 400) { if g.build.waiting() { g.build.taken(); } }
            let r = &mut g.rider; assert!(r.p.x.is_finite() && r.p.y.is_finite() && r.q.w.is_finite());
            if r.wing { opened = true; top = top.max(r.v.len()); } else if opened && shut_at.is_none() { shut_at = Some((t, (r.p - from).flat().len())); }
            for e in r.events.drain(..) { if e.kind == ev::CRASH { falls += 1; } }
            if let Some((at, _)) = shut_at { if t > at + 3.0 { break; } }
        }
        let (at, far) = shut_at.expect("never opened or never came down");
        println!("wingsuit {seed}: glided {far:.0} m in {at:.1} s, up to {:.0} m/s, {falls} falls, now {:?}", top, g.rider.state);
        assert!(opened && far > 80.0 && falls == 0);
    }
}
/// Ride the lift from the village to the top, hop off, and ride home
#[test] fn up_the_lift_and_down_again() {
    for seed in [3u32, 29, 77] {
        let mut g = Game::new(); g.start(Mode::Peak, seed); g.chairlift(); assert!(g.lift.riding);
        for p in &g.world.lifts[0].tops { assert!(p.y - g.world.height(p.x, p.z) > 9.0, "a tower is buried at {p:?}"); }
        let mut t = 0.0; let mut off = None; let mut low: f64 = 1e9;
        while t < 400.0 && !g.over {
            let keys = if g.lift.riding { Keys::default() } else { bot::drive(&g.world, &g.rider) };
            g.tick(STEP * 1.0001, keys, false); t += STEP; g.rider.events.clear();                  // (the open mountain has no slabs to build)
            assert!(g.rider.p.x.is_finite() && g.rider.p.y.is_finite() && g.rider.q.w.is_finite());
            if g.lift.riding { low = low.min(g.rider.p.y - g.world.height(g.rider.p.x, g.rider.p.z)); } else if off.is_none() { off = Some((t, -g.rider.p.z)); }
        }
        let (at, s) = off.expect("never got to the top"); println!("lift {seed}: top after {at:.0} s at {s:.0} m, lowest the chair came {low:.1} m, run over {} at {t:.0} s, {} falls", g.over, g.rider.falls);
        assert!(at > 20.0 && at < 80.0 && s < 120.0 && low > 1.0 && g.over);
    }
}
/// The Grand Mountain: every run has solid ground, a way down, and nowhere to get stuck
#[test] fn every_famous_run_can_be_ridden() {
    for k in 0..ride::grand::COUNT {
        let mut g = Game::new(); g.world.ask_run = Some(k); g.start(Mode::Peak, 2027);
        let r = &ride::grand::RUNS[k];
        // the floor of the run: always downhill over any thirty metres, never a wall across it
        let mut worst: f64 = -1e9; let mut steepest: f64 = 0.0; let mut s = 20.0; while s < r.to + 250.0 { let h = |s: f64| g.world.height(ride::grand::middle(k, s), -s); if h(s + 30.0) - h(s) > worst { worst = h(s + 30.0) - h(s); if worst > 0.0 { println!("  climb {worst:.1} at s {s:.0}"); } } if s > r.from && s < r.to { steepest = steepest.max((h(s) - h(s + 8.0)) / 8.0); } s += 2.0; }
        // off the helicopter and straight down the middle of it
        let mut t = 0.0; let mut furthest: f64 = 0.0; let mut stuck = 0.0; let mut at_bottom = None;
        while t < 420.0 && !g.over {
            let mut keys = bot::drive(&g.world, &g.rider); let s = -g.rider.p.z;
            if s > 40.0 && s < r.to && g.rider.state == State::Ride { let ahead = ride::grand::middle(k, s + 16.0); let want = (ahead - g.rider.p.x).atan2(16.0); let turn = (want - g.rider.h) * 2.2; keys.x = turn.clamp(-1.0, 1.0); keys.y = if g.rider.v.len() > 19.0 { -0.6 } else { 0.0 }; keys.jump = false; }
            g.tick(STEP * 1.0001, keys, false); t += STEP; g.rider.events.clear(); assert!(g.rider.p.x.is_finite() && g.rider.p.y.is_finite() && g.rider.q.w.is_finite(), "not a number on run {k}");
            if -g.rider.p.z > furthest + 1.0 { furthest = -g.rider.p.z; stuck = 0.0; } else { stuck += STEP; if stuck > 40.0 { break; } }
            if at_bottom.is_none() && furthest > r.to { at_bottom = Some((t, g.rider.falls)); }
        }
        println!("  end: {:?} v {:.1} p {:?} h {:.2}", g.rider.state, g.rider.v.len(), g.rider.p, g.rider.h); println!("run {k}: steepest {:.0} deg, worst climb {worst:.1} m, past its end {:?}, reached {furthest:.0} m, home {} in {t:.0} s, {} falls", steepest.atan().to_degrees(), at_bottom, g.over, g.rider.falls);
        assert!(worst < 2.5, "run {k} has a hump of {worst}"); assert!(at_bottom.is_some(), "run {k} can't be ridden");
    }
}
/// Shoving somebody twice puts them on the ground, and riding into a slow rider hurts them more than you
#[test] fn riders_push_each_other() {
    use ride::rivals::*; let mut g = Game::new(); g.start(Mode::Free, 5); g.rivals = Rivals::line_up(&g.world, 1, Kind::School); let mut t = 0.0; let (mut landed, mut downs, mut hits) = (0, 0, 0); let mut waited = 0.0;
    while t < 60.0 && downs < 2 { let keys = bot::drive(&g.world, &g.rider); if g.rivals.near(&g.rider).is_some() && waited <= 0.0 { g.rivals.shove(); waited = 1.0; } waited -= STEP; g.tick(STEP * 1.0001, keys, false); t += STEP; while g.build.work(&mut g.world, -g.rider.p.z, 400) { if g.build.waiting() { g.build.taken(); } }
        for e in g.rider.events.drain(..) { match e.kind { ev::SHOVE => { landed += 1; hits += (e.b > 0.0) as i32; } ev::DOWNED => downs += 1, _ => {} } } assert!(g.rider.p.x.is_finite() && g.rivals.foes[0].r.q.w.is_finite()); }
    println!("school: {landed} shoves landed, {hits} knocked down, {downs} takedowns in {t:.1}s"); assert!(landed >= 2 && downs >= 2, "shoving does nothing");
}
/// Somebody goes out each time the clock runs down, and somebody wins
#[test] fn a_knockout_ends() {
    use ride::rivals::*; for (seed, boost) in [(3u32, false), (8, true), (21, true), (34, false)] {
        let mut g = Game::new(); g.start(Mode::Free, seed); g.rivals = Rivals::line_up(&g.world, 5, Kind::Knockout); let mut t = 0.0; let mut outs = vec![]; let (mut hit, mut bump, mut mine) = (0, 0, 0);
        while t < 200.0 && !g.over { let mut keys = bot::drive(&g.world, &g.rider); if boost && g.rider.state == State::Ride { keys.y = 1.0; keys.grab = g.rider.flow > 0.2; if (t * 3.0) as i32 % 5 == 0 { g.rivals.shove(); } } g.tick(STEP * 1.0001, keys, false); t += STEP; while g.build.work(&mut g.world, -g.rider.p.z, 400) { if g.build.waiting() { g.build.taken(); } }
            for e in g.rider.events.drain(..) { match e.kind { ev::OUT => outs.push(e.a as i32), ev::HIT => hit += 1, ev::BUMP => bump += 1, ev::DOWNED => mine += 1, _ => {} } } }
        println!("average {:.1} m/s, others {:?}", -g.rider.p.z / t, g.rivals.foes.iter().map(|f| (f.s + g.rider.p.z) as i32).collect::<Vec<_>>()); println!("knockout {seed} {boost}: {t:.0}s out {outs:?} won {} lost {} | {hit} hits taken, {bump} bumps, {mine} takedowns, {} falls", g.rivals.won, g.rivals.lost, g.rider.falls); assert!(g.over && (g.rivals.won || g.rivals.lost));
    }
}
#[test] fn takedowns_can_be_had() {
    use ride::rivals::*; for seed in [2u32, 9, 40] { let mut g = Game::new(); g.start(Mode::Free, seed); g.rivals = Rivals::line_up(&g.world, 5, Kind::Takedown); g.timed = true; g.time_left = 90.0; let mut t = 0.0; let (mut hit, mut near) = (0, 0.0);
        while t < 120.0 && !g.over { let mut keys = bot::drive(&g.world, &g.rider); if g.rider.state == State::Ride { let s = -g.rider.p.z; if let Some(f) = g.rivals.foes.iter().filter(|f| f.r.state != State::Down && f.s > s - 3.0 && f.s < s + 12.0).min_by(|a, b| a.s.total_cmp(&b.s)) { let here = g.world.course(s); let want = f.r.p.x - here; let safe = g.world.clear_of(s, want, 26.0); let to = here + safe - g.rider.p.x; keys.x = (to * 0.22 - g.rider.h * 1.6).clamp(-1.0, 1.0); keys.y = 1.0; near += STEP; } } if g.rivals.near(&g.rider).is_some() && (t * 1.4 / 1.0f64).fract() < 0.01 { g.rivals.shove(); } g.tick(STEP * 1.0001, keys, false); t += STEP; while g.build.work(&mut g.world, -g.rider.p.z, 400) { if g.build.waiting() { g.build.taken(); } } for e in g.rider.events.drain(..) { if e.kind == ev::HIT { hit += 1; } } }
        println!("takedown {seed}: {} in 90 s, {hit} hits taken, {} falls, chasing {near:.0}s, speed {:.0}", g.rivals.took, g.rider.falls, g.rider.top); assert!(g.rivals.took >= 4); }
}
/// On the open mountain most rocks are ramps: ride at them and you go up and off the top
#[test] fn rocks_are_ramps() {
    let mut direct = 0; let (mut met, mut over, mut fell, mut air, mut n) = (0, 0, 0, 0.0f64, 0); for seed in [3u32, 11, 29, 41, 77, 90] {
        let mut g = Game::new(); g.start(Mode::Peak, seed); let mut rocks = vec![]; for s in 2..40 { for i in -8..8 { let (ci, cj) = peak::Peak::cell_of(i as f64 * 24.0, -(s as f64) * 24.0); g.world.peak.plant(ci, cj); if let Some(c) = g.world.peak.cells.get(&(ci, cj)) { for p in c.props.iter() { if (10..=12).contains(&p.kind) { rocks.push(*p); } } } } }
        for t in rocks.iter().take(60) { for speed in [11.0, 18.0, 25.0] {
            n += 1; let m = g.world.normal(t.p.x, t.p.z); let h = m.x.atan2(-m.z); let f = heading(h); let p = t.p - f * 9.0; let r = &mut g.rider; *r = Rider::new(&g.world); r.first = false; r.ghost = 0.0; r.state = State::Ride; r.p = math::v(p.x, g.world.height(p.x, p.z), p.z); r.h = h; let a = g.world.normal(p.x, p.z); r.v = (f - a * f.dot(a)).unit() * speed; r.n = a; let mut time = 0.0; let mut hit = false; let mut flew = false; let mut up = 0.0f64; let mut near = 9.0f64; let mut high = 0.0f64;
            while time < 1.6 { g.world.peak.cells.values_mut().take(0).for_each(|_| ()); let r = &mut g.rider; r.step(&mut g.world, Keys::default(), STEP); time += STEP; for e in r.events.drain(..) { if e.kind == ev::ROCK && e.b == 0.0 { hit = true; } if e.kind == ev::ROCK && e.b > 0.0 { flew = true; } } let d = (r.p.x - t.p.x).hypot(r.p.z - t.p.z); if d < near { near = d; high = r.p.y - t.p.y; } if r.state == State::Down { break; } if flew { up = up.max(r.air); } assert!(r.p.y.is_finite() && r.v.len() < 80.0); }
            if !hit && near < t.scale * 0.5 && n % 9 == 0 { println!("passed over a rock {} of size {:.1} at {near:.1} m, {:.2} sizes above its middle, state {:?}, slope {:.2}", t.kind, t.scale, high / t.scale, g.rider.state as u8, m.y.acos()); } if near < t.scale * 0.5 { direct += 1; }
            if hit { met += 1; if g.rider.state == State::Down { fell += 1; } else { over += 1; if flew { air = air.max(up); } } }
        } }
    }
    println!("rocks: {n} runs at them, {direct} straight over, {met} touched, {over} over the top, {fell} falls, longest air {air:.1}s"); assert!(met > 150 && fell * 5 < met, "rocks still throw you");
}
/// A fall down a long slope packs a snowball; Jump gets you out of it at once
#[test] fn a_fall_rolls_and_jump_gets_you_up() {
    for (mode, s) in [(Mode::Peak, 500.0), (Mode::Free, 300.0), (Mode::Run, 700.0)] { for jump in [false, true] {
        let mut g = Game::new(); g.start(mode, 7); g.place(s); g.rider.v = g.rider.v * 1.2; g.rider.ghost = 0.0; g.rider.fall(); let (mut t, mut big, mut far) = (0.0, 0.0f64, 0.0f64); while g.rider.state == State::Down && t < 12.0 { let keys = Keys { jump: jump && t > 0.4, ..Default::default() }; g.tick(STEP * 1.0001, keys, false); t += STEP; big = big.max(g.rider.ball); far = far.max(g.rider.rolled); while g.build.work(&mut g.world, -g.rider.p.z, 400) { if g.build.waiting() { g.build.taken(); } } assert!(g.rider.q.w.is_finite()); }
        println!("fall {:?} jump {jump}: {t:.1}s, rolled {far:.0} m, ball {big:.2} m, then {:.0} mph {:?}", s, g.rider.v.len() * 2.237, g.rider.state as u8); if jump { assert!(t < 0.6); } else { assert!(t > 1.5 && t < 9.5); }
    } }
}
