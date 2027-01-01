//! Clawd's Observatory, from the inside: a dark dome with an open roof, and a large telescope that runs from
//! close by into the distance. What it finds fills the opening, shines into the room and is mirrored in the
//! floor. For each new thing the dome turns: the wall runs past, and so do the stars. Our view stands still, so
//! what each cell sees, and the light on it, is worked out once. x is to the right, y up, z ahead.

use crate::art::{self, BODY, Rng, cell, clawd, put, spark};

/// 0xRRGGBB: night, then grey, rose, teal, gold, violet and warm in four steps each, then clay, peach, cream.
pub const COLORS: [u32; 28] = [
    0x0c0b0d, 0x232126, 0x45414a, 0x827c86, 0xd3cdd2, 0x3a1a27, 0x7c3048, 0xc4566d, 0xf7a6a8, 0x12302f, 0x1f5f59, 0x45a396, 0xaae8d6,
    0x35280f, 0x7a5a22, 0xc99a45, 0xf8e0a0, 0x271d42, 0x4f3c86, 0x8f76d0, 0xd2c2fa, 0x2c1d17, 0x593829, 0x95603f, 0xd99a66, 0xd97757,
    0xf3b67e, 0xfff1dd,
];
const GREY: u16 = 1;
const ROSE: u16 = 5;
const TEAL: u16 = 9;
const GOLD: u16 = 13;
const VIOLET: u16 = 17;
const WARM: u16 = 21;
const CLAY: u16 = 25;
const PEACH: u16 = 26;
const CREAM: u16 = 27;
const RAMP: &[u8] = b" .:-=+*#%@";

#[derive(Clone, Copy, PartialEq)]
enum What {
    Nebula,
    Bug,
    Galaxies,
    Moon,
    Comet,
    Nothing,
    Star,
    Neighbour,
}
use What::*;

/// What it is, how far away, and what Clawd says at first and later. They come in this order.
const VIEWS: [(What, [&str; 4]); 8] = [
    (Nebula, ["Eagle Nebula", "6,500 light years", "They make stars in there.", "No rush. A few million years."]),
    (Bug, ["unknown object", "distance unknown", "It's enormous. It has six legs.", "Oh. It's on the lens."]),
    (Galaxies, ["two galaxies", "290 million light years", "They're saying hello.", "It takes them half a billion years."]),
    (Moon, ["the Moon", "1.3 light seconds", "A classic.", "Somebody left a light on."]),
    (Comet, ["a comet", "4 light minutes", "It was here 76 years ago, too.", "I'll keep the kettle warm."]),
    (Nothing, ["an empty patch of sky", "no idea", "There's nothing here.", "I waited. It's full."]),
    (Star, ["a friendly star", "42 light years", "I feel like I know this one.", "It has a planet. Hello, planet."]),
    (Neighbour, ["a very small planet", "120 light years", "Somebody is looking back.", "I waved. They'll see it in 120 years."]),
];
/// When, in seconds: the dome has turned, the picture is sharp, the two lines, and the next one.
const TURNED: f32 = 6.;
const SHARP: f32 = 9.;
const FIRST: f32 = 13.;
const SECOND: f32 = 32.;
const NEXT: f32 = 52.;
const TICKS: f64 = 8.;

type V = [f32; 3];

/// Our eyes, how far we look up (radians), and how much we see.
const EYE: V = [0., 2.5, -6.2];
const UP: f32 = 0.17;
const ZOOM: f32 = 0.75;
/// The dome: how wide it is, where it sits on its wall, half of its opening, and where that begins.
const ROUND: f32 = 10.;
const WALL: f32 = 3.4;
const OPEN: f32 = 5.7;
const SILL: f32 = 4.9;
/// Where the telescope looks (radians up), and how much of the sky it sees.
const AIM: f32 = 0.455;
const SIGHT: f32 = 0.36;
/// The picture goes on a little past its edge.
const PAST: f32 = 1.35;
/// The eyepiece, the platform Clawd stands on, and the small sun of the model of the planets.
const EYEPIECE: V = [3.15, 2.05, -2.3];
const STAND: [V; 2] = [[1.95, 0., -2.9], [3.35, 1.65, -1.9]];
const SUN: V = [-3.4, 1.15, -0.2];

/// The telescope in pieces along its way: from, to, how thick, and if it's brass.
const TUBES: [(f32, f32, f32, bool); 8] = [
    (0., 0.5, 0.11, true),
    (0.45, 1.8, 0.27, false),
    (1.1, 1.3, 0.33, true),
    (1.75, 8.6, 0.6, false),
    (1.75, 2.05, 0.69, true),
    (4.6, 5.1, 0.72, true),
    (6.9, 7.05, 0.66, true),
    (8.2, 8.6, 0.74, true),
];
/// Boxes: two corners, and if it's brass.
const BOXES: [(V, V, bool); 5] = [
    (STAND[0], STAND[1], false),
    ([1.55, 0., -2.9], [1.95, 1.1, -1.9], false),
    ([1.15, 0., -2.9], [1.55, 0.55, -1.9], false),
    // The pier of the telescope and its arm.
    ([2.5, 0., 1.5], [3.9, 0.5, 2.9], true),
    ([2.75, 0.5, 1.75], [3.65, 3.5, 2.65], false),
];

/// A star of a galaxy that goes around one of two centres.
#[derive(Clone, Copy)]
struct Mote {
    at: [f32; 3],
    speed: [f32; 3],
    color: u16,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// Through the opening. `u` and `v` are a place in the picture.
    Sky,
    /// `u` and `v` are the place in the picture that is mirrored in it, or 9.
    Floor,
    /// It turns: `u` is an angle, `v` a height.
    Wall,
    Dome,
    Plain,
}

/// What one cell sees.
#[derive(Clone, Copy)]
struct Spot {
    kind: Kind,
    far: f32,
    u: f32,
    v: f32,
    /// How light the thing itself is, and the light of the lamp and of the opening that falls on it.
    tone: f32,
    warm: f32,
    cool: f32,
    /// A character and a colour of its own, if not 0.
    char: u8,
    own: u16,
}

struct Hit {
    far: f32,
    normal: V,
    tone: f32,
    own: u16,
    kind: Kind,
    u: f32,
    v: f32,
}

pub struct Art {
    pub cw: i32,
    pub ch: i32,
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<u16>,
    spots: Vec<Spot>,
    /// The picture: a light from 0 to 1 and a colour for each cell of its square.
    lens: Vec<(f32, u16)>,
    /// How many rows it is from the middle of the picture to its edge.
    reach: i32,
    craters: Vec<[f32; 3]>,
    motes: Vec<Mote>,
    hearts: [[[f32; 3]; 2]; 2],
    view: usize,
    /// Seconds since the dome began to turn.
    at: f32,
    /// How far the wall had turned before, and has to now.
    turn: [f32; 2],
    /// How much light the picture gives, and its colour.
    glow: f32,
    tint: u16,
    clock: f64,
    tick: i64,
    rng: Rng,
}

fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn along(o: V, d: V, t: f32) -> V {
    std::array::from_fn(|k| o[k] + d[k] * t)
}

fn unit(a: V) -> V {
    let long = dot(a, a).sqrt().max(1e-6);
    a.map(|c| c / long)
}

