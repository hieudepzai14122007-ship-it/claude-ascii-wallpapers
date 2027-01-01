//! Clawd's Observatory: a dome on a mountain over the clouds, open on our side, with Clawd at the telescope.
//! The round picture is what it sees: a nebula, two galaxies that meet, the Moon, a bug on the lens. For each
//! the dome turns, the picture runs past, gets sharp, and Clawd has a word or two to say.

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
    (Bug, ["unknown object", "very close", "It's enormous. It has six legs.", "Oh. It's on the lens."]),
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

/// How big the dome is, in rows for each row there is, half of how wide its opening is, and where the floor is.
const DOME: f32 = 0.315;
const OPEN: f32 = 0.57;
const FLOOR: f32 = -0.42;

/// A star of a galaxy that goes around one of two centres.
#[derive(Clone, Copy)]
struct Mote {
    at: [f32; 3],
    speed: [f32; 3],
    color: u16,
}

pub struct Art {
    pub cw: i32,
    pub ch: i32,
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<u16>,
    /// Stars, as places around the pole of the sky, with a character and a colour.
    stars: Vec<(f32, f32, u8, u16)>,
    /// The mountain and the ones far away; 0 is sky.
    land: Vec<u16>,
    /// The round picture: a light from 0 to 1 and a colour for each cell of its square.
    lens: Vec<(f32, u16)>,
    /// How many rows it goes from its middle.
    reach: i32,
    craters: Vec<[f32; 3]>,
    motes: Vec<Mote>,
    hearts: [[[f32; 3]; 2]; 2],
    view: usize,
    /// Seconds since the dome began to turn.
    at: f32,
    /// Where the dome looks, before and now.
    turn: [f32; 2],
    rise: [f32; 2],
    clock: f64,
    tick: i64,
    rng: Rng,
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

impl Art {
    pub fn new(width: i32, height: i32, _bar: i32, seed: u64) -> Self {
        let (cw, ch, cols, rows) = art::grid(width, height);
        let mut rng = Rng(seed | 1);
        let mut stars = Vec::new();
        for i in 0..3_600 {
            // Most of them are in the band of the Milky Way.
            let band = i > 420;
            let (a, r) = if band {
                let along = rng.next() * 5.2 - 2.6;
                let off = (rng.next() + rng.next() + rng.next() - 1.5) * 0.42;
                // A dark lane runs through it.
                if noise(along * 4., off * 9. + 7.) + 0.9 * glow(off * off, 0.05) > 0.85 {
                    continue;
                }
                let (x, y) = (along, 0.62 + off + 0.12 * (along * 2.).sin());
                (y.atan2(x), x.hypot(y))
            } else {
                (rng.next() * std::f32::consts::TAU, 2.6 * rng.next().sqrt())
            };
            let own = rng.next();
            let (char, color) = if band {
                (if own > 0.7 { b':' } else { b'.' }, if own > 0.9 { VIOLET + 1 } else if own > 0.84 { WARM + 2 } else if own > 0.3 { GREY + 1 } else { GREY })
            } else if own > 0.96 {
                (b'*', CREAM)
            } else if own > 0.85 {
                (b'+', if own > 0.9 { PEACH } else { GREY + 2 })
            } else {
                (b'.', if own > 0.4 { GREY + 2 } else { GREY + 1 })
            };
            stars.push((a, r, char, color));
        }
        let reach = (rows as f32 * 0.36) as i32;
        let craters = (0..26).map(|_| [rng.next() * 2. - 1.1, rng.next() * 2. - 1., 0.07 + 0.13 * rng.next().powi(2)]).collect();
        let view = (rng.next() * VIEWS.len() as f32) as usize;
        let mut art = Self {
            cw,
            ch,
            cols,
            rows,
            cells: vec![0; cols * rows],
            stars,
            land: vec![0; cols * rows],
            lens: vec![(0., GREY); ((reach * 4 + 1) * (reach * 2 + 1)) as usize],
            reach,
            craters,
            motes: Vec::new(),
            hearts: [[[0.; 3]; 2]; 2],
            view,
            at: TURNED - 2.,
            turn: [0.2, 0.34],
            rise: [0.9, 0.8],
            clock: 0.,
            tick: -1,
            rng,
        };
        art.build();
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
            self.turn = [self.turn[1], 0.14 + 0.34 * self.rng.next()];
            self.rise = [self.rise[1], 0.72 + 0.28 * self.rng.next()];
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
        self.sky();
        self.clouds();
        self.dome();
        self.inside();
        self.look();
        self.glass();
        self.words();
    }

