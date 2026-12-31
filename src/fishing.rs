//! The second wallpaper: Clawd fishing at night, under a Claude spark for a moon.
//! Built with `--features fishing`.

use crate::art::{self, BODY, CLAWD, Rng, cell, spark, stroke};

/// What comes up on the line, and what Clawd makes of it.
const CATCHES: [(&str, &str); 12] = [
    ("an idea", "Ooh, an idea!"), ("a bug", "A bug! Back you go."), ("><>", "Hello, fish."),
    ("42", "So that's the answer."), ("a typo", "Fixed it."), ("{ }", "Empty. Classic."),
    ("a missing ;", "There you are!"), ("a token", "+1 token"), ("a sock", "Not mine."),
    ("TODO", "...later."), ("a haiku", "Five, seven, then five."), ("404", "Nothing there."),
];
const VERBS: [&str; 6] = ["Fishing", "Drifting", "Pondering", "Noodling", "Moonbathing", "Percolating"];
/// 0xRRGGBB: night, three blues for the sea, clay to cream, and a grey for the stars.
pub const COLORS: [u32; 10] = [
    0x131417, 0x222a30, 0x31404a, 0x4c6372, 0x7d4a38, 0xb4634a, 0xd97757, 0xeda082, 0xf3e9dc, 0x68645c,
];
const CLAY: u16 = 6;
const CREAM: u16 = 8;
const STAR: u16 = 9;
const HULL: [&str; 3] = [r"\==========================/", r" \________________________/ ", r"  ~~~~~~~~~~~~~~~~~~~~~~~~  "];
const MOON_X: f32 = 0.68;
const MOON_Y: f32 = 0.27;
/// The sky and the sea move this many times a second; that's plenty for them, and saves drawing.
const TIDE: f64 = 5.;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Line {
    Wait,
    Bite,
    Pull,
    Show,
}

pub struct Art {
    pub cw: i32,
    pub ch: i32,
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<u16>,
    /// The sky and the sea, without what moves in front.
    back: Vec<u16>,
    grain: Vec<f32>,
    clock: f64,
    tide: i64,
    rng: Rng,
    line: Line,
    left: f32,
    catch: (&'static str, &'static str),
    verb: &'static str,
    blink: f32,
    /// Position, row and speed of each fish, in cells.
    fish: [(f32, i32, f32); 5],
    /// Start and age of the shooting star.
    comet: (f32, f32, f32),
}

impl Art {
    pub fn new(width: i32, height: i32, _bar: i32, seed: u64) -> Self {
        let (cw, ch, cols, rows) = art::grid(width, height);
        let mut rng = Rng(seed | 1);
        let sea = rows as f32 * 0.4;
        Self {
            cw,
            ch,
            cols,
            rows,
            cells: vec![0; cols * rows],
            back: vec![0; cols * rows],
            grain: (0..cols * rows).map(|_| rng.next()).collect(),
            clock: 0.,
            tide: -1,
            line: Line::Wait,
            left: 9.,
            catch: CATCHES[0],
            verb: VERBS[0],
            blink: 3.,
            fish: std::array::from_fn(|i| {
                let speed = (1.5 + rng.next() * 2.5) * if i % 2 == 0 { 1. } else { -1. };
                (rng.next() * cols as f32, rows as i32 - 4 - (rng.next() * sea * 0.4) as i32, speed)
            }),
            comet: (0., 0., -12.),
            rng,
        }
    }

    /// Moves everything on by `dt` seconds and fills `cells`.
    pub fn step(&mut self, dt: f32) {
        self.clock += f64::from(dt);
        let tide = (self.clock * TIDE) as i64;
        if tide != self.tide {
            self.tide = tide;
            self.sky();
            self.sea();
        }
        self.cells.copy_from_slice(&self.back);
        self.comet(dt);
        self.swim(dt);
        self.boat(dt);
    }

    fn horizon(&self) -> usize {
        self.rows * 3 / 5
    }

    /// The angle something turning at `speed` has reached. Kept small, so it stays exact for weeks.
    fn phase(&self, speed: f64) -> f32 {
        (self.tide as f64 / TIDE * speed % std::f64::consts::TAU) as f32
    }

    fn put(&mut self, text: &str, x: i32, y: i32, color: u16) {
        art::put(&mut self.cells, self.cols, text.as_bytes(), x, y, color);
    }

    /// The moon's middle and radius, in pixels.
    fn moon(&self) -> (f32, f32, f32) {
        let (w, h) = ((self.cols as i32 * self.cw) as f32, (self.rows as i32 * self.ch) as f32);
        (w * MOON_X, h * MOON_Y, w.min(h) * 0.215)
    }