/// A fixed random number from 0 to 1 for a place.
fn hash(a: i64, b: i64) -> f32 {
    let h = a.wrapping_mul(0x1E37_79B9_7F4A_7C15).wrapping_add(b.wrapping_mul(0x42B2_AE3D_27D4_EB4F)) as u64;
    let h = (h ^ h >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    ((h ^ h >> 27).wrapping_mul(0x94D0_49BB_1331_11EB) >> 40) as f32 / (1u64 << 24) as f32
}

fn noise(x: f32, y: f32) -> f32 {
    let (i, j, f, g) = (x.floor(), y.floor(), x - x.floor(), y - y.floor());
    let at = |a: f32, b: f32| hash((i + a) as i64, (j + b) as i64);
    let (f, g) = (f * f * (3. - 2. * f), g * g * (3. - 2. * g));
    let (a, b) = (at(0., 0.) + (at(1., 0.) - at(0., 0.)) * f, at(0., 1.) + (at(1., 1.) - at(0., 1.)) * f);
    a + (b - a) * g
}

/// Noise with finer noise on it, from 0 to 1.
fn cloud(x: f32, y: f32) -> f32 {
    0.53 * noise(x, y) + 0.27 * noise(x * 2.1 + 9., y * 2.1) + 0.13 * noise(x * 4.3, y * 4.3 + 5.) + 0.07 * noise(x * 8.7, y * 8.7)
}

fn smooth(k: f32) -> f32 {
    let k = k.clamp(0., 1.);
    k * k * (3. - 2. * k)
}

/// How much of a small round light reaches a place at this distance.
fn glow(d2: f32, size: f32) -> f32 {
    (-d2 / (size * size)).exp()
}

/// The way the telescope looks.
fn aim() -> V {
    [0., AIM.sin(), AIM.cos()]
}

/// Where the sky in a direction is in the picture.
fn sight(d: V) -> (f32, f32) {
    let ahead = dot(d, aim()).max(1e-3);
    (d[0] / ahead / SIGHT, (d[1] * AIM.cos() - d[2] * AIM.sin()) / ahead / SIGHT)
}

/// The telescope and all that stands on the floor: what a ray meets first.
fn meet(o: V, d: V) -> Option<Hit> {
    let mut best: Option<Hit> = None;
    let mut keep = |far: f32, normal: V, tone: f32, own: u16, kind: Kind, u: f32, v: f32| {
        if far > 0.02 && best.as_ref().is_none_or(|b| far < b.far) {
            best = Some(Hit { far, normal, tone, own, kind, u, v });
        }
    };
    let axis = aim();
    // A small one to find things with rides on the large one.
    let finder = [(2.3, 5.4, 0.13, false), (5.1, 5.4, 0.18, true), (2.3, 2.5, 0.17, true)];
    let small = [EYEPIECE[0] - 0.55, EYEPIECE[1] + 0.66, EYEPIECE[2] - 0.3];
    for (base, &(a, b, r, brass)) in TUBES.iter().map(|t| (EYEPIECE, t)).chain(finder.iter().map(|t| (small, t))) {
        let from: V = std::array::from_fn(|k| o[k] - base[k]);
        let (fa, da) = (dot(from, axis), dot(d, axis));
        let (p, q): (V, V) = (std::array::from_fn(|k| from[k] - axis[k] * fa), std::array::from_fn(|k| d[k] - axis[k] * da));
        let (qa, qb, qc) = (dot(q, q), dot(p, q), dot(p, p) - r * r);
        let (tone, own) = if brass { (1.1, GOLD) } else { (1., CLAY) };
        let disc = qb * qb - qa * qc;
        if disc > 0. && qa > 1e-9 {
            let t = (-qb - disc.sqrt()) / qa;
            if (a..b).contains(&(fa + da * t)) {
                keep(t, unit(along(p, q, t)), tone, own, Kind::Plain, 0., 0.);
            }
        }
        // Its end, towards us.
        if da.abs() > 1e-6 {
            let t = (a - fa) / da;
            let c = along(p, q, t);
            if dot(c, c) < r * r {
                keep(t, axis.map(|c| -c), if dot(c, c) > r * r * 0.7 { 2.6 } else { 1.2 }, own, Kind::Plain, 0., 0.);
            }
        }
    }
    for &(low, high, brass) in &BOXES {
        let (mut near, mut out, mut side) = (f32::MIN, f32::MAX, 0);
        for k in 0..3 {
            let dk = if d[k].abs() < 1e-6 { 1e-6 } else { d[k] };
            let (a, b) = ((low[k] - o[k]) / dk, (high[k] - o[k]) / dk);
            if a.min(b) > near {
                (near, side) = (a.min(b), k);
            }
            out = out.min(a.max(b));
        }
        if near < out {
            let mut normal = [0.; 3];
            normal[side] = -d[side].signum();
            let p = along(o, d, near);
            // Its edges are lighter.
            let edge = (0..3).filter(|&k| k != side).any(|k| (p[k] - low[k]).min(high[k] - p[k]) < near * 0.011);
            keep(near, normal, if edge { 1.2 } else { 0.28 }, if brass { GOLD } else { 0 }, Kind::Plain, 0., 0.);
        }
    }
    best
}

impl Art {
    pub fn new(width: i32, height: i32, _bar: i32, seed: u64) -> Self {
        let (cw, ch, cols, rows) = art::grid(width, height);
        let mut rng = Rng(seed | 1);
        // A little finer than the screen, as the picture gets larger towards the top.
        let reach = ((SIGHT * ZOOM * 1.25 * rows as f32) as i32).max(2);
        let far = (reach as f32 * PAST) as i32;
        let craters = (0..26).map(|_| [rng.next() * 2. - 1.1, rng.next() * 2. - 1., 0.07 + 0.13 * rng.next().powi(2)]).collect();
        let view = (rng.next() * VIEWS.len() as f32) as usize;
        let mut art = Self {
            cw,
            ch,
            cols,
            rows,
            cells: vec![0; cols * rows],
            spots: Vec::with_capacity(cols * rows),
            lens: vec![(0., GREY); ((far * 4 + 1) * (far * 2 + 1)) as usize],
            reach,
            craters,
            motes: Vec::new(),
            hearts: [[[0.; 3]; 2]; 2],
            view,
            at: TURNED - 2.,
            turn: [0., 0.9],
            glow: 0.,
            tint: GREY,
            clock: 0.,
            tick: -1,
            rng,
        };
        for row in 0..rows as i32 {
            for col in 0..cols as i32 {
                let spot = art.trace(col, row);
                art.spots.push(spot);
            }
        }
        art.galaxies();
        art
    }

    /// Moves everything on by `dt` seconds and fills `cells`.
    pub fn step(&mut self, dt: f32) {
        self.clock += f64::from(dt);
        self.at += dt;
        if self.at >= NEXT {
            self.at = 0.;
            self.view = (self.view + 1) % VIEWS.len();
            let way = if self.rng.next() > 0.5 { 1. } else { -1. };
            let from = self.turn[1] % std::f32::consts::TAU;
            self.turn = [from, from + way * (0.9 + 0.9 * self.rng.next())];
            self.galaxies();
        }
        let tick = (self.clock * TICKS) as i64;
        if tick == self.tick {
            return;
        }
        // After a long pause the galaxies don't have to catch up.
        let passed = ((tick - self.tick) as f32 / TICKS as f32).min(0.25);
        self.tick = tick;
        if VIEWS[self.view].0 == Galaxies && self.at > TURNED {
            self.pull(passed);
        }
        self.look();
        self.shine();
        self.sky();
        self.room();
        self.planets();
        self.dust();
        self.keeper();
        self.board();
    }

    /// The angle something turning at `speed` has reached. Kept small, so it stays exact for weeks.
    fn phase(&self, speed: f64) -> f32 {
        (self.clock * speed % std::f64::consts::TAU) as f32
    }

    /// Cells to one length at a distance of one, across and down.
    fn scale(&self) -> (f32, f32) {
        let high = ZOOM * self.rows as f32;
        (high * self.ch as f32 / self.cw as f32, high)
    }

    /// The cell where a point is seen, and how far away it is.
    fn seen(&self, p: V) -> (f32, f32, f32) {
        let (wide, high) = self.scale();
        let (y, z) = (p[1] - EYE[1], p[2] - EYE[2]);
        let (up, ahead) = (y * UP.cos() - z * UP.sin(), (z * UP.cos() + y * UP.sin()).max(0.1));
        (self.cols as f32 * 0.5 + (p[0] - EYE[0]) / ahead * wide, self.rows as f32 * 0.5 - up / ahead * high, ahead)
    }

    /// What one cell sees, and the light on it.
    fn trace(&self, col: i32, row: i32) -> Spot {
        let (wide, high) = self.scale();
        let (x, y) = ((col as f32 + 0.5 - self.cols as f32 * 0.5) / wide, (self.rows as f32 * 0.5 - row as f32 - 0.5) / high);
        let d = [x, UP.sin() + y * UP.cos(), UP.cos() - y * UP.sin()];
        let mut hit = meet(EYE, d);
        let mut char = 0;
        // The shell around us: the floor, the wall, the gallery on it, the dome.
        let rod = |half: f32, t: f32| half.max(t / wide * 0.55);
        let mut shell = |far: f32, normal: V, tone: f32, own: u16, kind: Kind, u: f32, v: f32, c: u8| {
            if hit.as_ref().is_none_or(|h| far < h.far) {
                hit = Some(Hit { far, normal, tone, own, kind, u, v });
                char = c;
            }
        };
        let a = d[0] * d[0] + d[2] * d[2];
        let round = |r: f32| {
            let b = EYE[0] * d[0] + EYE[2] * d[2];
            (-b + (b * b - a * (EYE[0] * EYE[0] + EYE[2] * EYE[2] - r * r)).sqrt()) / a
        };
        // The gallery: a ledge, and a rail on thin posts.
        let t = round(8.7);
        let p = along(EYE, d, t);
        let angle = p[0].atan2(p[2]);
        if (WALL - 0.2..WALL + 0.12).contains(&p[1]) {
            shell(t, [-p[0] / 8.7, 0., -p[2] / 8.7], 1.5, GOLD, Kind::Plain, 0., 0., b'=');
        } else if (WALL + 0.12..WALL + 1.).contains(&p[1]) {
            let post = (angle * 8.7 / 0.9).rem_euclid(1.) < rod(0.05, t) / 0.9 * 2.;
            if p[1] > WALL + 1. - (t / high).max(0.08) {
                shell(t, [0., 1., 0.], 1.5, GOLD, Kind::Plain, 0., 0., b'-');
            } else if post {
                shell(t, [-p[0] / 8.7, 0., -p[2] / 8.7], 1.1, GOLD, Kind::Plain, 0., 0., b'|');
            }
        }
        if d[1] < 0. {
            let t = -EYE[1] / d[1];
            let p = along(EYE, d, t);
            let r = p[0].hypot(p[2]);
            if r < ROUND {
                // Rings and rays are laid into it.
                let ring = [2.2f32, 2.6, 5.6, 7.4].iter().any(|k| (r - k).abs() < 0.03 + t / high * 0.18);
                let ray = (r > 2.6 && r < 5.6) && ((p[0].atan2(p[2]) / std::f32::consts::TAU * 16. + 0.5).rem_euclid(1.) - 0.5).abs() * r < 0.06 * (6. - r);
                let check = ((p[0] / 1.1).floor() + (p[2] / 1.1).floor()).rem_euclid(2.);
                let back = [d[0], -d[1], d[2]];
                let (u, v) = if self.opens(p, back) { sight(back) } else { (9., 9.) };
                shell(t, [0., 1., 0.], if ring || ray { 1. } else { 0.35 + 0.2 * check }, if ring || ray { GOLD } else { 0 }, Kind::Floor, u, v, 0);
            }
        }
        let t = round(ROUND);
        let p = along(EYE, d, t);
        if (0. ..WALL).contains(&p[1]) {
            shell(t, [-p[0] / ROUND, 0., -p[2] / ROUND], 1., 0, Kind::Wall, p[0].atan2(p[2]), p[1], 0);
        }
        // The dome above, with ribs that meet at the top.
        let o = [EYE[0], EYE[1] - WALL, EYE[2]];
        let b = dot(o, d);
        let dd = dot(d, d);
        let t = (-b + (b * b - dd * (dot(o, o) - ROUND * ROUND)).sqrt()) / dd;
        let p = along(EYE, d, t);
        if p[1] >= WALL {
            let n = [-p[0] / ROUND, -(p[1] - WALL) / ROUND, -p[2] / ROUND];
            let open = p[2] > -2.5 && p[1] > SILL;
            if open && p[0].abs() < OPEN {
                let (u, v) = sight(d);
                shell(t, n, 1., 0, Kind::Sky, u, v, 0);
            } else if open && p[0].abs() < OPEN + 0.55 {
                // The rails that the shutters run on.
                let rung = (p[2].atan2(p[1]) * 16.).rem_euclid(1.) < 0.25;
                let edge = p[0].abs() < OPEN + rod(0.12, t);
                shell(t, n, if edge { 2.6 } else if rung { 1.6 } else { 0.7 }, GOLD, Kind::Plain, 0., 0., if edge { b'#' } else { 0 });
            } else {
                let r = p[0].hypot(p[2]);
                let rib = ((p[0].atan2(p[2]) / std::f32::consts::TAU * 28.).rem_euclid(1.) - 0.5).abs() > 0.5 - rod(0.1, t) / (r * 0.2244).max(0.3);
                let lift = ((p[1] - WALL) / ROUND).clamp(0., 1.).asin();
                let ring = (lift * 7.).rem_euclid(1.) < t / high * 0.75;
                shell(t, n, if rib { 2. } else if ring { 1.2 } else { 0.45 + 0.2 * hash((p[0].atan2(p[2]) * 4.456 + 90.) as i64, (lift * 7.) as i64) }, 0, Kind::Dome, 0., 0., 0);
            }
        }
        let Some(h) = hit else {
            return Spot { kind: Kind::Plain, far: 99., u: 9., v: 9., tone: 0., warm: 0., cool: 0., char: b' ', own: 0 };
        };
        let p = along(EYE, d, h.far * 0.999);
        // Light from a place, if nothing is in its way.
        let light = |from: V, power: f32, soft: f32| {
            let to: V = std::array::from_fn(|k| from[k] - p[k]);
            let d2 = dot(to, to);
            let facing = dot(to, h.normal) / d2.sqrt().max(0.1);
            if facing <= 0. || meet(along(p, h.normal, 0.03), to).is_some_and(|m| m.far < 1.) { 0. } else { power * facing / (soft + d2) }
        };
        // A lamp behind us shines on the telescope and the things around it, not on the room.
        let key = if h.kind == Kind::Plain && char == 0 && h.far < 14. && p[0].abs() < 7. && p[0].hypot(p[2]) < 9.2 { 0.85 * dot(h.normal, unit([-0.5, 0.55, -0.67])).max(0.).powf(1.3) + 0.05 } else { 0. };
        let warm = key + light(SUN, 6., 3.).min(0.55);
        // The opening is large, so its shadows are soft.
        let cool = [[-3.4, 9., 6.6], [0., 11., 5.5], [3.4, 9., 6.6], [0., 8., 8.2]].iter().map(|&f| light(f, 17., 12.)).sum::<f32>();
        Spot { kind: h.kind, far: dot(along([0.; 3], d, h.far), [0., UP.sin(), UP.cos()]), u: h.u, v: h.v, tone: h.tone, warm, cool, char, own: h.own }
    }

    /// Whether a ray from inside goes out through the opening.
    fn opens(&self, from: V, d: V) -> bool {
        let o = [from[0], from[1] - WALL, from[2]];
        let (b, dd) = (dot(o, d), dot(d, d));
        let t = (-b + (b * b - dd * (dot(o, o) - ROUND * ROUND)).max(0.).sqrt()) / dd;
        let p = along(from, d, t);
        p[2] > -2.5 && p[1] > SILL && p[0].abs() < OPEN && meet(from, d).is_none()
    }

    /// How much light the whole picture gives, and in which colour.
    fn shine(&mut self) {
        let mut sums = [0f32; 7];
        for &(light, color) in &self.lens {
            sums[if color >= CLAY { 5 } else { (color as usize - 1) / 4 }] += light.min(1.);
        }
        // Grey is only for what has no colour at all.
        sums[0] *= 0.5;
        let all = sums.iter().sum::<f32>() / self.lens.len() as f32;
        let best = (0..7).fold(0, |b, k| if sums[k] > sums[b] { k } else { b });
        let to = if self.at < TURNED { 0.06 } else { (0.28 + all * 2.8).min(1.) * smooth((self.at - TURNED) / 2.5) };
        self.glow += (to - self.glow) * 0.12;
        if self.at < TURNED || self.at > SHARP - 1. {
            self.tint = if self.at < TURNED { self.tint } else { best as u16 * 4 + 1 };
        }
    }

    /// The light and colour of the picture at a place in it, as it is now: running past, blurred, or sharp.
    fn image(&self, u: f32, v: f32) -> (f32, u16) {
        let far = (self.reach as f32 * PAST) as i32;
        let (col, row) = ((u * self.reach as f32 * 2.).round() as i32, (-v * self.reach as f32).round() as i32);
        let t = self.at;
        if t < TURNED {
            // Stars run past while the dome turns.
            let speed = smooth(t / 1.5) * smooth((TURNED - t) / 1.5);
            let x = i64::from(col) + (t * 50.) as i64;
            let hit = (0..1 + (speed * 12.) as i64).any(|k| hash(x - k, i64::from(row) + 900) > 0.993);
            return (if hit { 0.45 } else { 0. }, GREY);
        }
        let blur = 1. - smooth((t - TURNED) / (SHARP - TURNED));
        let (dx, dy) = if blur > 0.03 {
            // Out of focus, each place gets its light from somewhere close.
            let k = blur * self.reach as f32 * 0.3;
            ((hash(i64::from(col), i64::from(row)) - 0.5) * k * 4., (hash(i64::from(row), i64::from(col) + 400) - 0.5) * k * 2.)
        } else {
            (0., 0.)
        };
        let (x, y) = (col + dx as i32, row + dy as i32);
        if x.abs() > far * 2 || y.abs() > far {
            return (0., GREY);
        }
        let (light, color) = self.lens[((y + far) * (far * 4 + 1) + x + far * 2) as usize];
        (light * smooth((t - TURNED + 0.3) / 1.5), color)
    }

    /// What is seen through the opening.
    fn sky(&mut self) {
        for i in 0..self.cells.len() {
            let s = self.spots[i];
            if s.kind != Kind::Sky {
                continue;
            }
            let (light, color) = self.image(s.u, s.v);
            // The edge of what the telescope sees, and a mark on each side.
            let r = s.u.hypot(s.v);
            let edge = (r - 1.08).abs() < 0.5 / self.reach as f32 && (s.v.atan2(s.u) * 14.).rem_euclid(1.) < 0.4;
            let char = RAMP[(light * 9.).clamp(0., 9.) as usize];
            self.cells[i] = if edge && light < 0.3 {
                cell(b'.', GOLD + 1)
            } else if color == CLAY {
                cell(char, if light > 0.85 { CREAM } else if light > 0.68 { PEACH } else { CLAY })
            } else {
                cell(char, color + (light * 4.4).clamp(0., 3.) as u16)
            };
        }
        if VIEWS[self.view].0 == Neighbour && self.at > SHARP - 1. {
            self.greet();
        }
    }

    /// The one who looks back, with a telescope of its own.
    fn greet(&mut self) {
        let (x, y, _) = self.seen(along(EYE, aim(), 50.));
        let (x, y) = (x as i32 - 15, y as i32 + self.reach * 3 / 10 - 5);
        let up = self.tick % 8 < 4;
        clawd(&mut self.cells, self.cols, x, y, None, self.clock % 4.1 < 0.17, (TEAL + 2, TEAL + 3));
        if self.at > SECOND {
            put(&mut self.cells, self.cols, b"#", x + 16 + i32::from(!up), y + i32::from(!up), TEAL + 2);
        }
        for (k, line) in [r"        __", r"    __-- @)", r" --    _--", r"  \_--", r"  /|\", r" / | \"].into_iter().enumerate() {
            put(&mut self.cells, self.cols, line.trim_start().as_bytes(), x + 20 + (line.len() - line.trim_start().len()) as i32, y - 1 + k as i32, VIOLET + 2);
        }
        if self.tick % 24 < 3 {
            put(&mut self.cells, self.cols, b"*", x + 29, y, CREAM);
        }
    }

    /// How far the wall has turned.
    fn turned(&self) -> f32 {
        self.turn[0] + (self.turn[1] - self.turn[0]) * smooth(self.at / TURNED)
    }

    /// The room, in the light of the lamp and of the picture.
    fn room(&mut self) {
        let turn = self.turned();
        let flicker = 1. + 0.05 * self.phase(2.3).sin() * self.phase(0.7).sin();
        for i in 0..self.cells.len() {
            let s = self.spots[i];
            if s.kind == Kind::Sky {
                continue;
            }
            let (mut tone, mut own, mut char, mut warm) = (s.tone, s.own, s.char, s.warm * flicker);
            match s.kind {
                Kind::Wall => (tone, own, char, warm) = wall(s.u + turn, s.v, warm),
                Kind::Dome => warm *= 0.5,
                _ => {}
            }
            let cool = s.cool * self.glow;
            let light = (warm + cool) * tone;
            let base = if cool > warm * 0.9 { self.tint } else if own != 0 { own } else { WARM };
            let grain = hash(i as i64, 9) - 0.5;
            let mut out = if light < 0.07 {
                cell(if char != 0 && tone > 1. { char } else if light + grain * 0.06 > 0.035 { b'.' } else { b' ' }, GREY)
            } else {
                let char = if char != 0 {
                    char
                } else if s.kind == Kind::Dome && tone < 1. {
                    // The plates of the dome are calm, so that only its ribs are seen.
                    b".::-"[(light * 9.).min(3.) as usize]
                } else {
                    RAMP[(1.2 + light * 8. + grain * 0.9).clamp(1., 8.) as usize]
                };
                let step = (light * 3.6 + grain * 0.3).clamp(0., 3.) as u16;
                cell(char, if base == CLAY { [WARM + 1, WARM + 2, CLAY, PEACH][step as usize] } else { base + if s.kind == Kind::Dome { step.min(2) } else { step } })
            };
            if s.kind == Kind::Floor && s.u < 9. {
                // The floor is polished: it gives some of the picture back.
                let wave = 0.02 * (s.v * 60. + self.phase(0.8)).sin();
                let (shown, color) = self.image(s.u + wave, s.v);
                let shown = shown * (0.75 + 0.2 * grain);
                if shown > light * 0.8 && shown > 0.06 {
                    let color = if color >= CLAY { WARM + 1 } else { color };
                    out = cell(RAMP[(shown * 9.).clamp(1., 9.) as usize], color + ((shown * 3.6) as u16).min(2));
                }
            }
            self.cells[i] = out;
        }
    }

    /// Draws one character at a distance, behind what is nearer.
    fn dot(&mut self, char: u8, x: f32, y: f32, far: f32, color: u16) {
        let (x, y) = (x.floor(), y.floor());
        if x >= 0. && y >= 0. && x < self.cols as f32 && y < self.rows as f32 {
            let i = y as usize * self.cols + x as usize;
            if self.spots[i].far > far {
                self.cells[i] = cell(char, color);
            }
        }
    }

    fn line(&mut self, a: V, b: V, color: u16) {
        let (p, q) = (self.seen(a), self.seen(b));
        let (dx, dy) = (q.0 - p.0, q.1 - p.1);
        let n = dx.abs().max(dy.abs()).clamp(1., 400.) as i32;
        let char = if dy.abs() > dx.abs() { b'|' } else if dy.abs() * 3. > dx.abs() { if dx * dy > 0. { b'\\' } else { b'/' } } else { b'-' };
        for i in 0..=n {
            let k = i as f32 / n as f32;
            self.dot(char, p.0 + dx * k, p.1 + dy * k, p.2 + (q.2 - p.2) * k, color);
        }
    }

    /// The model of the planets close to us: a small sun, which is the Claude spark, and brass rings that carry the rest.
    fn planets(&mut self) {
        let (wide, high) = self.scale();
        let orbit = |r: f32, a: f32| [SUN[0] + r * a.cos(), SUN[1], SUN[2] + r * a.sin()];
        self.line([SUN[0], 0., SUN[2]], [SUN[0], SUN[1] - 0.3, SUN[2]], GOLD + 2);
        // How far from the sun, how fast, how large, and the colour.
        let all = [(0.95, 0.23, 0.1, GREY), (1.3, 0.15, 0.16, ROSE), (1.7, 0.1, 0.19, TEAL), (2.2, 0.06, 0.32, GOLD), (2.75, 0.037, 0.24, VIOLET)];
        for (r, ..) in all {
            for i in 0..150 {
                let (x, y, far) = self.seen(orbit(r, i as f32 * 0.04189));
                if far > 0.8 {
                    self.dot(b'.', x, y, far, if far < 5.6 { GOLD + 2 } else { GOLD + 1 });
                }
            }
        }
        // From far to near, with the sun in between.
        let mut order = all.map(|(r, speed, size, color)| {
            let at = orbit(r, self.phase(speed) + r * 2.4);
            (at, size, color)
        });
        order.sort_by(|a, b| b.0[2].total_cmp(&a.0[2]));
        let mut sun = false;
        for (at, size, color) in order {
            if !sun && at[2] < SUN[2] {
                sun = true;
                self.sun();
            }
            let (cx, cy, far) = self.seen(at);
            if far < 0.9 {
                continue;
            }
            let (a, b) = (size / far * wide, size / far * high);
            let to = unit(std::array::from_fn(|k| SUN[k] - at[k]));
            for dy in -(b as i32) - 1..=b as i32 + 1 {
                for dx in -(a as i32 * 2) - 1..=a as i32 * 2 + 1 {
                    let (x, y) = (dx as f32 / a.max(0.6), -dy as f32 / b.max(0.6));
                    let d = 1. - x * x - y * y;
                    if d > 0. {
                        let light = (x * to[0] + y * to[1] - d.sqrt() * to[2]).max(0.) + 0.12;
                        let band = if color == GOLD && (y * 3.5).rem_euclid(1.) < 0.4 { 0.7 } else { 1. };
                        self.dot(RAMP[(2. + light * band * 7.).min(9.) as usize], cx + dx as f32, cy + dy as f32, far, color + ((light * band * 3.9) as u16).min(3));
                    } else if color == VIOLET && y.abs() < 0.22 && (1.25..1.9).contains(&x.abs()) {
                        // One has a ring.
                        self.dot(b'-', cx + dx as f32, cy + dy as f32, far, VIOLET + 2);
                    }
                }
            }
        }
        if !sun {
            self.sun();
        }
    }

    fn sun(&mut self) {
        let (wide, high) = self.scale();
        let (cx, cy, far) = self.seen(SUN);
        let (a, b) = (0.62 / far * wide, 0.62 / far * high);
        for dy in -(b * 2.2) as i32..=(b * 2.2) as i32 {
            for dx in -(a * 2.2) as i32..=(a * 2.2) as i32 {
                let (x, y) = (dx as f32 / a, dy as f32 / b);
                let (gap, r) = (spark(x, y, self.phase(0.13), 1. + 0.03 * self.phase(1.1).sin()).0, x.hypot(y));
                if gap < 0.04 {
                    let hot = 1.15 - 0.75 * r;
                    let color = if hot > 0.72 { CREAM } else if hot > 0.5 { PEACH } else { CLAY };
                    self.dot(BODY[(hot * 5.).clamp(0., 5.) as usize], cx + dx as f32, cy + dy as f32, far, color);
                } else if hash(i64::from(dx), i64::from(dy) + 50) > 0.4 + 0.3 * r {
                    self.dot(b'.', cx + dx as f32, cy + dy as f32, far, WARM + 2);
                }
            }
        }
    }

    /// Dust in the air, in the light from above.
    fn dust(&mut self) {
        for i in 0..46 {
            let own = |k: i64| hash(i, k + 700);
            let fall = ((self.clock * (0.01 + 0.015 * f64::from(own(0))) + f64::from(own(1))) % 1.) as f32;
            let sway = self.phase(0.1 + 0.1 * f64::from((own(2) * 8.).floor())).sin();
            let p = [-4. + 8. * own(3) + 0.3 * sway, 6.5 * (1. - fall), -4. + 10. * own(4)];
            let (x, y, far) = self.seen(p);
            let near = far < 4.;
            let color = if self.glow > 0.3 { self.tint + 1 + u16::from(near) } else { GREY + 1 };
            self.dot(if near { b'*' } else { b'.' }, x, y, far, color);
        }
    }

    /// Clawd on the platform, with an eye at the glass. It walks while the dome turns.
    fn keeper(&mut self) {
        let (left, top, _) = self.seen([STAND[0][0], STAND[1][1], -2.45]);
        let (right, _, _) = self.seen([STAND[1][0], STAND[1][1], -2.45]);
        let (x, y) = (((left + right) / 2.) as i32 - 5, top as i32 - 5);
        for row in y..y + 4 {
            put(&mut self.cells, self.cols, b"            ", x + 3, row, 0);
        }
        let step = (self.at < TURNED).then_some((self.tick / 3) as usize);
        clawd(&mut self.cells, self.cols, x, y, step, self.clock % 5.3 < 0.17, (CLAY, CREAM));
        // Something warm to drink, on the lower step.
        let (x, y, _) = self.seen([1.75, 1.1, -2.6]);
        let (x, y) = (x as i32 - 2, y as i32 - 1);
        put(&mut self.cells, self.cols, b"c[_]", x, y, PEACH);
        for k in 0..3 {
            if (self.tick / 3 + k) % 4 != 0 {
                put(&mut self.cells, self.cols, if (self.tick / 4 + k) % 2 == 0 { b"(" } else { b")" }, x + 2, y - 1 - k as i32, GREY + 2);
            }
        }
    }

    /// A blackboard on the floor: the name of it, how far it is, and what Clawd says.
    fn board(&mut self) {
        const WIDE: i32 = 44;
        let (what, [name, far, first, second]) = VIEWS[self.view];
        let (left, top) = ((self.cols as f32 * 0.475) as i32 - WIDE / 2, self.rows as i32 - 13);
        for y in 0..7 {
            let edge = y == 0 || y == 6;
            let line: Vec<u8> = (0..WIDE).map(|x| if edge { b'=' } else if x == 0 || x == WIDE - 1 { b'|' } else { b' ' }).collect();
            put(&mut self.cells, self.cols, &line, left, top + y, WARM + 2);
        }
        for y in 7..9 {
            put(&mut self.cells, self.cols, b"//", left + 5 - y + 7, top + y, WARM + 1);
            put(&mut self.cells, self.cols, b"\\\\", left + WIDE - 7 + y - 7, top + y, WARM + 1);
        }
        let typed = |text: &str, from: f32, t: f32| (((t - from) * 14.).max(0.) as usize).min(text.len());
        let mut line = |text: &str, n: usize, y: i32, color: u16| put(&mut self.cells, self.cols, &text.as_bytes()[..n], left + 3, top + y, color);
        let t = self.at;
        if t < TURNED {
            line("turning...", 10, 1, GREY + 2);
            return;
        }
        // In the end it's no mystery.
        let (name, far) = match what {
            Bug if t > SECOND => ("a bug", "0.00 light years"),
            Nothing if t > SECOND => ("70 galaxies", "13 billion light years"),
            _ => (name, far),
        };
        line(name, typed(name, SHARP, t), 1, CREAM);
        line(far, typed(far, SHARP + 1.5, t), 2, GREY + 2);
        let (text, from) = if t < SECOND { (first, FIRST) } else { (second, SECOND) };
        line(text, typed(text, from, t), 4, CLAY);
    }

    /// Two discs of stars, on their way to each other.
    fn galaxies(&mut self) {
        self.motes.clear();
        if VIEWS[self.view].0 != Galaxies {
            return;
        }
        self.hearts = [[[-0.62, -0.3, 0.], [0.036, 0.008, 0.]], [[0.62, 0.3, 0.1], [-0.036, -0.008, 0.]]];
        for i in 0..2_200 {
            let k = usize::from(i % 5 > 2);
            let r = 0.05 + 0.3 * self.rng.next().sqrt() * if k == 0 { 1. } else { 0.8 };
            let arm = (i % 2) as f32 * std::f32::consts::PI;
            // Two arms, and some stars in between.
            let a = if i % 7 < 5 { arm + 1.1 * (r * 9.).ln() * 1.9 + (self.rng.next() - 0.5) * 0.9 } else { self.rng.next() * std::f32::consts::TAU };
            let v = (PULL * r * r / (r * r + SOFT).powf(1.5)).sqrt();
            // Each lies in its own plane.
            let (lean, roll) = if k == 0 { (0.9f32, 0.3f32) } else { (-1.0, -0.7) };
            let place = |x: f32, y: f32| {
                let (y, z) = (y * lean.cos(), y * lean.sin());
                [x * roll.cos() - y * roll.sin(), x * roll.sin() + y * roll.cos(), z]
            };
            let (sin, cos) = a.sin_cos();
            let (p, q) = (place(r * cos, r * sin), place(-v * sin, v * cos));
            let heart = self.hearts[k];
            let color = if r < 0.12 { GOLD } else if k == 0 { ROSE } else { TEAL };
            self.motes.push(Mote { at: std::array::from_fn(|j| heart[0][j] + p[j]), speed: std::array::from_fn(|j| heart[1][j] + q[j]), color });
        }
    }

    /// Lets the two centres pull on each other and on every star. The stars weigh nothing.
    fn pull(&mut self, dt: f32) {
        let toward = |p: [f32; 3], h: [f32; 3]| {
            let d: [f32; 3] = std::array::from_fn(|j| h[j] - p[j]);
            let k = PULL / (d.iter().map(|c| c * c).sum::<f32>() + SOFT).powf(1.5);
            d.map(|c| c * k)
        };
        for _ in 0..2 {
            let dt = dt * 0.5;
            let [a, b] = [self.hearts[0][0], self.hearts[1][0]];
            for m in &mut self.motes {
                let (f, g) = (toward(m.at, a), toward(m.at, b));
                for j in 0..3 {
                    m.speed[j] += (f[j] + g[j]) * dt;
                    m.at[j] += m.speed[j] * dt;
                }
            }
            // Close by, they lose speed to all the stars, and stay together in the end.
            let (f, g) = (toward(a, b), toward(b, a));
            let drag = 0.55 * dt * glow((0..3).map(|j| (a[j] - b[j]).powi(2)).sum(), 0.42);
            for j in 0..3 {
                let way = self.hearts[1][1][j] - self.hearts[0][1][j];
                self.hearts[0][1][j] += way * drag;
                self.hearts[1][1][j] -= way * drag;
                self.hearts[0][1][j] += f[j] * dt;
                self.hearts[1][1][j] += g[j] * dt;
                self.hearts[0][0][j] += self.hearts[0][1][j] * dt;
                self.hearts[1][0][j] += self.hearts[1][1][j] * dt;
            }
        }
    }

    /// Fills the picture.
    fn look(&mut self) {
        let (size, what, t) = (self.reach as f32, VIEWS[self.view].0, self.at - TURNED);
        let far = (size * PAST) as i32;
        let wide = (far * 4 + 1) as usize;
        if what == Galaxies {
            self.lens.fill((0., GREY));
            for m in &self.motes {
                let (x, y) = ((m.at[0] * size * 2.) as i32 + far * 2, far - (m.at[1] * size) as i32);
                if x >= 0 && x < wide as i32 && y >= 0 && y <= far * 2 {
                    let spot = &mut self.lens[y as usize * wide + x as usize];
                    *spot = (spot.0 + 0.24, if spot.0 > 0.5 { spot.1 } else { m.color });
                }
            }
        } else if self.at < TURNED || self.tick % 2 != 0 {
            return;
        }
        let hearts = self.hearts;
        for row in 0..=far * 2 {
            for col in 0..=far * 4 {
                let (x, y) = ((col - far * 2) as f32 / size / 2., (far - row) as f32 / size);
                let i = row as usize * wide + col as usize;
                let own = hash(i as i64, self.view as i64 + 60);
                let star = if own > 0.985 { (0.25 + 40. * (own - 0.985), GREY) } else { (0., GREY) };
                self.lens[i] = match what {
                    Galaxies => {
                        let (light, color) = self.lens[i];
                        let core: f32 = hearts.iter().map(|h| glow((x - h[0][0]).powi(2) + (y - h[0][1]).powi(2), 0.055)).sum();
                        if core > 0.2 { (light + core, GOLD) } else if light > 0. { (light.min(1.), color) } else { (star.0 * 0.6, GREY) }
                    }
                    Nebula => nebula(x, y, t, star),
                    Moon => self.moon(x, y, t, star),
                    Comet => comet(x, y, t, star),
                    Star => self.star(x, y, t, star),
                    Nothing => nothing(x, y, t),
                    Bug => self.bug(x, y, star),
                    Neighbour => neighbour(x, y, star),
                };
            }
        }
    }

    /// A ball with dark seas and bright craters. The night side is almost black.
    fn moon(&self, x: f32, y: f32, t: f32, star: (f32, u16)) -> (f32, u16) {
        let (x, y) = (x / 0.86, y / 0.86);
        let z2 = 1. - x * x - y * y;
        if z2 < 0. {
            return star;
        }
        if t > SECOND - TURNED - 1. && (x - 0.52).abs() < 0.02 && (y + 0.12).abs() < 0.026 {
            return (1., GOLD);
        }
        let z = z2.sqrt();
        // Places on it, as on a map, so that it looks round at the edge.
        let (px, py) = (x / (0.55 + 0.45 * z), y / (0.55 + 0.45 * z));
        let sea = smooth((cloud(px * 1.5 + 8.3, py * 1.5 + 1.) - 0.47) * 9.) * smooth((1.1 - px.hypot(py - 0.15)) * 3.);
        let (mut tone, mut nx, mut ny) = (0.74 - 0.42 * sea + 0.2 * (noise(px * 13., py * 13.) - 0.5), x, y);
        for &[cx, cy, r] in &self.craters {
            let (dx, dy) = ((px - cx) / r, (py - cy) / r);
            let d2 = dx * dx + dy * dy;
            if d2 < 1.7 {
                // A bowl inside, a bright wall around it.
                let d = d2.sqrt();
                let slope = if d < 0.9 { -0.75 * d } else { 0.6 * (1.3 - d).max(0.) * 2.5 };
                (nx, ny) = (nx + slope * dx, ny + slope * dy);
                tone += if (0.75..1.15).contains(&d) { 0.22 } else if d < 0.75 { -0.12 } else { 0. };
            }
        }
        let light = tone * smooth((0.72 * z - 0.66 * nx + 0.28 * ny) * 1.25 + 0.06);
        (light.max(0.045 + 0.05 * tone), GREY)
    }

    /// The Claude spark as a sun, and a planet that goes past it.
    fn star(&self, x: f32, y: f32, t: f32, star: (f32, u16)) -> (f32, u16) {
        let (px, py) = ((t - 26.) * 0.07, 0.12 - (t - 26.) * 0.008);
        let d = (x - px).hypot(y - py);
        if d < 0.1 {
            let edge = d > 0.07 && x < px;
            return (if edge { 0.45 } else { 0.08 }, TEAL);
        }
        let r = x.hypot(y);
        let (gap, _) = spark(x / 0.56, y / 0.56, self.phase(0.05), 1. + 0.03 * self.phase(0.9).sin());
        if gap < 0.03 {
            return (1.15 - 0.95 * r, CLAY);
        }
        let angle = y.atan2(x);
        let flame = noise(angle * 5. + 20., r * 4. - t * 0.35);
        let light = (1.05 - r) * 0.85 * flame * flame + 0.24 * glow(gap * gap, 0.14);
        if light > star.0 { (light, if r < 0.55 { GOLD } else { WARM }) } else { star }
    }

    /// It sits on the glass, so it's big, dark and out of scale.
    fn bug(&self, x: f32, y: f32, star: (f32, u16)) -> (f32, u16) {
        let gone = smooth((self.at - SECOND - 5.) / 2.);
        // The cloth wipes from left to right.
        let wipe = (self.at - SECOND - 3.5) * 0.9 - 1.3;
        let cloth = x - wipe - 0.16 * (y * 3.).sin();
        if (-0.3..0.).contains(&cloth) {
            return (0.3 + 0.3 * noise(x * 20., y * 9.), if (y * 6. + x * 6.).rem_euclid(1.) < 0.3 { CLAY - 4 } else { ROSE });
        }
        if gone >= 1. || cloth < 0. {
            return (star.0 * 1.4, star.1);
        }
        let (walk, sway) = (self.phase(0.21).sin(), self.phase(0.13).sin());
        let (sin, cos) = (0.5 + 0.35 * sway).sin_cos();
        let (dx, dy) = (x - 0.2 * walk, y - 0.12 * sway);
        let (u, v) = (dx * cos + dy * sin, dy * cos - dx * sin);
        // A head, a chest and a back, each round.
        let mut best = (0., 0);
        for (k, (at, a, b)) in [(0.47, 0.11, 0.12), (0.24, 0.16, 0.16), (-0.2, 0.34, 0.24)].into_iter().enumerate() {
            let d = ((u - at) / a).powi(2) + (v / b).powi(2);
            if d < 1. {
                best = ((1. - d).sqrt(), k + 1);
            }
        }
        if best.1 > 0 {
            let split = best.1 == 3 && v.abs() < 0.012;
            let eye = best.1 == 1 && (u - 0.52).abs() < 0.035 && (v.abs() - 0.06).abs() < 0.03;
            let light = 0.16 + 0.6 * (best.0 * (0.7 + 0.8 * v / 0.24)).max(0.);
            return if eye { (1., GREY) } else if split { (0.05, WARM) } else { (light, if best.1 == 3 && noise(u * 11., v.abs() * 11.) > 0.66 { GOLD } else { WARM }) };
        }
        for k in 0..3 {
            let side = v.signum();
            let swing = 0.07 * (self.phase(5.) + k as f32 * 2.1 + side).sin() * f32::from(walk.abs() < 0.93);
            let root = 0.33 - 0.13 * k as f32;
            let lean = [0.3, 0., -0.34][k] + swing;
            let knee = [root + lean * 0.7, 0.36];
            let foot = [root + lean * 1.7, 0.62];
            for (p, q) in [([root, 0.1], knee), (knee, foot)] {
                let (ax, ay) = (q[0] - p[0], q[1] - p[1]);
                let h = (((u - p[0]) * ax + (v.abs() - p[1]) * ay) / (ax * ax + ay * ay)).clamp(0., 1.);
                if (u - p[0] - ax * h).hypot(v.abs() - p[1] - ay * h) < 0.024 {
                    return (0.5, WARM);
                }
            }
        }
        // Feelers.
        let bend = 0.07 + (u - 0.55) * 0.55 + 0.03 * (self.phase(2.) + v.signum()).sin();
        if (0.55..0.85).contains(&u) && (v.abs() - bend).abs() < 0.018 { (0.45, WARM) } else { (star.0 * 0.7, star.1) }
    }
}

/// The wall at an angle and a height: shelves, a door, charts of the sky, and lamps in between.
/// How light it is, a colour and a character of its own, and the light of the lamps with it.
fn wall(angle: f32, high: f32, warm: f32) -> (f32, u16, u8, f32) {
    let turn = (angle / std::f32::consts::TAU).rem_euclid(1.) * 18.;
    let (part, at) = (turn as i64, turn.fract());
    let lamp = (turn + 0.5).fract() - 0.5;
    let light = warm + 0.07 + 0.7 * glow(lamp * lamp * 9. + (high - 2.5).powi(2), 0.7);
    if lamp.abs() < 0.05 {
        // A pillar with a lamp on it.
        return if (2.3..2.75).contains(&high) { (1., GOLD, b'@', 1.) } else { (1.2, 0, b'|', light) };
    }
    match part % 6 {
        // A door, with a round window.
        2 => {
            let (x, y) = ((at - 0.5) * 3.49, high - 1.9);
            if x.abs() > 0.85 || high > 2.7 { (0.45, 0, 0, light) } else if x.hypot(y) < 0.36 { (1., TEAL, b'#', 0.5) } else if x.abs() > 0.72 { (1.2, 0, b'|', light) } else { (0.75, 0, 0, light) }
        }
        // A chart with a few stars.
        4 => {
            if !(0.16..0.84).contains(&at) || !(0.8..2.8).contains(&high) {
                (0.45, 0, 0, light)
            } else if hash((at * 22.) as i64, (high * 3.) as i64 + part) > 0.86 {
                (1., GREY, b'*', 0.75)
            } else {
                (0.35, TEAL, 0, light + 0.2)
            }
        }
        // Books. Each shelf has blocks of one colour.
        _ => {
            let shelf = high / 0.62;
            if shelf.fract() < 0.16 {
                return (0.7, 0, b'_', light);
            }
            let own = hash(part * 40 + (at * 7.) as i64, shelf as i64);
            let color = [0, 0, 0, ROSE, 0, 0, TEAL, 0][(own * 8.) as usize];
            (if own < 0.15 { 0.1 } else { 0.4 + 0.4 * own }, color, if own > 0.15 && light > 0.3 { b'|' } else { 0 }, light)
        }
    }
}

/// How hard a galaxy pulls, and how soft its middle is.
const PULL: f32 = 0.0034;
const SOFT: f32 = 0.0016;

/// Three pillars of dust in front of glowing gas.
fn nebula(x: f32, y: f32, t: f32, star: (f32, u16)) -> (f32, u16) {
    let (wx, wy) = (x * 1.6 + 0.9 * cloud(x * 1.7 + 4., y * 1.7 + t * 0.008), y * 1.6 + 0.9 * cloud(x * 1.7, y * 1.7 + 9.));
    let gas = cloud(wx * 1.5 + 2., wy * 1.5);
    // How deep a place is in the dust.
    let rough = 0.17 * (cloud(x * 5. + 3., y * 5.) - 0.5) + 0.05 * (noise(x * 21., y * 21.) - 0.5);
    let mut deep = -1f32;
    for (at, lean, top, half) in [(-0.34, 0.1, 0.62, 0.17), (0.06, 0.16, 0.26, 0.13), (0.38, 0.12, -0.06, 0.12)] {
        let middle = at + lean * y + 0.05 * (y * 5. + at * 9.).sin();
        let wide = half * (1.15 - 0.4 * y);
        let d = (wide - (x - middle).abs()).min((top - y) * 0.7);
        deep = deep.max(d + rough);
    }
    deep = deep.max(-0.72 - y + rough * 2.);
    if deep > 0. {
        // Its edges are lit by the young stars above.
        let rim = glow(deep * deep, 0.035) * (0.55 + 0.5 * y).clamp(0.15, 1.);
        return if rim > 0.25 { (0.25 + 0.6 * rim, GOLD) } else { (0.1 + 0.3 * (gas - 0.35).max(0.), WARM) };
    }
    let light = ((gas - 0.3) * 1.7).max(0.) * (0.75 + 0.35 * y) + 0.16 * glow(deep * deep, 0.08);
    if star.0 > 0.3 && star.0 > light {
        return (star.0 + 0.3, GREY);
    }
    (light, if gas > 0.58 { ROSE } else if y > 0.1 || gas > 0.5 { TEAL } else { ROSE })
}

/// A head of ice with two tails: a straight one of gas, a bent one of dust.
fn comet(x: f32, y: f32, t: f32, star: (f32, u16)) -> (f32, u16) {
    let (hx, hy) = (0.5 - t * 0.008, -0.42 + t * 0.005);
    let (dx, dy) = (x - hx, y - hy);
    let (sin, cos) = 2.45f32.sin_cos();
    let (along, off) = (dx * cos + dy * sin, dy * cos - dx * sin);
    let head = glow(dx * dx + dy * dy, 0.085) * 1.3 + 0.35 * glow(dx * dx + dy * dy, 0.2);
    let (mut gas, mut dust) = (0., 0.);
    if along > 0. {
        let wide = 0.035 + 0.07 * along;
        gas = glow(off * off, wide) * (1. - along * 0.5).max(0.) * (0.35 + 0.85 * noise(off / wide * 2.5, along * 3. - t * 0.6));
        let bent = off - 0.34 * along * along;
        let wide = 0.06 + 0.26 * along;
        dust = 0.8 * glow(bent * bent, wide) * (1. - along * 0.62).max(0.) * (0.6 + 0.5 * noise(bent / wide * 4., along * 2. - t * 0.25));
    }
    if head > 0.25 && head > gas {
        (head, if head > 0.7 { GOLD } else { TEAL })
    } else if gas.max(dust) > star.0.max(0.05) {
        if gas > dust { (gas, TEAL) } else { (dust, GOLD) }
    } else {
        star
    }
}

/// Black at first. The longer it looks, the more galaxies there are.
fn nothing(x: f32, y: f32, t: f32) -> (f32, u16) {
    let mut best = (0.02, GREY);
    for i in 0..70 {
        let own = |k: i64| hash(i, k + 500);
        // The brightest come first.
        let size = 0.018 + 0.075 * own(0).powi(4);
        let light = smooth((t - 9. - 24. * (1. - size * 9.) * own(1) - 3. * own(2)) / 6.);
        let (dx, dy) = (x - 1.9 * own(3) + 0.95, y - 1.9 * own(4) + 0.95);
        if light == 0. || dx * dx + dy * dy > size * size * 9. {
            continue;
        }
        let (sin, cos) = (own(5) * 3.1).sin_cos();
        let (u, v) = (dx * cos + dy * sin, (dy * cos - dx * sin) / (0.25 + 0.75 * own(6)));
        let d2 = u * u + v * v;
        // The big ones have arms.
        let arms = if size > 0.05 { 0.75 + 0.45 * (2. * v.atan2(u) + 40. * d2.sqrt()).cos() } else { 1. };
        let here = light * (0.95 * glow(d2, size * 0.5) + 0.6 * arms * glow(d2, size * 1.1));
        if here > best.0 {
            best = (here, [GOLD, ROSE, GREY, VIOLET, TEAL][(own(7) * 5.) as usize]);
        }
    }
    best
}

/// A round little world with a dome on it.
fn neighbour(x: f32, y: f32, star: (f32, u16)) -> (f32, u16) {
    let d = x.hypot(y + 1.5);
    if d < 1.2 {
        let deep = 1.2 - d;
        let light = 0.62 - deep * 1.1 + 0.5 * (cloud(x * 4., y * 4.) - 0.5);
        return (light.max(0.06), if deep < 0.03 { TEAL } else { VIOLET });
    }
    // Its sun is behind it.
    let air = 0.5 * glow((d - 1.2) * (d - 1.2), 0.09);
    if air > star.0 { (air, TEAL) } else { star }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_observatory_stays_in_range() {
        for (w, h) in [(1920, 1080), (1366, 768), (100, 100), (3840, 2160)] {
            let (mut art, mut seen) = (Art::new(w, h, 48, 42), [false; VIEWS.len()]);
            for i in 0..if w == 1366 { 5_000 } else { 1_800 } {
                art.step(0.25);
                assert!(art.cells.iter().all(|&c| (32..127).contains(&(c & 127)) && usize::from(c >> 7) < COLORS.len()), "{i}");
                // Every picture shows something in the end. On a tiny display, far galaxies fall between the cells.
                let lit = art.lens.iter().filter(|l| l.0 > 0.15).count();
                seen[art.view] |= art.at > SECOND && (lit * 50 > art.lens.len() || w == 100 && VIEWS[art.view].0 == Nothing);
            }
            assert!(seen.iter().all(|&s| s), "{w}: {seen:?}");
        }
    }
}