    /// The angle something turning at `speed` has reached. Kept small, so it stays exact for weeks.
    fn phase(&self, speed: f64) -> f32 {
        (self.clock * speed % std::f64::consts::TAU) as f32
    }

    fn dot(&mut self, char: u8, x: i32, y: i32, color: u16) {
        put(&mut self.cells, self.cols, &[char], x, y, color);
    }

    /// The middle of the dome and how many rows it goes up.
    fn middle(&self) -> (f32, f32, f32) {
        let rows = self.rows as f32;
        (self.cols as f32 * 0.215, rows * 0.7, rows * DOME)
    }

    /// The row Clawd stands on.
    fn floor(&self) -> i32 {
        let (_, cy, r) = self.middle();
        (cy - FLOOR * r) as i32
    }

    /// The mountain under the dome, and others that look out of the clouds.
    fn build(&mut self) {
        let (cols, rows, floor) = (self.cols as i32, self.rows as i32, self.floor());
        let (cx, _, r) = self.middle();
        for x in 0..cols {
            let wide = x as f32 / self.rows as f32;
            let peak = |k: f32, high: f32| rows as f32 * (0.9 - high * (1. - 2. * (noise(wide * k + 3.3, k) - 0.5).abs()).powi(2) - 0.02 * noise(wide * 14., k));
            let (back, front) = (peak(1.7, 0.3), peak(2.9, 0.2));
            // Flat under the dome, then it falls off to the right.
            let past = (x as f32 - cx - r * 2.35).max(0.) / rows as f32;
            let ground = floor as f32 + 1. + rows as f32 * (past * 0.34 + past * past * 0.5) + 2.5 * (noise(x as f32 * 0.13, 1.) - 0.3) * (past * 6.).min(1.);
            for y in 0..rows {
                let at = (y * cols + x) as usize;
                let grain = hash(at as i64, 2);
                let fy = y as f32;
                self.land[at] = if fy >= ground {
                    // The light from the opening falls on the rock to the right of it.
                    let (dx, dy) = ((x as f32 - cx - r * 1.1) / r / 1.7, (fy - ground) / 9.);
                    let light = 1.1 * glow(dx * dx + dy * dy, 0.8) + 0.5 * (noise(x as f32 * 0.16, fy * 0.5) - 0.5);
                    if fy < ground + 1. {
                        cell(if light > 0.5 { b'=' } else { b'-' }, if light > 0.6 { WARM + 2 } else if light > 0.25 { WARM + 1 } else { GREY + 1 })
                    } else if light > 0.3 + 0.4 * grain {
                        cell(if light > 0.8 { b'+' } else { b':' }, WARM + u16::from(light > 0.55))
                    } else {
                        cell(if grain > 0.8 { b'^' } else if grain > 0.45 { b'.' } else { b' ' }, GREY)
                    }
                } else if fy >= front || fy >= back {
                    let (top, near) = if fy >= front { (front, 1) } else { (back, 0) };
                    // Snow on the sides that look to the left.
                    let snow = noise(x as f32 * 0.2 + fy * 0.35, fy * 0.3) > 0.5 + 0.03 * (fy - top);
                    if fy < top + 1. { cell(b'^', GREY + near) } else { cell(if snow { b':' } else if grain > 0.5 { b'.' } else { b' ' }, GREY) }
                } else {
                    0
                };
            }
        }
        // A few pines at the edge, as dark shapes.
        for (k, high) in [(2.5, 7), (2.64, 5), (2.95, 8), (3.12, 5), (-2.2, 9), (-2.42, 6)] {
            let x = (cx + r * k) as i32;
            let Some(foot) = (0..rows).find(|&y| x >= 0 && x < cols && self.land[(y * cols + x) as usize] >> 7 != 0 && y >= floor) else { continue };
            for dy in 0..high {
                let half = dy * 2 / 3 + dy % 2;
                for dx in -half..=half {
                    let char = if dx == -half { b'/' } else if dx == half { b'\\' } else { b'*' };
                    let lit = dx < 0 && k > 0. && hash(i64::from(dx * 31 + dy), i64::from(x)) > 0.4;
                    put(&mut self.land, self.cols, &[if dy == 0 { b'^' } else { char }], x + dx, foot - high + 1 + dy, if lit { WARM + 1 } else { GREY + u16::from(dx < 0) });
                }
            }
        }
    }

