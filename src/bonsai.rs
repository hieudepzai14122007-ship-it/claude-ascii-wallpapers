//! Clawd's bonsai: a tree grows, blooms, turns green, lets its leaves go and is snowed on; then
//! another one grows. Everything follows from the tree's age, so nothing is simulated.
//! Built with `--features bonsai`.

use crate::art::{self, Rng, cell, clawd, put, spark, stroke};
use std::collections::HashSet;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Seconds a tree lives, and the age at which each season starts.
const LIFE: f32 = 300.;
const SEASONS: [(f32, &str, [&str; 3]); 5] = [
    (0., "seed", ["A seed and some time.", "That is all the plan I have.", "Water, wait, repeat."]),
    (62., "spring", ["One small token falls,", "then a second, then a branch.", "Look, it has become."]),
    (118., "summer", ["Green from edge to edge.", "Nobody asked for a tree.", "I grew it for you."]),
    (182., "autumn", ["Leaves let go of me", "the way old context must go:", "lightly, line by line."]),
    (242., "winter", ["Snow on every branch.", "The prompt is quiet tonight.", "Still here. Still thinking."]),
];
/// 0xRRGGBB: night, two for the sun, two woods, clay to cream, two greens, the ground and water.
pub const COLORS: [u32; 13] = [
    0x161512, 0x2b2620, 0x4d3329, 0x6b4f3f, 0x94705a, 0xb4634a, 0xd97757, 0xeda082, 0xf3e9dc, 0x5b6c42,
    0x8aa067, 0x5a554b, 0x6a9bcc,
];
const CLAY: u16 = 6;
const BLUSH: u16 = 7;
const CREAM: u16 = 8;
const GROUND: u16 = 11;
const POT: [&str; 3] = [r"[==========================]", r" \                        / ", r"  \______________________/  "];

struct Wood {
    x: i32,
    y: i32,
    char: u8,
    color: u16,
    birth: f32,
    /// Nothing above it, so snow stays on it.
    open: bool,
}

struct Leaf {
    x: i32,
    y: i32,
    /// From 0 to 1: everything that makes this leaf different from the others.
    own: f32,
}

pub struct Art {
    pub cw: i32,
    pub ch: i32,
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<u16>,
    grain: Vec<f32>,
    rng: Rng,
    age: f32,
    floor: i32,
    pot: i32,
    wood: Vec<Wood>,
    leaves: Vec<Leaf>,
    walker: f32,
}

/// Another number from 0 to 1 for the same leaf.
fn other(own: f32, n: f32) -> f32 {
    (own * 97.3 * n + n * 0.37).fract()
}

impl Art {
    /// `bar` is the height of the taskbar, which the pot stands above.
    pub fn new(width: i32, height: i32, bar: i32, seed: u64) -> Self {
        let (cw, ch, cols, rows) = art::grid(width, height);
        let mut rng = Rng(seed | 1);
        let pot = (cols as f32 * 0.6) as i32;
        let mut art = Self {
            cw,
            ch,
            cols,
            rows,
            cells: vec![0; cols * rows],
            grain: (0..cols * rows).map(|_| rng.next()).collect(),
            rng,
            age: 0.,
            floor: (height - bar) / ch - 2,
            pot,
            wood: Vec::new(),
            leaves: Vec::new(),
            walker: (pot - 60) as f32,
        };
        art.plant();
        art
    }

    /// Works out a whole new tree.
    fn plant(&mut self) {
        self.wood.clear();
        self.leaves.clear();
        let tall = self.rows as f32 * 0.92;
        self.branch((self.pot as f32, (self.floor - 2) as f32), -FRAC_PI_2, tall, tall * 0.11, 0., true);
        let last = self.wood.iter().fold(1f32, |a, w| a.max(w.birth));
        let taken: HashSet<_> = self.wood.iter().map(|w| (w.x, w.y)).collect();
        for w in &mut self.wood {
            w.birth *= 56. / last;
            w.open = !taken.contains(&(w.x, w.y - 1));
        }
    }