    fn sky(&mut self) {
        let (cx, cy, radius) = self.moon();
        let (cw, ch) = (self.cw as f32, self.ch as f32);
        let (spin, breath, wave) = (self.phase(0.03), 1. + 0.03 * self.phase(0.7).sin(), self.phase(1.6));
        let end = self.horizon() * self.cols;
        for i in 0..end {
            let grain = self.grain[i];
            let x = ((i % self.cols) as f32 + 0.5) * cw - cx;
            let y = ((i / self.cols) as f32 + 0.5) * ch - cy;
            let (x, y) = (x / radius, y / radius);
            let r = (x * x + y * y).sqrt();
            let (gap, angle) = spark(x, y, spin, breath);
            self.back[i] = if gap < 0. {
                let ink = (0.5 + 0.5 * (r * 7. - wave).sin()) * 0.7 + grain * 0.3;
                cell(BODY[(ink * 5.99) as usize], if ink > 0.8 { 7 } else if ink < 0.16 { 5 } else { CLAY })
            } else if gap < (cw + (ch - cw) * angle.cos().powi(8)) * 0.8 / radius {
                cell(stroke(angle), 5)
            } else if grain > 0.985 {
                // Stars, each fading in and out in its own time.
                let own = (grain - 0.985) / 0.015;
                let light = (self.phase(0.5 + (own * 8.).floor() as f64 * 0.1) + own * 40.).sin();
                let c = if own > 0.93 { b'*' } else if own > 0.7 { b'+' } else { b'.' };
                cell(c, if light > 0.75 && own > 0.5 { CREAM } else if light > -0.3 { STAR } else { 2 })
            } else {
                cell(b' ', 0)
            };
        }
    }

    fn sea(&mut self) {
        let (cx, _, radius) = self.moon();
        let (mx, reach) = (cx / self.cw as f32, radius / self.cw as f32);
        let (a, b, c) = (self.phase(0.9), self.phase(0.6), self.phase(1.7));
        let top = self.horizon();
        let depth = (self.rows - top).max(1) as f32;
        for row in top..self.rows {
            // 0 at the horizon, 1 at the bottom; waves far away are smaller.
            let d = (row - top) as f32 / depth;
            let far = 1. / (d + 0.16);
            // The moon on the water, in stripes that slide about.
            let wide = reach * (0.35 + 0.75 * d) * (0.72 + 0.28 * (far * 5. + c).sin());
            let shift = 3. * d * (far * 3. - b).sin();
            for x in 0..self.cols {
                let i = row * self.cols + x;
                let grain = self.grain[i];
                let from = x as f32 - mx;
                let v = 0.5 * (from * far * 0.09 + far * 3. + a).sin()
                    + 0.5 * (from * far * 0.05 - far * 7. + b).sin()
                    + (grain - 0.5) * 0.7;
                let near = 1. - ((from + shift) / wide).abs();
                self.back[i] = if near > 0. && v + near > 0.35 {
                    let hot = near + v * 0.4;
                    let color = if hot > 0.95 { 7 } else if hot > 0.6 { CLAY } else if hot > 0.3 { 5 } else { 4 };
                    cell(if v > 0.45 { b'=' } else if v > -0.1 { b'~' } else { b'-' }, color)
                } else if v > 0.62 {
                    cell(b'~', 3)
                } else if v > 0.25 {
                    cell(b'~', 2)
                } else if v > -0.1 {
                    cell(b'-', if d > 0.5 { 1 } else { 2 })
                } else if v > -0.35 {
                    cell(b'.', 1)
                } else {
                    cell(b' ', 0)
                };
            }
        }
    }

    /// Now and then a star falls.
    fn comet(&mut self, dt: f32) {
        self.comet.2 += dt;
        let (x, y, age) = self.comet;
        if age > 1.2 {
            let x = self.rng.next() * self.cols as f32 * 0.5;
            self.comet = (x, self.rng.next() * self.rows as f32 * 0.2, -15. - self.rng.next() * 30.);
        } else if age >= 0. {
            for (i, color) in [CREAM, STAR, STAR, 3, 2, 1].into_iter().enumerate() {
                let at = age * 45. - i as f32 * 2.;
                let row = (y + at * 0.25) as i32;
                if at >= 0. && row < self.horizon() as i32 {
                    self.put(if i == 0 { "*" } else { "--" }, (x + at) as i32, row, color);
                }
            }
        }
    }

