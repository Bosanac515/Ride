//! Prints the skeleton for a few standing and riding poses, for making the people on the mountain
use ride::{math::*, rider::*, view::*, world::*};
fn main() {
    let mut w = World::new(); w.reset(Mode::Free, 1); w.extend(200.0); let r = Rider::new(&w);
    for (name, family, crouch, emote, t, edge) in [("board", 0u8, 0.42, 0u8, 0.0, 0.0), ("skis", 1, 0.45, 0, 0.0, 0.0), ("clap", 1, 0.0, 4, 1.15, 0.0), ("wave", 1, 0.0, 1, 0.95, 0.0), ("idle", 1, 0.05, 8, 1.0, 0.0), ("pump", 1, 0.0, 3, 0.85, 0.0), ("seat", 1, 0.0, 0, 0.0, 0.0)] {
        let mut s = Seen::new(&r); s.s.q = Q::default(); s.s.n = v(0.0, 0.0, 1.0); s.s.crouch = crouch; s.s.edge = edge; s.s.grab = 0.0; s.look = 1.0; s.air = 0.0; s.legs = 0.0; s.twist = 0.0;
        let mut out = [0f32; BONES * 8]; pose(&s, 0.6, Way { family, emote, emote_t: t, sit: name == "seat", ..Default::default() }, &mut out); println!("{name} {}", out.iter().map(|x| format!("{x:.4}")).collect::<Vec<_>>().join(" "));
    }
}
