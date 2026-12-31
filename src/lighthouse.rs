//! Clawd's lighthouse: the lamp is the Claude spark, and the fog is made of words that can only be
//! read where the light falls. Every turn of the lamp shows other words.
//! Built with `--features lighthouse`.

use crate::art::{self, BODY, Rng, THOUGHTS, cell, clawd, put, spark};
use std::f32::consts::PI;

/// What the fog says.
const FOG: [&str; 20] = [
    "you are not lost, you are exploring", "someone out there is fixing one last bug",
    "the answer was one line up all along", "every ship was a draft once", "it works, and now we know why",
    "ask again, but slower", "a good question is half a map", "still here, still thinking",
    "nobody reads the fog, except you", "there is always one more edge case", "the shore is closer than it looks",
    "read the error message, it is trying to help", "take your time, the light comes round again",
    "it was a missing semicolon", "small steps, then land", "close some tabs, keep this one",
    "if it is stupid and it works, write a test", "all the best ideas arrive by boat",
    "drink some water", "commit before you sleep",
];
const LINES: [&str; 9] = [
    "All clear.", "Keeping the light on.", "Is anyone still up?", "Fog again. Wordy fog.", "I like this job.",
    "Bulb's fine. I checked.", "No ships. Many thoughts.", "Your turn will come round.", "Quiet shift.",
];
/// 0xRRGGBB: night, the fog from dark to lit, cream, clay in three, two for the rock, and the sea.
pub const COLORS: [u32; 13] = [
    0x121215, 0x1d1c1f, 0x322f2e, 0x574d43, 0x8d7a62, 0xccb492, 0xf3e9dc, 0x8a4c39, 0xd97757, 0xeda082, 0x37343a,
    0x6a6266, 0x2c3a42,
];
const CREAM: u16 = 6;
const DARK_CLAY: u16 = 7;
const CLAY: u16 = 8;
const BLUSH: u16 = 9;
const ROCK: u16 = 10;
const RIM: u16 = 11;
const SEA: u16 = 12;
/// Where the lamp, the horizon and the top of the rock are, from 0 to 1.
const LAMP: (f32, f32) = (0.69, 0.25);
const HORIZON: f32 = 0.85;
/// How far away the lamp is, where 1 is the height of the display.
const AWAY: f32 = 1.6;
/// Seconds for the lamp to go round, and moves a second.
const TURN: f64 = 15.;
const TICKS: f64 = 8.;

pub struct Art {
    pub cw: i32,
    pub ch: i32,
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<u16>,
    grain: Vec<f32>,
    /// A character of fog for every cell, and the turn of the lamp it was made for.
    fog: Vec<u8>,
    turn: i64,
    clock: f64,
    tick: i64,
    rng: Rng,
    walker: f32,
    goal: f32,
    wait: f32,
    said: f32,
    line: &'static str,
    ship: f32,
}

impl Art {
    pub fn new(width: i32, height: i32, _bar: i32, seed: u64) -> Self {
        let (cw, ch, cols, rows) = art::grid(width, height);
        let mut rng = Rng(seed | 1);
        let post = cols as f32 * LAMP.0 - 40.;
        Self {
            cw,
            ch,
            cols,
            rows,
            cells: vec![0; cols * rows],
            grain: (0..cols * rows).map(|_| rng.next()).collect(),
            fog: vec![b' '; cols * rows],
            turn: -1,
            clock: 0.,
            tick: -1,
            rng,
            walker: post,
            goal: post,
            wait: 6.,
            said: 0.,
            line: LINES[0],
            ship: -20.,
        }
    }