    fn swim(&mut self, dt: f32) {
        let wide = self.cols as f32 + 10.;
        for i in 0..self.fish.len() {
            let (x, row, speed) = &mut self.fish[i];
            *x = (*x + *speed * dt).rem_euclid(wide);
            let (x, row, speed) = (*x as i32 - 5, *row, *speed);
            self.put(if speed > 0. { " ><> " } else { " <>< " }, x, row, 3);
        }
    }

    fn boat(&mut self, dt: f32) {
        self.left -= dt;
        if self.left <= 0. {
            (self.line, self.left) = match self.line {
                Line::Wait => {
                    self.catch = CATCHES[(self.rng.next() * CATCHES.len() as f32) as usize];
                    (Line::Bite, 1.2)
                }
                Line::Bite => (Line::Pull, 1.4),
                Line::Pull => (Line::Show, 5.),
                Line::Show => {
                    self.verb = self.rng.pick(&VERBS);
                    (Line::Wait, 8. + self.rng.next() * 10.)
                }
            };
        }
        self.blink = if self.blink < -0.15 { 2. + self.rng.next() * 4. } else { self.blink - dt };

        let sway = |speed: f64| (self.clock * speed % std::f64::consts::TAU).sin() as f32;
        let x = (self.cols as f32 * 0.24 + 4. * sway(0.07)).round() as i32;
        let water = (self.horizon() + (self.rows - self.horizon()) * 3 / 10) as i32;
        let deck = water - 2 + (0.8 * sway(0.8)).round() as i32;
        let quarter = (self.clock * 4.) as usize;

        for (row, line) in (deck..).zip(HULL) {
            let ripple = row == deck + 2;
            let color = if ripple { 3 } else { 4 };
            let line = if ripple && quarter / 2 % 2 == 0 { "   ~~~~~~~~~~~~~~~~~~~~~~  " } else { line };
            self.put(line, x - 4, row, color);
        }
        for (row, line) in (deck - 4..).zip(CLAWD) {
            let body = line.trim();
            let from = x + line.find('#').unwrap_or(0) as i32;
            self.put(body, from, row, CLAY); // the gaps are its eyes
            if row == deck - 3 && self.blink < 0. {
                self.put("-", x + 5, row, CREAM);
                self.put("-", x + 12, row, CREAM);
            }
        }

        // The rod, from Clawd's hand to the tip, and the line down from there.
        let bent = matches!(self.line, Line::Bite | Line::Pull) as i32;
        let (hand, tall) = (x + 17, 7 - bent);
        for i in 0..tall {
            self.put("/", hand + i, deck - 2 - i, 5);
        }
        let (tip, top) = (hand + tall, deck - 1 - tall);
        self.put(if bent == 1 { "." } else { "_" }, tip, top, 5);
        let pulled = match self.line {
            Line::Wait => 0.,
            Line::Bite => if quarter % 2 == 0 { -1. } else { 0. },
            Line::Pull => 1. - self.left / 1.4,
            Line::Show => 1.,
        };
        let end = water + 1 - (pulled * (water - top - 3) as f32).round() as i32;
        for row in top + 1..end {
            self.put("|", tip, row, STAR);
        }
        if matches!(self.line, Line::Pull | Line::Show) {
            let text = format!(" {} ", self.catch.0);
            self.put(&text, tip - text.len() as i32 / 2, end, CREAM);
        } else {
            self.put("o", tip, end, 7);
            if self.line == Line::Bite || quarter / 4 % 2 == 0 {
                self.put("(", tip - 2, end, 3);
                self.put(")", tip + 2, end, 3);
            }
        }

        let spinner = ["*", "+", "x", "+"][quarter % 4];
        let (said, line) = match self.line {
            Line::Wait if self.left < 7. => (7. - self.left, format!("{spinner} {}{}", self.verb, &"..."[..1 + quarter / 2 % 3])),
            Line::Bite => (9., "!".into()),
            Line::Show => (5. - self.left, self.catch.1.into()),
            _ => return,
        };
        let typed = ((said * 18.) as usize).min(line.len());
        self.put(&line[..typed], x + 2, deck - 6, CREAM);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_hour_on_the_water_stays_in_range() {
        for (w, h) in [(1920, 1080), (1366, 768), (100, 100), (3840, 2160)] {
            let mut art = Art::new(w, h, 48, 42);
            let mut seen = [false; 4];
            for i in 0..if w == 1366 { 40_000 } else { 3_000 } {
                art.step(0.09);
                seen[art.line as usize] = true;
                assert!(art.cells.iter().all(|&c| (32..127).contains(&(c & 127)) && usize::from(c >> 7) < COLORS.len()), "{i}");
            }
            assert_eq!(seen, [true; 4]);
        }
    }
}
