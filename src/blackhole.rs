//! Black Hole: a ring of glowing text around nothing. Every line of sight is bent by the hole once, at
//! the start, and keeps what it meets: the ring, over and under the hole too, or the sky behind it. So
//! the ring only has to be lit anew, and what passes behind the hole becomes an arc by itself, the
//! Claude spark as well. Things fall in, and Clawd watches from a rock at a safe distance.
//!
//! Lengths are in radii of the hole. It is at 0, its ring lies flat (y = 0), and we are at z < 0.

use std::f32::consts::{PI, TAU};

use crate::art::{self, BODY, Rng, cell, clawd, put, spark};

/// 0xRRGGBB: night, the ring from cold to hot, the sky in three, and the rock in four.
pub const COLORS: [u32; 17] = [
    0x0d0c0d, 0x1d1411, 0x35211a, 0x563225, 0x854a34, 0xb4634a, 0xd97757, 0xee9f76, 0xf8cd9f, 0xfff1dd, 0x2a282b,
    0x57535a, 0xa49d9b, 0x221d1b, 0x3d332d, 0x66523f, 0x9c7450,
];
const RING: u16 = 1;
const CLAY: u16 = 6;
const PEACH: u16 = 8;
const CREAM: u16 = 9;
const SKY: u16 = 10;
const ROCK: u16 = 13;

/// Where the hole is on the display, from 0 to 1, and how far the view leans, in radians.
const AT: (f32, f32) = (0.585, 0.42);
const LEAN: f32 = -0.16;
/// How far away we are, how high above the ring (radians), and how much we see at once.
const AWAY: f32 = 30.;
const ABOVE: f32 = 0.2;
const ZOOM: f32 = 1.75;
/// The ring, from its inner edge to its outer one.
const INNER: f32 = 2.9;
const OUTER: f32 = 11.5;
/// What goes round at a distance r does r^-1.5 times this, in radians a second.
const TURN: f64 = 1.5;
/// The ring is made of bands this wide, each going round at its own speed.
const BAND: f32 = 0.42;
const TICKS: f64 = 8.;
/// Cells to the left of the display that are worked out too, for what comes in from there.
const MARGIN: i32 = 20;

/// What falls: from where, how fast, for how long, and how many places on the way are kept a second.
const START: f32 = 19.;
const FALL: f32 = 0.24;
const SECONDS: f32 = 71.;
const KEPT: f32 = 16.;
/// Seconds between two letters. They are close together while they're slow, and drift apart inside.
const APART: f32 = 0.36;

const RING_TEXT: &[u8] = b"what if / why not / let me check / one more look / found it / try again / wait / that works / \
    good question / step 1 / yes, and / hmm / hello / it depends / almost / so close / oh, interesting / ";
const FALLING: [&str; 16] = [
    "one more tab", "unread: 4,096", "the other sock", "a quick question", "tomorrow's todo", "left-pad", "my train of thought",
    "node_modules", "the last semicolon", "final_v2_real.doc", "a meeting about meetings", "the tv remote", "monday",
    "a very long email", "the original plan", "5 more minutes",
];
const LINES: [&str; 12] = [
    "I'll read that one later.", "Not deleted. Just very far.", "Time runs slower there. Like mondays.", "Nobody saw that.",
    "It never gets full.", "So that's where it went.", "Do not feed the hole.", "Bye.", "I wasn't done with that.",
    "No, you can't have it back.", "Is that me, behind it?", "Safe distance. I measured. Twice.",
];

/// What a line of sight meets on the ring's plane.
#[derive(Clone, Copy)]
struct Hit {
    /// How far from the hole, and the angle around it.
    r: f32,
    angle: f32,
    /// How bright: what comes towards us is brighter.
    light: f32,
    /// The letter here at the start, and the speed of the letters, in cells a second.
    letter: i32,
    speed: f32,
}

/// What one cell shows, before the light: the ring once or twice, and the direction of the sky.
#[derive(Clone, Copy)]
struct Sight {
    hits: [Option<Hit>; 2],
    sky: Option<(f32, f32)>,
    /// At the edge of the hole, where light has gone all the way round it: how bright.
    rim: f32,
}

struct Thing {
    text: &'static str,
    age: f32,
    path: usize,
}