    /// The stars turn around a pole, and sometimes one falls.
    fn sky(&mut self) {
        self.cells.fill(cell(b' ', 0));
        let (cols, rows) = (self.cols as f32, self.rows as f32);
        let (sin, cos) = self.phase(0.0016).sin_cos();
        let twinkle = (self.clock * 1.5) as i64;
        for i in 0..self.stars.len() {
            let (a, r, mut char, color) = self.stars[i];
            let (y, x) = a.sin_cos();
            let (x, y) = ((x * cos - y * sin) * r, (x * sin + y * cos) * r);
            if char == b'*' && hash(i as i64, twinkle) > 0.8 {
                char = b'+';
            }
            self.dot(char, (cols * 0.36 + x * rows * 1.1) as i32, (rows * 0.3 - y * rows * 0.55) as i32, color);
        }
        let (slot, t) = ((self.clock / 19.) as i64, (self.clock % 19.) as f32);
        if t < 1.1 {
            let (x, y) = (cols * (0.1 + 0.7 * hash(slot, 11)), rows * (0.03 + 0.2 * hash(slot, 12)));
            for k in 0..9 {
                let d = t * 52. - k as f32 * 1.4;
                self.dot(if k == 0 { b'*' } else { b'\\' }, (x + d) as i32, (y + d * 0.34) as i32, if k == 0 { CREAM } else { GREY + 3 - (k as u16 / 3).min(3) });
            }
        }
        // A satellite, in no hurry.
        let t = (self.clock % 71.) as f32 / 40.;
        if self.tick % 8 < 5 {
            self.dot(b'.', (cols * (1.05 - t * 1.2)) as i32, (rows * (0.05 + 0.2 * t)) as i32, CREAM);
        }
    }

    /// A sea of clouds in three layers, between the mountains and under ours.
    fn clouds(&mut self) {
        let (cols, rows) = (self.cols, self.rows);
        let drift = (self.clock % 1e5) as f32;
        let (top, rock) = ((rows as f32 * 0.72) as usize, self.floor() as usize);
        for y in top.min(rows)..rows {
            let deep = (y as f32 / rows as f32 - 0.8) / 0.2;
            for x in 0..cols {
                let i = y * cols + x;
                let land = self.land[i];
                // The rock we stand on is in front of them.
                let ours = land != 0 && y > rock && (x as f32) < cols as f32 * 0.215 + rows as f32 * DOME * 2.35 + (y - rock) as f32 * 3.2;
                if land != 0 {
                    self.cells[i] = land;
                }
                if ours {
                    continue;
                }
                let wide = x as f32 / rows as f32;
                let at = |y: f32| cloud(wide * 2.2 + drift * 0.006, y * 1.9 + drift * 0.003) + 0.34 * y;
                let here = at(deep);
                if here > 0.5 {
                    // Lit from above: brighter where it's thinner further up.
                    let light = (0.34 + 3.2 * (here - at(deep - 0.16)) + 0.16 * (hash(i as i64, 3) - 0.5)).clamp(0., 0.99);
                    self.cells[i] = cell(b".::-=+"[(light * 6.) as usize], GREY + u16::from(light > 0.42));
                }
            }
        }
        for y in 0..top.min(rows) {
            for i in y * cols..(y + 1) * cols {
                if self.land[i] != 0 {
                    self.cells[i] = self.land[i];
                }
            }
        }
    }