    /// Moves everything on by `dt` seconds and fills `cells`.
    pub fn step(&mut self, dt: f32) {
        self.clock += f64::from(dt);
        self.keeper(dt);
        self.ship += dt * 1.6;
        if self.ship > self.cols as f32 * 0.5 {
            self.ship = -30. - self.rng.next() * 60.;
        }
        let tick = (self.clock * TICKS) as i64;
        if tick == self.tick {
            return;
        }
        self.tick = tick;
        // The words change while the light is on the far side.
        let turn = (self.clock / TURN + 0.25) as i64;
        if turn != self.turn {
            self.turn = turn;
            self.words();
        }
        self.air();
        self.sea();
        self.rock();
        self.tower();
        self.clawd();
    }

    /// The angle something turning at `speed` has reached. Kept small, so it stays exact for weeks.
    fn phase(&self, speed: f64) -> f32 {
        (self.tick as f64 / TICKS * speed % std::f64::consts::TAU) as f32
    }

    fn put(&mut self, text: &str, x: i32, y: i32, color: u16) {
        put(&mut self.cells, self.cols, text.as_bytes(), x, y, color);
    }

    /// The column and the row of the lamp.
    fn lamp(&self) -> (i32, i32) {
        ((self.cols as f32 * LAMP.0) as i32, (self.rows as f32 * LAMP.1) as i32)
    }

    /// Fills the fog: words on every other row, wisps between them.
    fn words(&mut self) {
        for (row, line) in self.fog.chunks_mut(self.cols).enumerate() {
            if row % 2 == 1 {
                for c in line {
                    *c = b"  .  : -  . ~"[(self.rng.next() * 13.) as usize];
                }
                continue;
            }
            line.fill(b' ');
            let mut x = -(self.rng.next() * 30.) as i32;
            while x < line.len() as i32 {
                let text = if self.rng.next() < 0.3 { self.rng.pick(&THOUGHTS) } else { self.rng.pick(&FOG) };
                for c in text.bytes().chain(*b"  ~  ") {
                    if let Some(cell) = usize::try_from(x).ok().and_then(|x| line.get_mut(x)) {
                        *cell = c;
                    }
                    x += 1;
                }
            }
        }
    }

    /// The night, and the beam in it. We stand at the shore, and the beam turns level with the lamp
    /// high above us: for each cell, how close does the line of sight come to the beam?
    fn air(&mut self) {
        let angle = self.phase(std::f64::consts::TAU / TURN);
        let beam = (angle.cos(), -angle.sin()); // across, and away from us
        let (w, h) = ((self.cols as i32 * self.cw) as f32, (self.rows as i32 * self.ch) as f32);
        let lamp = ((LAMP.0 - 0.5) * w / h * AWAY, (LAMP.1 - HORIZON) * AWAY, AWAY);
        let along = beam.0 * lamp.0 + beam.1 * lamp.2;
        for (i, out) in self.cells.iter_mut().enumerate() {
            let x = (((i % self.cols) as f32 + 0.5) * self.cw as f32 - w * 0.5) / h;
            let y = ((i / self.cols) as f32 + 0.5) * self.ch as f32 / h - HORIZON;
            let c = x * x + y * y + 1.;
            let b = beam.0 * x + beam.1;
            let e = x * lamp.0 + y * lamp.1 + lamp.2;
            let slant = (c - b * b).max(1e-4);
            let s = ((b * e - c * along) / slant).clamp(0., 7.);
            let t = (e + s * b) / c;
            let light = if t > 0. {
                let (dx, dy, dz) = (lamp.0 + s * beam.0 - t * x, lamp.1 - t * y, lamp.2 + s * beam.1 - t);
                let wide = 0.03 + 0.085 * s;
                // Looking along the beam goes through more of it.
                let deep = (c / slant).sqrt().min(1.8);
                (-(dx * dx + dy * dy + dz * dz) / (wide * wide)).exp() * (-0.28 * s).exp() * deep
            } else {
                0.
            };
            let (gx, gy) = (x - (LAMP.0 - 0.5) * w / h, y - (LAMP.1 - HORIZON));
            let glow = 0.42 * (-(gx * gx + gy * gy) / 0.045).exp();
            let light = (light + glow) * (0.82 + 0.36 * self.grain[i]);
            *out = match light {
                l if l > 0.8 => cell(self.fog[i], CREAM),
                l if l > 0.52 => cell(self.fog[i], 5),
                l if l > 0.3 => cell(self.fog[i], 4),
                l if l > 0.15 => cell(self.fog[i], 3),
                l if l > 0.06 => cell(self.fog[i], 2),
                _ => cell(if self.grain[i] > 0.94 { b'.' } else { b' ' }, 1),
            };
        }
    }