pub struct Art {
    pub cw: i32,
    pub ch: i32,
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<u16>,
    sights: Vec<Sight>,
    /// Two ways down: the cell after each 1/KEPT of a second, and how far from the hole it is.
    paths: [Vec<(Option<(i32, i32)>, f32)>; 2],
    things: Vec<Thing>,
    /// Seconds until the next thing falls.
    wait: f32,
    /// Seconds since something was swallowed, and what Clawd says about it.
    gone: f32,
    line: &'static str,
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

/// Smooth noise around a circle of `n` steps; `at` is in steps.
fn around(at: f32, n: i64, seed: i64) -> f32 {
    let (i, f) = (at.floor(), at - at.floor());
    let value = |k: i64| hash((i as i64 + k).rem_euclid(n), seed);
    value(0) + (value(1) - value(0)) * f * f * (3. - 2. * f)
}

/// Follows one line of sight past the hole. `x` and `y` are how far it starts out to the side, for each
/// step ahead.
fn look(x: f32, y: f32) -> ([Option<(f32, f32)>; 2], Option<(f32, f32)>) {
    let (sin, cos) = ABOVE.sin_cos();
    let mut p = [0., AWAY * sin, -AWAY * cos];
    let long = (x * x + y * y + 1.).sqrt();
    let mut v = [x / long, (y * cos - sin) / long, (cos + y * sin) / long];
    let cross = [p[1] * v[2] - p[2] * v[1], p[2] * v[0] - p[0] * v[2], p[0] * v[1] - p[1] * v[0]];
    let turn = cross.iter().map(|c| c * c).sum::<f32>();
    let pull = |p: [f32; 3]| {
        let r2 = p.iter().map(|c| c * c).sum::<f32>();
        p.map(|c| -1.5 * turn * c / (r2 * r2 * r2.sqrt()))
    };
    let (mut hits, mut count) = ([None; 2], 0);
    for _ in 0..1500 {
        let r = p.iter().map(|c| c * c).sum::<f32>().sqrt();
        if r < 1. {
            return (hits, None);
        }
        if r > AWAY * 1.3 {
            break;
        }
        let dt = (r * 0.05).max(0.02);
        let a = pull(p);
        let next: [f32; 3] = std::array::from_fn(|i| p[i] + v[i] * dt + 0.5 * a[i] * dt * dt);
        let b = pull(next);
        v = std::array::from_fn(|i| v[i] + 0.5 * (a[i] + b[i]) * dt);
        if (p[1] > 0.) != (next[1] > 0.) && count < 2 {
            let f = p[1] / (p[1] - next[1]);
            hits[count] = Some((p[0] + (next[0] - p[0]) * f, p[2] + (next[2] - p[2]) * f));
            count += 1;
        }
        p = next;
    }
    // Back to how we look: to the right, up and ahead.
    let (up, ahead) = (v[1] * cos + v[2] * sin, v[2] * cos - v[1] * sin);
    (hits, Some((v[0].atan2(ahead), up.atan2(v[0].hypot(ahead)))))
}

impl Art {
    pub fn new(width: i32, height: i32, _bar: i32, seed: u64) -> Self {
        let (cw, ch, cols, rows) = art::grid(width, height);
        let (sin, cos) = LEAN.sin_cos();
        let tall = (rows as i32 * ch) as f32;
        // One unit at the hole, in cells.
        let unit = ZOOM * tall / AWAY / cw as f32;
        let mut sights = Vec::with_capacity(cols * rows);
        // Where each cell sees the plane of the ring first.
        let mut plane = Vec::new();
        for row in 0..rows {
            let mut before: [Option<(bool, i32, f32)>; 2] = [None; 2];
            for col in -MARGIN..cols as i32 {
                let x = (col as f32 + 0.5 - cols as f32 * AT.0) * cw as f32 / tall / ZOOM;
                let y = (AT.1 - (row as f32 + 0.5) / rows as f32) / ZOOM;
                let (found, sky) = look(x * cos + y * sin, y * cos - x * sin);
                if let Some((x, z)) = found[0] {
                    plane.push((x, z, (col, row as i32)));
                }
                if col < 0 {
                    continue;
                }
                let hits = std::array::from_fn(|i| {
                    let hit = found[i].map(|(x, z)| (x.hypot(z), z.atan2(x), z < 0.)).filter(|h| (INNER..OUTER).contains(&h.0));
                    let Some((r, angle, front)) = hit else {
                        before[i] = None;
                        return None;
                    };
                    // A stretch of a row goes at one speed, or its words would break.
                    let (letter, speed) = match before[i] {
                        Some((same, letter, speed)) if same == front => (letter + 1, speed),
                        _ => {
                            let speed = unit * TURN as f32 / r.sqrt() * if front { 0.8 } else { -0.8 };
                            ((hash(row as i64, i as i64 + 2 * i64::from(front)) * 997.) as i32, speed)
                        }
                    };
                    before[i] = Some((front, letter, speed));
                    let fast = (0.5 / (r - 1.)).sqrt();
                    // Towards us on the left.
                    let near = (1. - fast * fast).sqrt() / (1. + fast * angle.cos() * ABOVE.cos());
                    let edge = ((r - INNER) / 0.5).min(1.) * ((OUTER - r) / 3.5).min(1.);
                    let groove = 0.3 + 1.1 * around(r * 0.95, 64, 7);
                    let light = (3.9 / r).powf(1.9) * near.powf(1.7) * edge * groove * 1.3;
                    Some(Hit { r, angle, light, letter, speed })
                });
                sights.push(Sight { hits, sky, rim: 0. });
            }
        }
        for i in 0..sights.len() {
            let dark = |j: usize| sights.get(j).is_some_and(|s| s.sky.is_none());
            // Where the ring passes in front, it can't be seen.
            let hidden = sights[i].hits[0].is_some_and(|h| h.angle < 0.);
            if !dark(i) && !hidden && (dark(i + 1) || dark(i.wrapping_sub(1)) || dark(i + cols) || dark(i.wrapping_sub(cols))) {
                let side = ((i % cols) as f32 - cols as f32 * AT.0) / (2.6 * unit);
                sights[i].rim = 0.75 - 0.3 * side;
            }
        }
        let way = |turned: f32| {
            let mut angle = PI + turned;
            (0..(SECONDS * KEPT) as i32)
                .map(|i| {
                    let r = START - FALL * i as f32 / KEPT;
                    angle += TURN as f32 * r.powf(-1.5) / KEPT;
                    let (x, z) = (r * angle.cos(), r * angle.sin());
                    let best = plane.iter().map(|&(a, b, i)| ((a - x) * (a - x) + (b - z) * (b - z), i)).min_by(|a, b| a.0.total_cmp(&b.0));
                    (best.filter(|b| b.0 < 1.2).map(|b| b.1), r)
                })
                .collect()
        };
        let paths = [way(0.1), way(-0.25)];
        let mut rng = Rng(seed | 1);
        Self {
            cw,
            ch,
            cols,
            rows,
            cells: vec![0; cols * rows],
            sights,
            paths,
            things: Vec::new(),
            wait: 1.,
            gone: 99.,
            line: LINES[0],
            clock: 600. * f64::from(rng.next()),
            tick: -1,
            rng,
        }
    }