    /// Lengths are in cells across; a row counts for two.
    fn branch(&mut self, from: (f32, f32), angle: f32, len: f32, thick: f32, birth: f32, trunk: bool) {
        let ((mut x, mut y), mut a) = (from, angle);
        let (lean, turn) = (self.rng.next() * TAU, 3.5 + self.rng.next() * 2.5);
        let mut side = if self.rng.next() < 0.5 { 1. } else { -1. };
        let mut next = if trunk { 0.34 } else { 0.5 };
        let steps = len as i32;
        for step in 0..steps {
            let k = step as f32 / len;
            if trunk {
                a = angle + 0.75 * (k * turn + lean).sin() * (k * 4.).min(1.);
            } else {
                a += (self.rng.next() - 0.5) * 0.35;
                a += (angle - a) * 0.15;
            }
            x += a.cos();
            y += a.sin() * 0.5;
            let foot = if trunk { (1. - k * 9.).max(0.) * thick * 0.7 } else { 0. };
            let half = ((thick * (1. - 0.75 * k) + foot) / 2.) as i32;
            for i in -half..=half {
                let edge = i.abs() == half;
                let char = if edge { stroke(a) } else { b"%#;:#"[(self.rng.next() * 5.) as usize] };
                let color = if edge && i >= 0 && half > 0 { 3 } else { 4 };
                self.wood.push(Wood { x: x.round() as i32 + i, y: y.round() as i32, char, color, birth: birth + step as f32, open: false });
            }
            if k > next && len > 12. {
                next += if trunk { 0.13 } else { 0.4 };
                side = -side;
                let up = 0.15 + self.rng.next() * 0.4;
                let out = if side > 0. { -up } else { PI + up };
                let part = if trunk { len * (0.62 - 0.4 * k) } else { len * 0.45 };
                self.branch((x, y), out, part, thick * 0.35, birth + step as f32, false);
            }
        }
        self.pad(x, y, if trunk { 13. } else { 7. + len * 0.22 });
    }

    /// A cloud of leaves, flat below as bonsai are cut.
    fn pad(&mut self, x: f32, y: f32, wide: f32) {
        let wide = wide * self.rows as f32 / 68.;
        let high = (wide * 0.27).max(1.);
        for dy in -(high.ceil() as i32)..=1 {
            for dx in -(wide as i32)..=wide as i32 {
                let r = (dx as f32 / wide).powi(2) + (dy as f32 / high).powi(2);
                if r < 1. - 0.45 * self.rng.next() {
                    let own = self.rng.next();
                    self.leaves.push(Leaf { x: x as i32 + dx, y: y as i32 + dy, own });
                }
            }
        }
    }

    /// Moves everything on by `dt` seconds and fills `cells`.
    pub fn step(&mut self, dt: f32) {
        self.age += dt;
        if self.age >= LIFE {
            self.age = 0.;
            self.plant();
        }
        self.sky();
        self.tree();
        self.ground();
        self.leaves();
        self.snow();
        self.poem();
        self.gardener(dt);
    }

    fn put(&mut self, text: &str, x: i32, y: i32, color: u16) {
        put(&mut self.cells, self.cols, text.as_bytes(), x, y, color);
    }

    /// A pale Claude spark for a sun, which crosses the sky once in a tree's life.
    fn sky(&mut self) {
        let day = self.age / LIFE;
        let (w, h) = ((self.cols as i32 * self.cw) as f32, (self.rows as i32 * self.ch) as f32);
        // In whole cells, so that it doesn't shimmer.
        let cx = (w * (0.2 + 0.62 * day) / self.cw as f32).round() * self.cw as f32;
        let cy = (h * (0.52 - 0.26 * (day * PI).sin()) / self.ch as f32).round() * self.ch as f32;
        let radius = h * 0.24;
        let spin = (day * 60.).floor() * 0.02;
        for (i, out) in self.cells.iter_mut().enumerate() {
            let x = ((i % self.cols) as f32 * self.cw as f32 - cx) / radius;
            let y = ((i / self.cols) as f32 * self.ch as f32 - cy) / radius;
            let grain = self.grain[i];
            *out = if spark(x, y, spin, 1.).0 < 0. {
                cell(b":;+*"[(grain * 4.) as usize], 2)
            } else if grain > 0.985 {
                cell(b'.', 1)
            } else {
                cell(b' ', 0)
            };
        }
    }

    fn tree(&mut self) {
        let snow = self.age - 250.;
        for w in &self.wood {
            let own = (w.x as f32 * 0.713 + w.y as f32 * 0.377).fract().abs();
            if self.age < w.birth || self.age > 288. + 11. * own {
                continue;
            }
            let white = w.open && snow > own * 20.;
            put(&mut self.cells, self.cols, &[w.char], w.x, w.y, if white { CREAM } else { w.color });
        }
    }

    fn ground(&mut self) {
        for x in 0..self.cols as i32 {
            let c = b"_____.___,____'__"[((x * 7 + (x >> 3)) % 17) as usize];
            let white = self.age > 248. + 30. * self.grain[x as usize];
            let (c, color) = if white { (b'_', CREAM) } else { (c, GROUND) };
            put(&mut self.cells, self.cols, &[c], x, self.floor + 1, color);
        }
        for (row, line) in (self.floor - 1..).zip(POT) {
            self.put(line, self.pot - 14, row, 5);
        }
    }