    fn sea(&mut self) {
        let top = (self.rows as f32 * HORIZON) as usize;
        let (a, b) = (self.phase(0.8), self.phase(0.5));
        for row in top..self.rows {
            let d = (row - top) as f32 / (self.rows - top) as f32;
            for x in 0..self.cols {
                let far = x as f32 * (0.25 - 0.14 * d);
                let v = (far + a + row as f32 * 2.1).sin() + (far * 0.43 - b + row as f32).sin() + self.grain[row * self.cols + x] * 0.8;
                self.cells[row * self.cols + x] =
                    cell(if v > 1.5 { b'~' } else if v > 0.7 { b'-' } else { b' ' }, if v > 1.9 { RIM } else { SEA });
            }
        }
        let (x, y) = (self.ship as i32, top as i32);
        self.put(r"__|__", x + 2, y - 2, RIM);
        self.put(r"\______/", x, y - 1, RIM);
        self.put("o", x + 4, y - 3, if self.tick / 4 % 2 == 0 { BLUSH } else { DARK_CLAY });
        // It says hello when the light finds it.
        let angle = self.phase(std::f64::consts::TAU / TURN);
        if angle > PI && angle < PI + 1.1 && self.ship > 4. {
            self.put("toot!", x + 7, y - 4, CREAM);
        }
    }

    /// The row where the rock starts in a column.
    fn ground(&self, x: i32) -> i32 {
        let x = x as f32 / self.cols as f32;
        let edge = ((0.51 - x) / 0.13).max(0.) + ((x - 0.86) / 0.4).max(0.);
        (self.rows as f32 * (0.835 + 0.17 * edge.powf(1.4))) as i32
    }

    fn rock(&mut self) {
        for x in 0..self.cols as i32 {
            let top = self.ground(x);
            let step = self.ground(x + 1) - top;
            for row in top.max(0)..self.rows as i32 {
                let i = row as usize * self.cols + x as usize;
                let grain = self.grain[i];
                self.cells[i] = if row == top {
                    cell(if step < 0 { b'/' } else if step > 0 { b'\\' } else if grain < 0.85 { b'_' } else { b'^' }, RIM)
                } else {
                    let char = b":.%;  . "[(grain * 8.) as usize];
                    cell(char, if row - top < 3 && grain > 0.2 { RIM } else { ROCK })
                };
            }
        }
    }

