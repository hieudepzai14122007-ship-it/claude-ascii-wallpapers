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
/// 0xRRGGBB: night, light from none to full, clay in three, the land in two, the sea in two.
pub const COLORS: [u32; 14] = [
    0x111114, 0x1e1d20, 0x34302e, 0x5a4e42, 0x90795c, 0xcfb48c, 0xf3e9dc, 0x7f4433, 0xd97757, 0xeda082, 0x2b2a2c,
    0x4d4844, 0x26343b, 0x42565e,
];
const CREAM: u16 = 6;
const DARK_CLAY: u16 = 7;
const CLAY: u16 = 8;
const BLUSH: u16 = 9;
const LAND: u16 = 10;
const SEA: u16 = 12;
/// Where the lamp, the foot of its tower and the horizon are, from 0 to 1.
const LAMP: (f32, f32) = (0.7, 0.215);
const FOOT: f32 = 0.7;
const HORIZON: f32 = 0.6;
/// How far away the tower is, and how high our eyes are, where 1 is the height of the display.
const AWAY: f32 = 1.6;
const EYES: f32 = 0.16;
/// Seconds for the lamp to go round, and moves a second.
const TURN: f64 = 16.;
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
        let post = cols as f32 * 0.36;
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
        self.islands();
        self.surface();
        self.tower();
        self.clawd();
        self.grass();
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

    /// Which way the beam points: across, and away from us.
    fn beam(&self) -> (f32, f32) {
        let angle = self.phase(std::f64::consts::TAU / TURN);
        (angle.cos(), -angle.sin())
    }

    fn size(&self) -> (f32, f32) {
        ((self.cols as i32 * self.cw) as f32, (self.rows as i32 * self.ch) as f32)
    }

    /// The night, and the beam in it, level with the lamp high above us. For each cell: how close
    /// does the line of sight come to the beam, and how thick is the fog there?
    fn air(&mut self) {
        let beam = self.beam();
        let (w, h) = self.size();
        let lamp = ((LAMP.0 - 0.5) * w / h * AWAY, (LAMP.1 - HORIZON) * AWAY, AWAY);
        let along = beam.0 * lamp.0 + beam.1 * lamp.2;
        let (a, b2) = (self.phase(0.25), self.phase(0.4));
        let end = (self.rows as f32 * HORIZON) as usize * self.cols;
        for (i, out) in self.cells[..end].iter_mut().enumerate() {
            let x = (((i % self.cols) as f32 + 0.5) * self.cw as f32 - w * 0.5) / h;
            let y = ((i / self.cols) as f32 + 0.5) * self.ch as f32 / h - HORIZON;
            let c = x * x + y * y + 1.;
            let b = beam.0 * x + beam.1;
            let e = x * lamp.0 + y * lamp.1 + lamp.2;
            let slant = (c - b * b).max(1e-4);
            let s = ((b * e - c * along) / slant).clamp(0., 7.);
            let t = (e + s * b) / c;
            let mut light = 0.;
            if t > 0. {
                let (dx, dy, dz) = (lamp.0 + s * beam.0 - t * x, lamp.1 - t * y, lamp.2 + s * beam.1 - t);
                let wide = 0.012 + 0.1 * s;
                let near = (dx * dx + dy * dy + dz * dz) / (wide * wide);
                // Banks of fog that drift through the light.
                let (fx, fy, fz) = (t * x, t * y, t);
                let bank = (fx * 5.1 + a + 1.7 * (fy * 7.3 - b2).sin()).sin() + (fz * 4.3 - fx * 2.7 + b2).sin()
                    + 0.8 * (fy * 13. + fx * 8. - a).sin();
                let thick = (0.62 + 0.24 * bank).clamp(0.12, 1.3);
                // Looking along the beam goes through more of it.
                light = (-near * near * 0.8 - near * 0.4).exp() * (1.5 * (-0.33 * s).exp()) * (c / slant).sqrt().min(1.7) * thick;
            }
            let (gx, gy) = (x - (LAMP.0 - 0.5) * w / h, y - (LAMP.1 - HORIZON));
            light += 0.34 * (-(gx * gx + gy * gy) / 0.022).exp();
            light *= 0.85 + 0.3 * self.grain[i];
            *out = match light {
                l if l > 0.78 => cell(self.fog[i], CREAM),
                l if l > 0.48 => cell(self.fog[i], 5),
                l if l > 0.27 => cell(self.fog[i], 4),
                l if l > 0.14 => cell(self.fog[i], 3),
                l if l > 0.065 => cell(self.fog[i], 2),
                _ => cell(if self.grain[i] > 0.96 { b'.' } else { b' ' }, 1),
            };
        }
    }

    /// Hills across the water, the far ones paler. The light in front of them hides them.
    fn islands(&mut self) {
        let horizon = (self.rows as f32 * HORIZON) as i32;
        for (high, from, to, color, seed) in [(7.5, 0.02, 0.33, 1, 1.), (4., 0.2, 0.52, 2, 4.), (5., 0.86, 1.1, 2, 9.)] {
            for x in 0..self.cols as i32 {
                let k = (x as f32 / self.cols as f32 - from) / (to - from);
                if !(0. ..1.).contains(&k) {
                    continue;
                }
                let ridge = (k * PI).sin().powf(0.7) * (0.72 + 0.2 * (k * 11. + seed).sin() + 0.12 * (k * 29. + seed).sin());
                let top = horizon - (high * ridge * self.rows as f32 / 68.).round() as i32;
                for row in top..horizon {
                    let i = (row.max(0) as usize * self.cols + x as usize).min(self.cells.len() - 1);
                    if self.cells[i] >> 7 < 4 {
                        self.cells[i] = cell(if row == top { b'^' } else { b":;:."[(self.grain[i] * 4.) as usize] }, color);
                    }
                }
            }
        }
    }

    /// Where the land starts on a row, from 0 to 1: the coast winds from our feet to the tower.
    fn coast(y: f32) -> f32 {
        let k = ((y - 0.655) / 0.345).clamp(0., 1.);
        0.57 - 0.6 * k * k + 0.075 * (k * 8.5).sin() * (1. - 0.4 * k)
    }

    /// The path to the door: its middle, and half its width.
    fn path(y: f32) -> (f32, f32) {
        let k = ((y - FOOT) / (1. - FOOT)).clamp(0., 1.);
        (LAMP.0 - 0.2 * k + 0.07 * (k * 5.6).sin(), 0.006 + 0.05 * k * k)
    }

    /// The sea and the land, one flat plane that the beam sweeps over.
    fn surface(&mut self) {
        let beam = self.beam();
        let (w, h) = self.size();
        let lamp = ((LAMP.0 - 0.5) * w / h * AWAY, AWAY);
        let (a, b, c) = (self.phase(0.9), self.phase(0.6), self.phase(1.4));
        let top = (self.rows as f32 * HORIZON) as usize;
        let ship = self.ship as i32;
        // The lantern lights the ground around Clawd.
        let (lx, ly) = (self.walker + 18., self.feet() as f32);
        for row in top..self.rows {
            let y = (row as f32 + 0.5) / self.rows as f32;
            let away = EYES / (y - HORIZON).max(0.004);
            let coast = Self::coast(y);
            let (path, half) = Self::path(y);
            let near = (y - HORIZON) / (1. - HORIZON);
            for x in 0..self.cols {
                let i = row * self.cols + x;
                let grain = self.grain[i];
                let at = (x as f32 + 0.5) / self.cols as f32;
                // From the foot of the tower to this spot: is it in the beam?
                let (gx, gz) = ((at - 0.5) * w / h * away - lamp.0, away - lamp.1);
                let far = (gx * gx + gz * gz).sqrt().max(0.05);
                let along = (gx * beam.0 + gz * beam.1) / far;
                let light = if along > 0. { (-(1. - along * along) * 15.).exp() * 1.35 / (1. + 0.42 * far) } else { 0. };
                let (dx, dy) = ((x as f32 - lx) / 15., (row as f32 - ly) / 4.2);
                let warm = (-(dx * dx + dy * dy)).exp();
                let lit = (light.max(warm * 0.85) * 5.2 + grain * 0.9 - 0.45).max(0.) as u16;

                if at < coast {
                    let wave = 1. / (near + 0.09);
                    let wx = (at - 0.5) * wave;
                    let v = 0.55 * (wx * 15. + wave * 3. + a).sin() + 0.45 * (wx * 8. - wave * 6. + b).sin() + (grain - 0.5) * 0.7;
                    let foam = (coast - at) * self.cols as f32 - 1.2 * (row as f32 * 1.3 + c).sin();
                    self.cells[i] = if foam < 1.6 + 2.5 * near && grain < 0.85 {
                        cell(if foam < 1.2 { b'~' } else { b'-' }, (4 + lit / 2).min(CREAM))
                    } else if light > 0.16 && v > 0.55 - light {
                        cell(if v > 0.5 { b'=' } else { b'~' }, (2 + (light * 5.) as u16).min(CREAM))
                    } else if v > 0.55 {
                        cell(b'~', SEA + 1)
                    } else if v > 0.12 {
                        cell(if v > 0.3 { b'~' } else { b'-' }, SEA)
                    } else {
                        cell(b' ', 0)
                    };
                    continue;
                }
                let on_path = (at - path).abs() < half && row > (FOOT * self.rows as f32) as usize;
                // Grass is fine far away and coarse at our feet.
                let char = if on_path {
                    if near < 0.4 { b"::.:.::"[(grain * 7.) as usize] } else { b"_.o_:._"[(grain * 7.) as usize] }
                } else if grain < 0.62 - 0.17 * ((gx * 11.).sin() + (gz * 17. + gx * 6.).sin()) - 0.3 * light {
                    b' '
                } else if near < 0.35 {
                    b".,.:'"[(grain * 5.) as usize]
                } else if near < 0.65 {
                    b",;:'\"v"[(grain * 6.) as usize]
                } else {
                    b"v\"Vw;,"[(grain * 6.) as usize]
                };
                let color = match lit {
                    0 => if on_path { 3 } else if grain > 0.8 { LAND + 1 } else { LAND },
                    1 => if on_path { 4 } else { LAND + 1 },
                    n => (n + on_path as u16 + 1).min(CREAM),
                };
                self.cells[i] = cell(char, color);
            }
        }
        let deck = top as i32 + 2;
        if ship as f32 + 8. < Self::coast(deck as f32 / self.rows as f32) * self.cols as f32 {
            self.put(r"__|__", ship + 2, deck - 2, 3);
            self.put(r"\______/", ship, deck - 1, 4);
            self.put("o", ship + 4, deck - 3, if self.tick / 4 % 2 == 0 { BLUSH } else { DARK_CLAY });
            // It says hello when the light finds it.
            if beam.0 < -0.75 && ship > 4 {
                self.put(" toot! ", ship + 6, deck - 4, CREAM);
            }
        }
    }

    fn tower(&mut self) {
        let (cx, cy) = self.lamp();
        let beam = self.beam();
        let size = self.rows as f32 / 68.;
        let (top, foot) = (cy + (10. * size) as i32, (self.rows as f32 * FOOT) as i32);
        let tall = (foot - top).max(1) as f32;
        let eyes = self.rows as f32 * HORIZON;
        for row in top..=foot + 1 {
            let k = (row - top) as f32 / tall;
            let half = (6.4 + 3.4 * k + 4. * k.powi(5)) * size;
            for dx in -half as i32..=half as i32 {
                let nx = dx as f32 / (half + 0.4);
                let round = (1. - nx * nx).sqrt();
                // The foot is a circle too: its sides end higher than its front.
                if row as f32 > foot as f32 + 1.6 * round - 0.6 {
                    continue;
                }
                // A stripe winds up it. Rings above our eyes bow upwards.
                let ring = row as f32 - (1. - round) * (eyes - row as f32) * 0.12;
                let red = (ring / (10. * size) + nx.asin() / PI * 1.1 + 40.).fract() < 0.5;
                // Lit from the left, darker to the right and downwards, and by the lamp as it turns.
                let turned = (nx * beam.0 - round * beam.1).max(0.).powi(3) * (1. - k).powi(2) * 0.35;
                let shade = (0.78 * (-0.62 * nx + 0.78 * round).max(0.) + 0.06) * (1. - 0.38 * k) + turned;
                let char = b".:-=+*#%@@"[((shade * 10.) as usize).min(9)];
                let color = match (red, shade) {
                    (true, v) if v > 0.85 => BLUSH,
                    (true, v) if v > 0.3 => CLAY,
                    (true, _) => DARK_CLAY,
                    (false, v) if v > 0.55 => CREAM,
                    (false, v) if v > 0.34 => 5,
                    (false, v) if v > 0.2 => 4,
                    (false, v) if v > 0.12 => 3,
                    _ => 2,
                };
                put(&mut self.cells, self.cols, &[char], cx + dx, row, color);
            }
        }
        for (k, dx) in [(0.24, -2), (0.5, 1), (0.74, -1)] {
            let row = top + (tall * k) as i32;
            self.put(r"/\", cx + dx - 1, row - 1, 3);
            self.put("[]", cx + dx - 1, row, CREAM);
        }
        for i in 0..4 {
            self.put([" __ ", "/  \\", "|  |", "| .|"][i as usize], cx - 2, foot - 3 + i, if i == 0 { 4 } else { BLUSH });
        }
        // The gallery, seen from below: a rail, the floor, and the shadow under it.
        let deck = (10. * size) as usize;
        let rail: String = (0..deck * 2 + 1).map(|i| if i % 3 == 0 { '|' } else { '_' }).collect();
        for (row, text, color) in [
            (top - 2, rail, 4),
            (top - 1, format!("({})", "=".repeat(deck * 2 - 1)), 5),
            (top, format!("'-{}-'", "_".repeat((deck * 2).saturating_sub(7))), 3),
            (top + 1, format!("\\{}/", "#".repeat((deck * 2).saturating_sub(7))), DARK_CLAY),
        ] {
            self.put(&text, cx - text.len() as i32 / 2, row, color);
        }

        // The lamp. It flares when the beam comes our way.
        let facing = (-beam.1).max(0.).powi(6);
        let (spin, wave) = (self.phase(0.1), self.phase(2.));
        let radius = 10. * size * self.ch as f32;
        let reach = (radius * 1.25 / self.ch as f32) as i32 + 1;
        for row in cy - reach..=(cy + reach).min(top - 3) {
            for x in cx - reach * 2..=cx + reach * 2 {
                let px = (x - cx) as f32 * self.cw as f32 / radius;
                let py = (row - cy) as f32 * self.ch as f32 / radius;
                let gap = spark(px, py, spin, 1. + 0.1 * facing).0;
                let r = (px * px + py * py).sqrt();
                let ink = 0.5 + 0.5 * (r * 7. - wave).sin();
                // White in the middle, clay at the tips.
                let hot = 1.15 - r + 0.25 * ink + facing;
                let (char, color) = if gap < 0. {
                    (BODY[((hot * 5.).clamp(0., 5.)) as usize], if hot > 0.95 { CREAM } else if hot > 0.55 { BLUSH } else { CLAY })
                } else if gap < 0.2 {
                    (b' ', 0) // room to see its shape
                } else {
                    continue;
                };
                put(&mut self.cells, self.cols, &[char], x, row, color);
            }
        }
    }

    /// Tall grass right in front of us, at both sides: a dark shape, moving in the wind.
    fn grass(&mut self) {
        let wind = self.phase(1.1);
        let size = self.rows as f32 / 68.;
        for x in 0..self.cols as i32 {
            let at = x as f32 / self.cols as f32;
            let edge = ((0.2 - at) / 0.2).max((at - 0.8) / 0.2);
            if edge <= 0. {
                continue;
            }
            let clump = ((5. + 15. * edge.powf(1.3)) * size) as i32;
            for up in 0..clump * 3 / 4 {
                put(&mut self.cells, self.cols, b" ", x, self.rows as i32 - 1 - up, 0);
            }
        }
        for x in 0..self.cols as i32 {
            let at = x as f32 / self.cols as f32;
            let own = self.grain[x as usize];
            let edge = ((0.2 - at) / 0.2).max((at - 0.8) / 0.2);
            if edge <= 0. || own < 0.3 {
                continue;
            }
            let high = ((5. + 15. * edge.powf(1.3)) * (0.5 + 0.6 * own) * size) as i32;
            for up in 0..high {
                let k = up as f32 / high as f32;
                let bend = |k: f32| (own * 14. - 9. + 2. * (wind + at * 9.).sin()) * k * k;
                let turn = bend(k + 0.1) - bend(k);
                let char = if k > 0.88 { b'\'' } else if turn > 0.35 { b'/' } else if turn < -0.35 { b'\\' } else { b'|' };
                let color = if own > 0.8 { 3 } else if own > 0.55 { LAND + 1 } else { LAND };
                put(&mut self.cells, self.cols, &[char], x + bend(k).round() as i32, self.rows as i32 - 1 - up, color);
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
            self.goal = self.cols as f32 * (0.33 + 0.1 * self.rng.next());
            self.wait = 9. + self.rng.next() * 9.;
            self.line = self.rng.pick(&LINES);
            self.said = -((self.goal - self.walker).abs() / 5. + 1.);
        }
    }

    /// The row Clawd stands on.
    fn feet(&self) -> i32 {
        (self.rows as f32 * 0.86) as i32
    }

    fn clawd(&mut self) {
        let (x, y) = (self.walker.round() as i32, self.feet() - 4);
        // Its shadow, away from the lamp.
        for row in 0..4 {
            for dx in 3..15 {
                let at = (x + dx - row * 3, y + 5 + row);
                if at.0 >= 0 && at.0 < self.cols as i32 && at.1 < self.rows as i32 && (dx + row) % 4 != 0 {
                    put(&mut self.cells, self.cols, b" ", at.0, at.1, 0);
                }
            }
        }
        let walking = (self.goal - self.walker).abs() > 0.3;
        let step = walking.then_some((self.tick / 2) as usize);
        clawd(&mut self.cells, self.cols, x, y, step, self.clock % 5.1 < 0.17, (CLAY, CREAM));
        // A lantern of its own.
        self.put("_", x + 18, y + 1, 4);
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