    /// Where the dome looks and how high, as it turns.
    fn aim(&self) -> (f32, f32) {
        let k = smooth(self.at / TURNED);
        (self.turn[0] + (self.turn[1] - self.turn[0]) * k, self.rise[0] + (self.rise[1] - self.rise[0]) * k)
    }

    /// The dome on its wall: half a ball and a drum, with an opening from the floor to the top.
    fn dome(&mut self) {
        let (cx, cy, r) = self.middle();
        let (sin, cos) = self.aim().0.sin_cos();
        for row in (cy - r) as i32 - 1..=self.floor() {
            for col in (cx - r * 2.) as i32 - 1..=(cx + r * 2.) as i32 + 1 {
                let (u, v) = ((col as f32 + 0.5 - cx) / r / 2., (cy - row as f32 - 0.5) / r);
                let ball = v > 0.;
                let z2 = 1. - u * u - if ball { v * v } else { 0. };
                if z2 < 0. {
                    continue;
                }
                let z = z2.sqrt();
                // Across the opening, and towards it.
                let (side, to) = (u * cos - z * sin, u * sin + z * cos);
                let grain = hash(i64::from(col), i64::from(row));
                let (char, color) = if side.abs() < OPEN && to > -0.12 {
                    // Through it we see the wall at the back, lit by the lamp.
                    let (bu, bv, bz) = (u, v, -z);
                    let (bs, bt) = (bu * cos - bz * sin, bu * sin + bz * cos);
                    if ball && bs.abs() < OPEN && bt > -0.12 {
                        continue;
                    }
                    let d2 = (bu + 0.28).powi(2) + (bv - 0.32).powi(2) + (bz + 0.1).powi(2);
                    let light = 1.5 / (0.6 + 1.3 * d2) + 0.2 * (grain - 0.5);
                    let angle = bu.atan2(-bz);
                    let rib = (angle * 5.).rem_euclid(1.) < 0.09 || (ball && (bv * 4.).rem_euclid(1.) < 0.1);
                    let step = ((light * 2.6) as u16).min(3);
                    if OPEN - side.abs() < 0.035 {
                        (b'#', if u > 0. { GOLD + 2 } else { WARM + 2 })
                    } else if rib {
                        (if ball { b'+' } else { b'|' }, WARM + step.saturating_sub(1).max(1))
                    } else {
                        (b".:-=+"[(light * 2.1).clamp(0., 4.) as usize], WARM + ((light * 1.35) as u16).min(2))
                    }
                } else {
                    // Outside: plates of metal under the stars, a little lighter to the right, where the picture is.
                    let n = [u, if ball { v } else { 0. }, z];
                    let light = (0.55 * n[0] + 0.5 * n[1] + 0.35 * n[2]).max(0.) + 0.3 * (1. - n[2]).powi(3) + 0.12;
                    let angle = side.atan2(to);
                    let seam = (angle * 4.2).rem_euclid(1.) < 0.07 || (ball && (v.asin() * 5.).rem_euclid(1.) < 0.09);
                    let base = !ball && v > -0.09;
                    let step = ((light * 2.4 + 0.5 * (grain - 0.5)).clamp(0., 2.)) as u16;
                    if base {
                        (b'=', GREY + 1 + u16::from(light > 0.5))
                    } else if seam {
                        (if ball { b'+' } else { b'|' }, GREY + step.max(1))
                    } else {
                        (b".:-=+"[(light * 4.).clamp(0., 4.) as usize], GREY + step)
                    }
                };
                self.dot(char, col, row, color);
            }
        }
    }