    fn leaves(&mut self) {
        let t = self.age;
        // Gusts, twice a second.
        let gust = (t * 2.).floor() * 0.5;
        for leaf in &self.leaves {
            let (own, b, c) = (leaf.own, other(leaf.own, 1.), other(leaf.own, 2.));
            let (green, red, gone) = (104. + 24. * own, 172. + 26. * b, 192. + 48. * c);
            if t < 46. + 30. * b {
                continue;
            }
            // A few petals come down in spring.
            let petal = 72. + 40. * c;
            let loose = if t >= gone { t - gone } else if own < 0.09 && t >= petal && t < green.max(petal + 12.) { t - petal } else { -1. };
            if loose >= 0. {
                // It stays where it lands.
                let speed = 2.2 + 1.5 * b;
                let loose = loose.min((self.floor - leaf.y + 1) as f32 / speed);
                let y = leaf.y + (loose * speed).round() as i32;
                let x = leaf.x + (loose * 1.1 + 2.5 * (loose * 1.7 + own * 9.).sin()) as i32;
                let landed = y > self.floor;
                if t > 246. + 24. * own || (landed && x > self.pot - 15 && x < self.pot + 15) {
                    continue;
                }
                let char = if landed { b"," } else if (loose * 3.) as i32 % 2 == 0 { b"~" } else { b"'" };
                let color = if t < 130. { BLUSH } else { 5 + (own * 3.) as u16 };
                put(&mut self.cells, self.cols, char, x, y.min(self.floor), color);
                continue;
            }
            let wind = (leaf.x as f32 * 0.22 - gust * 1.3 + leaf.y as f32 * 0.3).sin() > 0.55;
            let (char, color) = if t < green {
                (b"*&@*o"[(b * 5.) as usize], if b < 0.28 { CREAM } else if b < 0.85 { BLUSH } else { CLAY })
            } else if t < red {
                (b"&%@&#"[(b * 5.) as usize], if (c < 0.45) != wind { 9 } else { 10 })
            } else {
                (b"&%*&#"[(b * 5.) as usize], if c < 0.4 { 5 } else if c < 0.85 { CLAY } else { BLUSH })
            };
            put(&mut self.cells, self.cols, &[char], leaf.x, leaf.y, color);
        }
    }

    fn snow(&mut self) {
        let t = self.age - 242.;
        if t < 0. {
            return;
        }
        for i in 0..110 {
            let own = self.grain[i % self.grain.len()];
            let (speed, high) = (3. + 3. * other(own, 3.), self.floor.max(1) as f32);
            let down = t * speed - other(own, 5.) * high;
            // The last ones start at 284 seconds.
            if down < 0. || t - down % high / speed > 42. {
                continue;
            }
            let x = own * self.cols as f32 + 3. * (t * 0.6 + own * 40.).sin();
            self.put(if own > 0.6 { "*" } else { "." }, x as i32, (down % high) as i32, if own > 0.3 { CREAM } else { GROUND });
        }
    }

    fn poem(&mut self) {
        let Some((start, name, lines)) = SEASONS.into_iter().rev().find(|s| self.age >= s.0) else { return };
        let (x, y) = ((self.cols as f32 * 0.09) as i32, (self.rows as f32 * 0.24) as i32);
        let mut typed = ((self.age - start - 2.).max(0.) * 14.) as usize;
        self.put(&format!("# {name}"), x, y, CLAY);
        for (row, line) in (y + 2..).step_by(2).zip(lines) {
            self.put(&line[..typed.min(line.len())], x, row, CREAM);
            typed = typed.saturating_sub(line.len() + 6);
        }
    }

    /// Clawd waters the seed, then keeps out of the way; in autumn it paces under the leaves.
    fn gardener(&mut self, dt: f32) {
        let t = self.age;
        let by_pot = (self.pot - 35) as f32;
        let goal = match t {
            t if t < 58. => by_pot,
            t if (182. ..242.).contains(&t) => by_pot - 14. + 12. * ((t - 182.) * 0.35).sin(),
            _ => by_pot - 16.,
        };
        let gap = goal - self.walker;
        self.walker += gap.clamp(-7. * dt, 7. * dt);
        let walking = gap.abs() > 0.3;
        let (x, y) = (self.walker.round() as i32, self.floor - 4);
        let quarter = (t * 4.) as usize;
        clawd(&mut self.cells, self.cols, x, y, walking.then_some(quarter), t % 4.3 < 0.15, (CLAY, CREAM));
        if t < 58. {
            self.put("=[_]/", x + 17, y, GROUND);
            if !walking && t % 6. < 4. {
                for i in 0..3 {
                    self.put(if (quarter + i as usize) % 2 == 0 { "'" } else { "." }, x + 22 + i % 2, y + i, 12);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trees_live_and_stay_in_range() {
        for (w, h) in [(1920, 1080), (1366, 768), (100, 100), (3840, 2160)] {
            let mut art = Art::new(w, h, 48, 42);
            assert!(w < 200 || art.wood.len() > 200 && art.leaves.len() > 300);
            for i in 0..if w == 1366 { 14_000 } else { 3_500 } {
                art.step(0.09);
                assert!(art.cells.iter().all(|&c| (32..127).contains(&(c & 127)) && usize::from(c >> 7) < COLORS.len()), "{i}");
            }
        }
    }
}