    /// Moves everything on by `dt` seconds and fills `cells`.
    pub fn step(&mut self, dt: f32) {
        self.clock += f64::from(dt);
        self.fall(dt);
        let tick = (self.clock * TICKS) as i64;
        if tick == self.tick {
            return;
        }
        self.tick = tick;
        self.hole();
        self.letters();
        self.watcher();
    }

    /// The angle something turning at `speed` has reached. Kept small, so it stays exact for weeks.
    fn phase(&self, speed: f64) -> f32 {
        (self.clock * speed % std::f64::consts::TAU) as f32
    }

    fn fall(&mut self, dt: f32) {
        self.gone += dt;
        self.wait -= dt;
        for thing in &mut self.things {
            thing.age += dt;
        }
        if let Some(i) = self.things.iter().position(|t| t.age > SECONDS + t.text.len() as f32 * APART) {
            self.things.remove(i);
            self.gone = 0.;
            self.line = self.rng.pick(&LINES);
        }
        if self.wait <= 0. {
            self.wait = 42. + 14. * self.rng.next();
            let text = self.rng.pick(&FALLING);
            self.things.push(Thing { text, age: 0., path: usize::from(self.rng.next() > 0.5) });
        }
    }

    /// The ring and the sky, as the light comes to us.
    fn hole(&mut self) {
        // The hole brightens when it has swallowed something.
        let flare = 1. + 0.5 * (-self.gone / 1.6).exp();
        let turned: Vec<f32> = (0..=(OUTER / BAND) as i32)
            .map(|band| self.phase(TURN * f64::from((band as f32 + 0.5) * BAND).max(1.).powf(-1.5)))
            .collect();
        let drift = self.clock * 0.0016;
        // The spark goes behind the hole and comes back, and never quite the same way.
        let star = (0.34 * self.phase(0.0155).sin(), 0.035 + 0.05 * self.phase(0.0083).sin());
        let spin = self.phase(0.05);
        for i in 0..self.cells.len() {
            let sight = self.sights[i];
            let mut shown = 0;
            for hit in sight.hits.into_iter().flatten() {
                let band = hit.r / BAND;
                let angle = (hit.angle - turned[band as usize]).rem_euclid(TAU) / TAU;
                let clouds = 0.6 * around(angle * 9., 9, band as i64) + 0.4 * around(angle * 31., 31, band as i64 + 99);
                let light = hit.light * (0.2 + 1.5 * clouds) * flare;
                let tone = (light.powf(0.6) * 7.6) as i32;
                if tone < 1 {
                    continue;
                }
                let letter = hit.letter - (self.clock * f64::from(hit.speed)).rem_euclid(RING_TEXT.len() as f64) as i32;
                let char = RING_TEXT[letter.rem_euclid(RING_TEXT.len() as i32) as usize];
                // Further in there are no words any more.
                let char = if hit.r < 4.7 { BODY[(tone - 3).clamp(0, 5) as usize] } else { char };
                shown = cell(char, RING + (tone - 1).min(8) as u16);
                break;
            }
            if sight.rim > 0. {
                shown = cell(b'o', RING + ((sight.rim * flare * 7.) as u16).min(8));
            }
            if shown == 0 {
                shown = sight.sky.map_or(cell(b' ', 0), |sky| Self::sky(sky, drift, star, spin));
            }
            self.cells[i] = shown;
        }
    }