    fn tower(&mut self) {
        let (cx, cy) = self.lamp();
        let size = self.rows as f32 / 68.;
        let radius = 10. * size * self.ch as f32;
        let (top, foot) = (cy + (11. * size) as i32, self.ground(cx));
        let tall = (foot - top).max(1) as f32;
        for row in top..=foot {
            let k = (row - top) as f32 / tall;
            let half = ((5.5 + 5. * k * k) * size) as i32;
            let red = ((row - top) as f32 / (5. * size)) as i32 % 2 == 0;
            for dx in -half..=half {
                // Round: brightest left of the middle, dark at the sides.
                let round = (1. - ((dx as f32 / (half as f32 + 1.)) + 0.25).powi(2) / 1.5).clamp(0., 0.99);
                let char = if dx.abs() == half { b'|' } else { b".:-=+*#%"[(round * 8.) as usize] };
                let color = match (red, round > 0.72) {
                    (true, true) => CLAY,
                    (true, false) => DARK_CLAY,
                    (false, true) => 5,
                    (false, false) => 3,
                };
                put(&mut self.cells, self.cols, &[char], cx + dx, row, color);
            }
        }
        for (k, window) in [(0.28, "[]"), (0.58, "[]")] {
            self.put(window, cx - 1, top + (tall * k) as i32, CREAM);
        }
        for i in 0..4 {
            self.put(if i == 0 { ".--." } else { "|  |" }, cx - 2, foot - 4 + i, BLUSH);
        }
        let deck = (9. * size) as usize;
        self.put(&"_".repeat(deck * 2 + 1), cx - deck as i32, top - 2, RIM);
        self.put(&"|".repeat(deck * 2 + 1), cx - deck as i32, top - 1, RIM);
        self.put(&"=".repeat(deck * 2 + 1), cx - deck as i32, top, 5);

        // The lamp. It flares when the beam comes our way.
        let angle = self.phase(std::f64::consts::TAU / TURN);
        let facing = angle.sin().max(0.).powi(6);
        let (spin, wave) = (self.phase(0.1), self.phase(2.));
        let reach = (radius * 1.2 / self.ch as f32) as i32 + 1;
        for row in cy - reach..=cy + reach {
            for x in cx - reach * 2..=cx + reach * 2 {
                let px = (x - cx) as f32 * self.cw as f32 / radius;
                let py = (row - cy) as f32 * self.ch as f32 / radius;
                let gap = spark(px, py, spin, 1. + 0.08 * facing).0;
                if row > top - 3 || gap > 0.24 {
                    continue;
                }
                let ink = 0.5 + 0.5 * ((px * px + py * py).sqrt() * 7. - wave).sin();
                let (char, color) = if gap > 0. {
                    (b' ', 0) // room to see its shape
                } else {
                    (BODY[(ink * 5.99) as usize], if ink + facing * 1.2 > 0.92 { CREAM } else if ink > 0.45 { BLUSH } else { CLAY })
                };
                put(&mut self.cells, self.cols, &[char], x, row, color);
            }
        }
    }

    /// Clawd walks its round between the edge and the door.
    fn keeper(&mut self, dt: f32) {
        self.said += dt;
        let gap = self.goal - self.walker;
        if gap.abs() > 0.3 {
            self.walker += gap.clamp(-5. * dt, 5. * dt);
            return;
        }
        self.wait -= dt;
        if self.wait <= 0. {
            let post = self.cols as f32 * LAMP.0;
            self.goal = post - 30. - self.rng.next() * 14.;
            self.wait = 9. + self.rng.next() * 9.;
            self.line = self.rng.pick(&LINES);
            self.said = -((self.goal - self.walker).abs() / 5. + 1.);
        }
    }

    fn clawd(&mut self) {
        let x = self.walker.round() as i32;
        let y = self.ground(x + 9) - 4;
        let walking = (self.goal - self.walker).abs() > 0.3;
        let step = walking.then_some((self.tick / 2) as usize);
        clawd(&mut self.cells, self.cols, x, y, step, self.clock % 5.1 < 0.17, (CLAY, CREAM));
        // A lantern of its own.
        self.put("|", x + 18, y + 1, RIM);
        self.put("(*)", x + 17, y + 2, if self.tick % 7 < 5 { CREAM } else { BLUSH });
        if (0. ..7.).contains(&self.said) {
            let typed = ((self.said * 18.) as usize).min(self.line.len());
            let line = format!(" {} ", &self.line[..typed]);
            self.put(&line, x + 1, y - 2, CREAM);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nights_on_the_rock_stay_in_range() {
        for (w, h) in [(1920, 1080), (1366, 768), (100, 100), (3840, 2160)] {
            let mut art = Art::new(w, h, 48, 42);
            for i in 0..if w == 1366 { 10_000 } else { 1_500 } {
                art.step(0.2);
                assert!(art.cells.iter().all(|&c| (32..127).contains(&(c & 127)) && usize::from(c >> 7) < COLORS.len()), "{i}");
            }
            assert!(art.turn > 15);
        }
    }
}
