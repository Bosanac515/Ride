//! The soft snow around the rider. A small square of ground, eight points to a metre, that really sinks where the board goes; a fine picture of it, thirty-two points to a metre, sharp enough for the line one edge cuts; and a wider picture of every track and shadow.
//! They all wrap round like a scroll: moving a metre only fills in the metre that came into view.
use crate::math::*;
use crate::peak::*;
use crate::world::{shape, Prop};

pub const N: usize = 192; pub const M: usize = 1024; pub const C: f64 = 0.125; pub const DEEP: f64 = 0.95; pub const RIM: f64 = 0.46; const BLOCK: i64 = 8;
pub const L: usize = 1024; pub const FINER: usize = 4; pub const E: f64 = C / FINER as f64;
/// How something flat meets the snow. `half`: half its width. `tan`: how steeply it is tipped. `side`: 1 when its right edge is the low one, -1 for the left. `deep`: how far down the low edge is. `long`: half the length that touches. `push`: how much snow it shoves aside
#[derive(Clone, Copy)] pub struct Cut { pub half: f64, pub tan: f64, pub side: f64, pub deep: f64, pub long: f64, pub push: f64 }
/// Loose crumbs along the side of a track, the same ones every time
fn crumbs(i: i64, j: i64) -> f64 { let at = |i: i64, j: i64| { let h = (i.wrapping_mul(374_761_393).wrapping_add(j.wrapping_mul(668_265_263))) as u32; let h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177); ((h ^ (h >> 16)) & 1023) as f64 / 1023.0 }; let (a, b) = (i.div_euclid(8), j.div_euclid(8)); let (x, y) = (ease(0.0, 8.0, i.rem_euclid(8) as f64), ease(0.0, 8.0, j.rem_euclid(8) as f64)); mix(mix(at(a, b), at(a + 1, b), x), mix(at(a, b + 1), at(a + 1, b + 1), x), y) }
pub struct Drift { pub ground: Vec<f32>, pub map: Vec<u8>, g0: (i64, i64), m0: (i64, i64), pub ground_new: Vec<[i32; 4]>, pub map_new: Vec<[i32; 4]>, pub fine: Vec<f32>, f0: (i64, i64), pub fine_new: Vec<[i32; 4]>, fresh: bool, touched: Option<(i64, i64, i64, i64)>, dirty: Option<(i64, i64, i64, i64)>, last: [Option<V3>; 2] }
fn wrap_n(i: i64, n: usize) -> usize { i.rem_euclid(n as i64) as usize }
/// Split a stretch that runs off the end of the scroll into pieces that don't
fn pieces(list: &mut Vec<[i32; 4]>, x: i64, z: i64, w: i64, h: i64, n: usize) { let (w, h) = (w.min(n as i64), h.min(n as i64)); let (x, z) = (wrap_n(x, n) as i64, wrap_n(z, n) as i64); let n = n as i64; for (a, wa) in [(x, w.min(n - x)), (0, w - (n - x))] { if wa <= 0 { continue; } for (b, hb) in [(z, h.min(n - z)), (0, h - (n - z))] { if hb > 0 { list.push([a as i32, b as i32, wa as i32, hb as i32]); } } } }