    /// What there is in a direction of the sky.
    fn sky((x, y): (f32, f32), drift: f64, star: (f32, f32), spin: f32) -> u16 {
        const SIZE: f32 = 0.05;
        let (px, py) = ((x - star.0) / SIZE, (star.1 - y) / SIZE);
        if px.abs() < 1.3 && py.abs() < 1.3 && spark(px, py, spin, 1.).0 < 0.02 {
            let r = px.hypot(py);
            return if r < 0.35 { cell(b'@', CREAM) } else if r < 0.7 { cell(b'#', PEACH) } else { cell(b'*', CLAY) };
        }
        let (a, b) = (((f64::from(x) + drift) / 0.0042).floor() as i64, (y / 0.0084).floor() as i64);
        let star = hash(a, b);
        // A band of more stars across the sky.
        let lane = (-((y + 0.45 * x - 0.02) / 0.09).powi(2)).exp();
        match star {
            s if s > 0.9985 => cell(b'+', SKY + 2),
            s if s > 0.994 => cell(b'.', SKY + 2),
            s if s > 0.985 - 0.02 * lane => cell(b'.', SKY + 1),
            s if s > 0.975 - 0.13 * lane => cell(b'.', SKY),
            _ => cell(b' ', 0),
        }
    }

    /// What falls in, letter by letter.
    fn letters(&mut self) {
        for thing in &self.things {
            let path = &self.paths[thing.path];
            let place = |k: f32| {
                let at = (thing.age - k * APART) * KEPT;
                let (i, r) = *(at >= 0.).then(|| path.get(at as usize)).flatten()?;
                i.map(|(x, y)| (x, y, r))
            };
            let middle = (thing.text.len() - 1) as f32 / 2.;
            let whole = place(middle);
            // In front of the hole things move to the right, so the last letter goes first.
            for (k, c) in thing.text.bytes().rev().enumerate() {
                let Some((mut x, mut y, r)) = place(k as f32) else { continue };
                // It holds together far out. Further in, each letter goes its own way.
                if let Some((mx, my, mr)) = whole {
                    let torn = ((8.2 - mr) / 2.6).clamp(0., 1.);
                    let held = mx as f32 + middle - k as f32;
                    x = (held + (x as f32 - held) * torn).round() as i32;
                    y = (my as f32 + (y - my) as f32 * torn).round() as i32;
                } else if r > 8. {
                    continue;
                }
                let color = match r {
                    r if r > 4. => CREAM,
                    r if r > 3.2 => PEACH,
                    r if r > 2.6 => CLAY,
                    r if r > 2.1 => RING + 3,
                    _ => RING + 1,
                };
                if r > 6.8 && k == 0 {
                    put(&mut self.cells, self.cols, b"  ", x, y, 0);
                }
                put(&mut self.cells, self.cols, &[c.to_ascii_uppercase()], x, y, color);
                if r > 6.8 && k + 1 == thing.text.len() {
                    put(&mut self.cells, self.cols, b" ", x - 1, y, 0);
                }
            }
        }
    }