    /// The lamp, the telescope and Clawd.
    fn inside(&mut self) {
        let (cx, cy, r) = self.middle();
        let floor = self.floor();
        let (turn, rise) = self.aim();
        // The lamp is a small spark.
        let (lx, ly) = ((cx - r * 0.1 + turn * r * 0.3) as i32, (cy - r * 0.42) as i32);
        for y in (cy - r * 0.9) as i32..ly {
            self.dot(b'|', lx, y, WARM + 1);
        }
        let size = r * 0.13;
        for dy in -(size * 1.6) as i32..=(size * 1.6) as i32 {
            for dx in -(size * 3.2) as i32..=(size * 3.2) as i32 {
                let (px, py) = (dx as f32 / size / 2., dy as f32 / size);
                if spark(px, py, self.phase(0.15), 1.).0 < 0.06 {
                    let hot = 1.15 - 0.8 * px.hypot(py);
                    self.dot(BODY[(hot * 5.).clamp(0., 5.) as usize], lx + dx, ly + dy, if hot > 0.7 { CREAM } else { PEACH });
                }
            }
        }
        // The telescope: a pier, and tubes that get wider. All in rows, so across counts half.
        let from = [cx / 2. + r * 0.34, floor as f32 - 3.2];
        let (sin, cos) = (rise * 0.95).sin_cos();
        let long = r * 1.16;
        let pier = [from[0] + cos * long * 0.36, from[1] - sin * long * 0.36];
        for y in pier[1] as i32..floor {
            let wide = 1 + (y - pier[1] as i32) / 4;
            for dx in -wide..=wide {
                self.dot(if dx.abs() == wide { b'|' } else { b'#' }, (pier[0] * 2.) as i32 + dx, y, if dx > 0 { WARM + 1 } else { WARM + 2 });
            }
        }
        let tubes = [(0., 0.1, 0.022), (0.1, 0.36, 0.045), (0.36, 0.96, 0.085), (0.94, 1., 0.1)];
        for row in (from[1] - long * 1.1) as i32..=floor {
            for col in (from[0] * 2. - r * 0.3) as i32..=(from[0] * 2. + long * 2.2) as i32 {
                let (x, y) = ((col as f32 + 0.5) / 2. - from[0], from[1] - row as f32 - 0.5);
                let (along, off) = ((x * cos + y * sin) / long, (y * cos - x * sin) / r);
                let Some(&(a, b, half)) = tubes.iter().rev().find(|t| (t.0..t.1).contains(&along) && off.abs() < t.2) else { continue };
                // Round, with the lamp on its left and the stars on top.
                let k = off / half;
                let ring = (along - a) * long < 1. || (b - along) * long < 0.8;
                let light = 0.5 + 0.5 * k;
                let (char, color) = if along > 0.985 {
                    (b'@', TEAL + 3)
                } else if ring {
                    (b'#', if light > 0.45 { GOLD + 3 } else { GOLD + 2 })
                } else {
                    (b"-=+*#"[(light * 4.99).clamp(0., 4.) as usize], if light > 0.8 { PEACH } else if light > 0.3 { CLAY } else { WARM + 2 })
                };
                self.dot(char, col, row, color);
            }
        }
        // Clawd, on a box, with one eye at the glass.
        let (x, y) = ((from[0] * 2.) as i32 - 18, floor - 5);
        let turning = self.at < TURNED;
        let step = turning.then_some((self.tick / 3) as usize);
        for row in y + 1..y + 3 {
            self.dot(b' ', x + 5, row, 0);
        }
        clawd(&mut self.cells, self.cols, x, y, step, self.clock % 5.3 < 0.17, (CLAY, CREAM));
        // The cup stands on the rock outside, where it's cold.
        let (x, y) = ((cx + r * 2.16) as i32, floor);
        put(&mut self.cells, self.cols, b"c[_]", x, y, PEACH);
        for k in 0..3 {
            if (self.tick / 3 + k) % 4 != 0 {
                self.dot(if (self.tick / 4 + k) % 2 == 0 { b'(' } else { b')' }, x + 2, y - 1 - k as i32, GREY + 2);
            }
        }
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

    /// Fills the round picture.
    fn look(&mut self) {
        let (reach, what, t) = (self.reach, VIEWS[self.view].0, self.at - TURNED);
        let wide = (reach * 4 + 1) as usize;
        if what == Galaxies {
            self.lens.fill((0., GREY));
            let size = reach as f32;
            for m in &self.motes {
                let (x, y) = ((m.at[0] * size * 2.) as i32 + reach * 2, reach - (m.at[1] * size) as i32);
                if x >= 0 && x < wide as i32 && y >= 0 && y <= reach * 2 {
                    let spot = &mut self.lens[y as usize * wide + x as usize];
                    *spot = (spot.0 + 0.24, if spot.0 > 0.5 { spot.1 } else { m.color });
                }
            }
        } else if self.at < TURNED || self.tick % 2 != 0 {
            return;
        }
        let hearts = self.hearts;
        for row in 0..=reach * 2 {
            for col in 0..=reach * 4 {
                let (x, y) = ((col - reach * 2) as f32 / reach as f32 / 2., (reach - row) as f32 / reach as f32);
                if x * x + y * y > 1.05 {
                    continue;
                }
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

    /// Draws the round picture in its ring: first it runs past, then it gets sharp.
    fn glass(&mut self) {
        let (reach, cols, rows) = (self.reach, self.cols as f32, self.rows as f32);
        let (cx, cy) = ((cols * 0.7) as i32, (rows * 0.42) as i32);
        let wide = (reach * 4 + 1) as usize;
        let t = self.at;
        let blur = 1. - smooth((t - TURNED) / (SHARP - TURNED));
        let fade = smooth((t - TURNED + 0.3) / 1.5);
        // Light goes from the telescope to the ring.
        let (dx, _, r) = self.middle();
        let (sin, cos) = (self.aim().1 * 0.95).sin_cos();
        let tip = [dx + r * 0.68 + cos * r * 2.36, self.floor() as f32 - 3.2 - sin * r * 1.18];
        for (a, b) in [(-0.42, -0.9f32), (-0.42, 0.9)] {
            let end = [cx as f32 + a * 2. * reach as f32 * 1.05, cy as f32 + b * reach as f32 * 1.02];
            let n = (end[0] - tip[0]).abs() as i32 / 2;
            for i in 1..n {
                let k = i as f32 / n as f32;
                if (i64::from(i) - self.tick / 2).rem_euclid(4) != 0 {
                    self.dot(b'.', (tip[0] + (end[0] - tip[0]) * k) as i32, (tip[1] + (end[1] - tip[1]) * k) as i32, TEAL + 2);
                }
            }
        }
        for row in -reach - 1..=reach + 1 {
            for col in -reach * 2 - 2..=reach * 2 + 2 {
                let d = (col as f32 / 2.).hypot(row as f32) / reach as f32;
                if d >= 1. {
                    if d < 1.04 {
                        let light = (-row as f32 - col as f32 / 2.) / reach as f32;
                        self.dot(b'#', cx + col, cy + row, if light > 1.3 { GOLD + 3 } else if light > 0. { GOLD + 2 } else { GOLD + 1 });
                    }
                    continue;
                }
                let at = |x: i32, y: i32| {
                    let (x, y) = (x.clamp(-reach * 2, reach * 2), y.clamp(-reach, reach));
                    self.lens[(y + reach) as usize * wide + (x + reach * 2) as usize]
                };
                let (light, color) = if t < TURNED {
                    // Stars run past while the dome turns.
                    let speed = 70. * smooth(t / 1.5) * smooth((TURNED - t) / 1.5);
                    let x = i64::from(col) + (t * 46.) as i64;
                    let long = 1 + (speed / 6.) as i64;
                    let hit = (0..long).any(|k| hash(x - k, i64::from(row) + 900) > 0.994);
                    (if hit { 0.45 } else { 0. }, GREY)
                } else if blur > 0.03 {
                    // Out of focus, each place gets its light from somewhere close.
                    let far = blur * reach as f32 * 0.3;
                    let (a, b) = (hash(i64::from(col), i64::from(row)) - 0.5, hash(i64::from(row), i64::from(col) + 400) - 0.5);
                    at(col + (a * far * 4.) as i32, row + (b * far * 2.) as i32)
                } else {
                    at(col, row)
                };
                let light = light * if t < TURNED { 1. } else { fade } * (1.1 - 0.5 * d.powi(6));
                let char = RAMP[(light * 9.).clamp(0., 9.) as usize];
                let color = if color == CLAY { if light > 0.85 { CREAM } else if light > 0.68 { PEACH } else { CLAY } } else { color + (light * 4.4).clamp(0., 3.) as u16 };
                self.dot(char, cx + col, cy + row, color);
            }
        }
        // Clawd's neighbour is waving.
        if VIEWS[self.view].0 == Neighbour && t > SHARP - 1. {
            self.greet(cx, cy);
        }
    }

    /// The one who looks back, with a telescope of its own.
    fn greet(&mut self, cx: i32, cy: i32) {
        let (x, y) = (cx - 15, cy + self.reach * 3 / 10 - 5);
        let up = self.at > SECOND && self.tick % 8 < 4;
        clawd(&mut self.cells, self.cols, x, y, None, self.clock % 4.1 < 0.17, (TEAL + 2, TEAL + 3));
        let wave: [&[u8]; 2] = if up { [b"#", b" "] } else { [b" ", b"#"] };
        if self.at > SECOND {
            put(&mut self.cells, self.cols, wave[0], x + 16, y, TEAL + 2);
            put(&mut self.cells, self.cols, wave[1], x + 17, y + 1, TEAL + 2);
        }
        for (k, line) in [r"        __", r"    __-- @)", r" --    _--", r"  \_--", r"  /|\", r" / | \"].into_iter().enumerate() {
            put(&mut self.cells, self.cols, line.trim_start().as_bytes(), x + 20 + (line.len() - line.trim_start().len()) as i32, y - 1 + k as i32, VIOLET + 2);
        }
        if self.tick % 24 < 3 {
            put(&mut self.cells, self.cols, b"*", x + 29, y, CREAM);
        }
    }

    /// The name of it, how far it is, and what Clawd says.
    fn words(&mut self) {
        let (what, [name, far, first, second]) = VIEWS[self.view];
        let (cx, y) = ((self.cols as f32 * 0.7) as i32, (self.rows as f32 * 0.42) as i32 + self.reach + 3);
        let typed = |text: &str, from: f32, t: f32| (((t - from) * 14.).max(0.) as usize).min(text.len());
        let mut line = |text: &str, n: usize, y: i32, color: u16| {
            if n > 0 {
                let x = cx - text.len() as i32 / 2;
                put(&mut self.cells, self.cols, &[b" ", &text.as_bytes()[..n], b" "].concat(), x - 1, y, color);
            }
        };
        let t = self.at;
        if t < TURNED {
            line("turning...", 10, y, GREY + 2);
            return;
        }
        // In the end it's no mystery.
        let (name, far) = match what {
            Bug if t > SECOND => ("a bug", "0.00 light years"),
            Nothing if t > SECOND => ("70 galaxies", "13 billion light years"),
            _ => (name, far),
        };
        line(name, typed(name, SHARP, t), y, CREAM);
        line(far, typed(far, SHARP + 1.5, t), y + 1, GREY + 2);
        let (text, from) = if t < SECOND { (first, FIRST) } else { (second, SECOND) };
        line(text, typed(text, from, t), y + 3, CLAY);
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
                // Every picture shows something in the end.
                let lit = art.lens.iter().filter(|l| l.0 > 0.15).count();
                seen[art.view] |= art.at > SECOND && lit * 40 > art.lens.len();
            }
            assert!(seen.iter().all(|&s| s), "{w}: {seen:?}");
        }
    }
}