impl Drift {
    pub fn new() -> Drift { Drift { ground: vec![0.0; N * N], map: vec![0; M * M * 4], g0: (0, 0), m0: (0, 0), ground_new: vec![], map_new: vec![], fine: vec![0.0; L * L], f0: (0, 0), fine_new: vec![], fresh: true, touched: None, dirty: None, last: [None; 2] } }
    pub fn reset(&mut self) { self.fresh = true; self.last = [None; 2]; self.touched = None; self.dirty = None; }
    pub fn corner(&self) -> (i64, i64) { self.g0 }
    pub fn follow(&mut self, pk: &mut Peak, p: V3, ahead: V3) {
        self.blend(); self.ground_new.clear(); self.map_new.clear(); self.fine_new.clear(); let c = p + ahead; let g = ((c.x / C).floor() as i64 - N as i64 / 2, (c.z / C).floor() as i64 - N as i64 / 2); let snap = |x: f64| ((x / C / BLOCK as f64).floor() as i64) * BLOCK - M as i64 / 2; let m = (snap(p.x), snap(p.z));
        if self.fresh || (g.0 - self.g0.0).abs() >= N as i64 || (g.1 - self.g0.1).abs() >= N as i64 { self.g0 = g; self.land(pk, g.0, g.1, N as i64, N as i64); } else {
            let (dx, dz) = (g.0 - self.g0.0, g.1 - self.g0.1); let old = self.g0; self.g0 = g; if dx != 0 { let x = if dx > 0 { old.0 + N as i64 } else { g.0 }; self.land(pk, x, g.1, dx.abs(), N as i64); } if dz != 0 { let z = if dz > 0 { old.1 + N as i64 } else { g.1 }; self.land(pk, g.0, z, N as i64, dz.abs()); }
        }
        if self.fresh || (m.0 - self.m0.0).abs() >= M as i64 || (m.1 - self.m0.1).abs() >= M as i64 { self.m0 = m; self.paint(pk, m.0, m.1, M as i64, M as i64); } else {
            let (dx, dz) = (m.0 - self.m0.0, m.1 - self.m0.1); let old = self.m0; self.m0 = m; if dx != 0 { let x = if dx > 0 { old.0 + M as i64 } else { m.0 }; self.paint(pk, x, m.1, dx.abs(), M as i64); } if dz != 0 { let z = if dz > 0 { old.1 + M as i64 } else { m.1 }; self.paint(pk, m.0, z, M as i64, dz.abs()); }
        }
        let snap = |x: f64| ((x / E / 16.0).floor() as i64) * 16 - L as i64 / 2; let f = (snap(p.x), snap(p.z)); let l = L as i64;
        if self.fresh || (f.0 - self.f0.0).abs() >= l || (f.1 - self.f0.1).abs() >= l { self.f0 = f; self.refine(f.0, f.1, l, l); } else {
            let (dx, dz) = (f.0 - self.f0.0, f.1 - self.f0.1); let old = self.f0; self.f0 = f; if dx != 0 { let x = if dx > 0 { old.0 + l } else { f.0 }; self.refine(x, f.1, dx.abs(), l); } if dz != 0 { let z = if dz > 0 { old.1 + l } else { f.1 }; self.refine(f.0, z, l, dz.abs()); }
        }
        self.fresh = false;
    }
    fn land(&mut self, pk: &Peak, x: i64, z: i64, w: i64, h: i64) { for j in z..z + h { let row = wrap_n(j, N) * N; for i in x..x + w { self.ground[row + wrap_n(i, N)] = pk.height(i as f64 * C, j as f64 * C) as f32; } } pieces(&mut self.ground_new, x, z, w, h, N); }
    /// New ground in the picture: clean snow, then the shadows of whatever stands near it
    fn paint(&mut self, pk: &mut Peak, x: i64, z: i64, w: i64, h: i64) {
        for j in z..z + h { let row = wrap_n(j, M) * M; for i in x..x + w { let q = (row + wrap_n(i, M)) * 4; self.map[q..q + 4].copy_from_slice(&[0, 0, 0, 255]); } }
        let (x0, z0, x1, z1) = (x as f64 * C, z as f64 * C, (x + w) as f64 * C, (z + h) as f64 * C); let l = crate::sky::light(pk.hour); let (a, b) = (Peak::cell_of(x0 - 19.0, z0 - 19.0), Peak::cell_of(x1 + 19.0, z1 + 19.0));
        for cj in a.1..=b.1 { for ci in a.0..=b.0 { pk.plant(ci, cj); let Some(c) = pk.cells.get(&(ci, cj)) else { continue }; for p in c.props.iter() { self.cast(pk, p, l, (x, z, x + w, z + h)); } } } pieces(&mut self.map_new, x, z, w, h, M);
    }
    fn cast(&mut self, pk: &Peak, p: &Prop, l: V3, r: (i64, i64, i64, i64)) {
        let tall = p.kind <= shape::LARCH; let (h, base, tip, dark) = match p.kind { 0..=8 => (p.scale, 0.235 * p.scale, 0.0, 0.92), 9 => (p.scale, 0.05 * p.scale, 0.0, 0.6), 10..=13 => (p.scale * 0.95, p.scale * 0.85, p.scale * 0.35, 0.9), 14 => (4.6 * p.scale, 4.0 * p.scale, 2.6 * p.scale, 0.9), 17 => (3.7 * p.scale, 0.08, 0.07, 0.6), 19 => (2.2, 0.6, 0.3, 0.85), 24 => (3.0, 2.3, 1.6, 0.9), 33..=40 => (1.75 * p.scale, 0.24, 0.13, 0.8), 41 => (4.2 * p.scale, 0.10, 0.34, 0.6), 46 => (2.7, 0.9, 1.3, 0.75), _ => return };
        let flat = l.flat().len(); let u = v(-l.x / flat, 0.0, -l.z / flat); let rise = (pk.height(p.p.x + u.x * 3.0, p.p.z + u.z * 3.0) - pk.height(p.p.x, p.p.z)) / 3.0; let long = (h / (l.y / flat + rise).max(0.12)).min(17.0); let foot = if tall { 0.06 * p.scale + 0.4 } else { base * 1.15 }; let reach = foot * 1.9; let e = p.p + u * long; let pad = base.max(reach) + 0.8;
        let lo = |a: f64, b: f64, m: i64| ((a.min(b) - pad) / C).floor().max(m as f64) as i64; let hi = |a: f64, b: f64, m: i64| ((a.max(b) + pad) / C).ceil().min(m as f64) as i64; let (x0, z0, x1, z1) = (lo(p.p.x, e.x, r.0), lo(p.p.z, e.z, r.1), hi(p.p.x, e.x, r.2), hi(p.p.z, e.z, r.3)); let wide = base.max(tip) + 0.7;
        for j in z0..z1 { let z = (j as f64 + 0.5) * C - p.p.z; let row = wrap_n(j, M) * M; for i in x0..x1 {
            let x = (i as f64 + 0.5) * C - p.p.x; let t = (x * u.x + z * u.z) / long; let side = (x * u.z - z * u.x).abs(); let q = (row + wrap_n(i, M)) * 4;
            if t > -0.3 && t < 1.1 && side < wide { let tt = t.clamp(0.0, 1.0); let mut half = mix(base, tip, tt); if tall { half *= 0.78 + 0.34 * (1.0 - (tt * 8.0).fract()); } let sf = 0.14 + tt * if tall { 0.7 } else { 0.35 }; let a = 1.0 - ((side - half + sf * 0.5) / sf).clamp(0.0, 1.0); let b = if t < 0.0 { 1.0 - ((-t * long) / (base * 0.8 + 0.2)).min(1.0) } else { 1.0 - ((t - 0.9) / 0.2).clamp(0.0, 1.0) }; let k = a * a * (3.0 - 2.0 * a) * b * dark * (1.0 - 0.25 * tt); if k > 0.004 { let o = self.map[q + 2] as f64 / 255.0; self.map[q + 2] = ((1.0 - (1.0 - o) * (1.0 - k)) * 255.0) as u8; } }
            let m = x * x + z * z; if m < reach * reach { let n = 1.0 - m.sqrt() / reach; self.map[q + 3] = (self.map[q + 3] as f64 * (1.0 - n * n * 0.7)) as u8; }
        } }
    }
    fn index(&self, x: f64, z: f64) -> Option<usize> { let (i, j) = ((x / C).floor() as i64, (z / C).floor() as i64); if i <= self.m0.0 || j <= self.m0.1 || i >= self.m0.0 + M as i64 - 1 || j >= self.m0.1 + M as i64 - 1 { None } else { Some((wrap_n(j, M) * M + wrap_n(i, M)) * 4) } }
    /// Has somebody already ridden here? 0 to 1
    pub fn packed(&self, x: f64, z: f64) -> f64 { self.index(x, z).map_or(0.0, |q| (self.map[q] as f64 / 60.0).min(1.0)) }
    /// Cut the snow with something flat held at an angle: a board on its edge, or each of two skis. The low edge goes deepest and the base slopes up from there, so a flat board
    /// leaves a wide shallow path and a board stood on its edge leaves one thin line. `foot`: which of the things on your feet this is
    pub fn press(&mut self, foot: usize, p: V3, nose: V3, cut: Cut) {
        let from = self.last[foot].unwrap_or(p); self.last[foot] = Some(p); if (p - from).len() > 4.0 { return; } let n = nose.flat().unit(); let across = v(-n.z, 0.0, n.x) * cut.side; let steps = ((p - from).len() / 0.09).ceil().max(1.0) as usize;
        let steep = cut.tan.min(1.0); let cos = 1.0 / (1.0 + cut.tan * cut.tan).sqrt(); let wide = 2.0 * cut.half * cos; let deep = cut.deep; let high = (deep - wide * cut.tan).max(0.0);                       // how deep the high edge still is
        let (inner, outer) = (0.022 + deep * mix(0.32, 0.12, steep), 0.022 + high * 0.36); let top = if high > 0.0 { wide + outer } else { deep / cut.tan }; let (berm, spread) = (((0.010 + deep * 0.36) * cut.push).min(RIM), 0.07 + deep * 0.42); let lip = deep * mix(0.42, 0.10, steep) * cut.push; let (lo, hi) = (-(inner + 0.10), top + spread + 0.03); let long = cut.long; let far = long * 1.08;
        for s in 1..=steps { let c = from.lerp(p, s as f64 / steps as f64) + across * (cut.half * cos); let r = (far * far + lo.abs().max(hi).powi(2)).sqrt(); let (x0, z0, x1, z1) = (((c.x - r) / E).floor() as i64, ((c.z - r) / E).floor() as i64, ((c.x + r) / E).ceil() as i64, ((c.z + r) / E).ceil() as i64);
            let (x0, z0, x1, z1) = (x0.max(self.f0.0), z0.max(self.f0.1), x1.min(self.f0.0 + L as i64), z1.min(self.f0.1 + L as i64)); if x0 >= x1 || z0 >= z1 { continue; } self.touched = Some(self.touched.map_or((x0, z0, x1, z1), |t| (t.0.min(x0), t.1.min(z0), t.2.max(x1), t.3.max(z1))));
            for j in z0..z1 { let dz = (j as f64 + 0.5) * E - c.z; let row = wrap_n(j, L) * L; for i in x0..x1 {
                let dx = (i as f64 + 0.5) * E - c.x; let u = -(dx * across.x + dz * across.z); if u < lo || u > hi { continue; } let a = (dx * n.x + dz * n.z).abs(); if a > far { continue; } let end = 1.0 - ease(0.80, 1.08, a / long);
                let d = end * if u < 0.0 { deep * (1.0 - ease(0.0, inner, -u)) } else if u < wide { deep - u * cut.tan } else { high * (1.0 - ease(0.0, outer, u - wide)) }; let q = row + wrap_n(i, L); let was = self.fine[q] as f64;
                if d > 0.003 { if -d < was { self.fine[q] = -d as f32; } } else if was > -0.012 { let rough = 0.62 + 0.70 * crumbs(i, j); let h = end * if u > 0.0 { berm * rough * ease(top - 0.04, top + spread * 0.38, u) * (1.0 - ease(top + spread * 0.35, top + spread, u)) } else { lip * rough * (1.0 - ease(inner + 0.02, inner + 0.08, -u)) }; if h > was { self.fine[q] = h as f32; } }
            } }
        }
    }
    /// The wide picture gets the average of the fine one, so a thin line stays a faint thin line from far away
    fn blend(&mut self) {
        let Some((x0, z0, x1, z1)) = self.touched.take() else { return }; let f = FINER as i64; let (x0, z0, x1, z1) = (x0.div_euclid(f), z0.div_euclid(f), (x1 + f - 1).div_euclid(f), (z1 + f - 1).div_euclid(f)); let (lo, hi) = ((self.f0.0 / f, self.f0.1 / f), ((self.f0.0 + L as i64) / f, (self.f0.1 + L as i64) / f)); let (x0, z0, x1, z1) = (x0.max(lo.0), z0.max(lo.1), x1.min(hi.0), z1.min(hi.1));
        for j in z0..z1 { for i in x0..x1 { let (mut down, mut up) = (0.0f32, 0.0f32); for b in 0..f { let row = wrap_n(j * f + b, L) * L; for a in 0..f { let h = self.fine[row + wrap_n(i * f + a, L)]; if h < 0.0 { down -= h; } else { up += h; } } } let n = 255.0 / (f * f) as f32; let q = (wrap_n(j, M) * M + wrap_n(i, M)) * 4; self.map[q] = (down * n / DEEP as f32).ceil().min(255.0) as u8; self.map[q + 1] = (up * n / RIM as f32).min(255.0) as u8; } }
        if x1 > x0 && z1 > z0 { self.dirty = Some((x0, z0, x1, z1)); }
    }
    /// Fine snow that came into view: what the wide picture remembers of it
    fn refine(&mut self, x: i64, z: i64, w: i64, h: i64) {
        let f = FINER as f64; let at = |m: &[u8], i: i64, j: i64| { let q = (wrap_n(j, M) * M + wrap_n(i, M)) * 4; (m[q + 1] as f32 * RIM as f32 - m[q] as f32 * DEEP as f32) / 255.0 };
        for j in z..z + h { let row = wrap_n(j, L) * L; let cz = (j as f64 + 0.5) / f - 0.5; let bz = cz.floor(); let tz = (cz - bz) as f32; let mut had = (i64::MIN, [0.0f32; 4]); for i in x..x + w { let cx = (i as f64 + 0.5) / f - 0.5; let bx = cx.floor(); let k = bx as i64; if had.0 != k { let b = bz as i64; had = (k, [at(&self.map, k, b), at(&self.map, k + 1, b), at(&self.map, k, b + 1), at(&self.map, k + 1, b + 1)]); } let [p, q, r, s] = had.1; let tx = (cx - bx) as f32; self.fine[row + wrap_n(i, L)] = (p + (q - p) * tx) * (1.0 - tz) + (r + (s - r) * tx) * tz; } } pieces(&mut self.fine_new, x, z, w, h, L);
    }
    pub fn lift(&mut self) { self.last = [None; 2]; }
    /// What changed since the last frame, for the graphics chip
    pub fn seal(&mut self) { if let Some((x0, z0, x1, z1)) = self.dirty.take() { let f = FINER as i64; let (a, b) = self.f0; let l = L as i64; let (u0, w0, u1, w1) = ((x0 * f).max(a), (z0 * f).max(b), (x1 * f).min(a + l), (z1 * f).min(b + l)); if u1 > u0 && w1 > w0 { pieces(&mut self.fine_new, u0, w0, u1 - u0, w1 - w0, L); } let (a, b) = self.m0; let (x0, z0, x1, z1) = (x0.max(a), z0.max(b), x1.min(a + M as i64), z1.min(b + M as i64)); if x1 > x0 && z1 > z0 { pieces(&mut self.map_new, x0, z0, x1 - x0, z1 - z0, M); } } }
}