    /// Clawd on a rock. It goes round too, far out: past us, and back behind the hole, very small.
    fn watcher(&mut self) {
        let angle = self.phase(0.021);
        let along = -angle.cos();
        let (cols, rows) = (self.cols as f32, self.rows as f32);
        if angle.sin() < 0. {
            let (x, y) = ((cols * (AT.0 + 0.44 * along)) as i32, (rows * (0.13 + 0.05 * along)) as i32);
            put(&mut self.cells, self.cols, b"###", x, y, RING + 4);
            put(&mut self.cells, self.cols, b"' '", x, y + 1, RING + 3);
            return;
        }
        let bob = (1.2 * self.phase(0.5).sin()).round();
        let (cx, cy) = (cols * (0.5 + 0.62 * along), rows * 0.845 + bob);
        let (wide, high) = (17., 3.6);
        for dy in 0..=4 {
            for dx in -18..=18i32 {
                let (x, y) = (dx as f32 / wide, (dy - 1) as f32 / high);
                let rough = 0.25 * (hash(i64::from(dx.div_euclid(3)), i64::from(dy)) - 0.5);
                let inside = 1. - x * x - if y > 0. { y * y } else { 5. * y * y } + rough * y.max(0.);
                if inside <= 0. {
                    continue;
                }
                // Lit from the hole.
                let (px, py) = (cx as i32 + dx, cy as i32 + dy);
                let side = ((cols * AT.0 - cx) / cols * 2.).clamp(-1., 1.);
                let light = 0.95 - 0.8 * y + 0.35 * x * side + 0.5 * (hash(i64::from(dx), i64::from(dy) + 50) - 0.5);
                let tone = (light * 4.).clamp(0., 3.) as u16;
                let char = b".:%#"[tone as usize];
                put(&mut self.cells, self.cols, &[char], px, py, ROCK + tone);
            }
        }
        let (x, y) = (cx as i32 - 9, cy as i32 - 5);
        clawd(&mut self.cells, self.cols, x, y, None, self.clock % 5.3 < 0.17, (CLAY, CREAM));
        if (0.8..8.).contains(&self.gone) {
            let typed = (((self.gone - 0.8) * 18.) as usize).min(self.line.len());
            let left = if cx < cols * 0.6 { x + 21 } else { x - 3 - self.line.len() as i32 };
            put(&mut self.cells, self.cols, &self.line.as_bytes()[..typed], left, y + 1, CREAM);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hole_stays_in_range() {
        // Light is caught within 2.6 radii, and bent by about 2 radii / distance far out.
        assert!(look(2.4 / AWAY, 0.).1.is_none() && look(3. / AWAY, 0.).1.is_some());
        let bent = 10. / AWAY - look(10. / AWAY, 0.).1.unwrap().0;
        assert!((0.15..0.35).contains(&bent), "{bent}");
        for (w, h) in [(1920, 1080), (1366, 768), (100, 100), (3840, 2160)] {
            let (mut art, mut eaten) = (Art::new(w, h, 48, 42), 0);
            for i in 0..if w == 1366 { 6_000 } else { 1_000 } {
                let before = art.gone;
                art.step(0.25);
                eaten += usize::from(art.gone < before);
                assert!(art.cells.iter().all(|&c| (32..127).contains(&(c & 127)) && usize::from(c >> 7) < COLORS.len()), "{i}");
            }
            assert!(eaten > 2 && art.things.len() < 4, "{w}: {eaten} eaten");
        }
    }
}
