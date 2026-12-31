//! Turn Back the Clock, after Limbus Company (fan art). Dante's head burns over the City and shows the
//! time, with a flame for each of the twelve Sinners at the hours. Now and then one goes out, and the
//! clock turns back until it burns again. Mephistopheles drives towards us down the street below.
//! Lengths are in heights of the display, from the point where the street ends.

use crate::art::{self, Rng, cell, put, stroke};
use std::f32::consts::{PI, TAU};

/// 0xRRGGBB: night, stone in five, gold fire in six, red in four, silver, and the Sinners.
pub const COLORS: [u32; 29] = [
    0x111012, 0x1c1a1d, 0x2b272b, 0x403a3d, 0x5e5553, 0x8a7c72, 0x2c1f0f, 0x5e4014, 0x99691d, 0xd49c35, 0xf4cd66,
    0xfff3cf, 0x4a121b, 0x821829, 0xb01c37, 0xe5506a, 0xb9bcc4, 0xd4e1e8, 0xffb1b4, 0xffef23, 0xe01b1b, 0x5468d8,
    0x5bffde, 0x8a63c8, 0xff9500, 0xc23a3a, 0xa9bd2a, 0x5f9a6c, 0xb06a3a,
];
const STONE: u16 = 1;
const FIRE: u16 = 6;
const RED: u16 = 12;
const PINK: u16 = 15;
const SILVER: u16 = 16;
const SINNER: u16 = 17;
/// By their numbers; Dante is the tenth.
const SINNERS: [&str; 12] = [
    "Yi Sang", "Faust", "Don Quixote", "Ryoshu", "Meursault", "Hong Lu", "Heathcliff", "Ishmael", "Rodion",
    "Sinclair", "Outis", "Gregor",
];
/// Dante, who only the Sinners understand.
const AGAIN: [&str; 7] = [
    "<Again. From the top.>", "<It hurts every time.>", "<Tick. Tock. Get up.>", "<Twelve flames. I counted.>",
    "<No one stays behind.>", "<You still owe me a shift.>", "<That one is on overtime.>",
];
const IDLE: [&str; 7] = [
    "<Tick. Tock.>", "<Is this street new?>", "<Who ate my seat?>", "<We have passed that lamp twice.>",
    "<Quiet. I don't trust it.>", "<Everyone still here? Good.>", "<Charon says vroom.>",
];
/// The end of the street: across from 0 to 1, and down from 0 to 1.
const END: (f32, f32) = (0.6, 0.67);
/// The clock above it, and its radius.
const CLOCK: f32 = -0.34;
const SIZE: f32 = 0.155;
/// Our eyes above the road, half the width of the street, and the length of a building.
const EYES: f32 = 0.16;
const SIDE: f32 = 0.95;
const BLOCK: f32 = 1.1;
/// The bus: its left and right side, how high it is, and where its front and back are.
const BUS: (f32, f32) = (-0.66, -0.22);
const BUS_HIGH: f32 = 0.43;
const BUS_FAR: (f32, f32) = (1.1, 2.5);
const TICKS: f64 = 8.;
/// Seconds: a flame goes out, then the clock turns back, then it's over.
const REWIND: f32 = 5.;
const DONE: f32 = 11.;

pub struct Art {
    pub cw: i32,
    pub ch: i32,
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<u16>,
    /// Seconds since midnight, for the hands. The window sets it; alone, it goes on by itself.
    pub now: f64,
    grain: Vec<f32>,
    clock: f64,
    tick: i64,
    rng: Rng,
    /// Who fell last, and how long ago. Before that, the seconds are negative.
    fallen: usize,
    since: f32,
    line: &'static str,
    said: f32,
}

/// A fixed random number from 0 to 1 for a place.
fn hash(a: i64, b: i64, c: i64) -> f32 {
    let mut h = (a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B) ^ c.wrapping_mul(0xC2B2_AE35)) as u64;
    h = (h ^ h >> 15).wrapping_mul(0x2545_F491_4F6C_DD1D);
    (h >> 40) as f32 / (1u64 << 24) as f32
}

/// Smooth noise from 0 to 1, the same again after 256 downwards.
fn noise(x: f32, y: f32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = (x - i, y - j);
    let (u, v) = (u * u * (3. - 2. * u), v * v * (3. - 2. * v));
    let at = |di: i64, dj: i64| hash(i as i64 + di, (j as i64 + dj).rem_euclid(256), 5);
    let (top, low) = (at(0, 0) + (at(1, 0) - at(0, 0)) * u, at(0, 1) + (at(1, 1) - at(0, 1)) * u);
    top + (low - top) * v
}

impl Art {
    pub fn new(width: i32, height: i32, _bar: i32, seed: u64) -> Self {
        let (cw, ch, cols, rows) = art::grid(width, height);
        let mut rng = Rng(seed | 1);
        Self {
            cw,
            ch,
            cols,
            rows,
            cells: vec![0; cols * rows],
            now: 36_500., // 10:08, as in a shop window
            grain: (0..cols * rows).map(|_| rng.next()).collect(),
            clock: 0.,
            tick: -1,
            fallen: 0,
            since: -25.,
            line: IDLE[0],
            said: -4.,
            rng,
        }
    }

    /// Moves everything on by `dt` seconds and fills `cells`.
    pub fn step(&mut self, dt: f32) {
        self.clock += f64::from(dt);
        self.now = (self.now + f64::from(dt)) % 86_400.;
        self.fate(dt);
        let tick = (self.clock * TICKS) as i64;
        if tick == self.tick {
            return;
        }
        self.tick = tick;
        self.city();
        self.fire();
        self.dante();
        self.embers();
        self.bus();
        self.words();
    }

    fn fate(&mut self, dt: f32) {
        let before = self.since;
        self.since += dt;
        self.said += dt;
        if before < 0. && self.since >= 0. {
            self.fallen = (self.rng.next() * 12.) as usize % 12;
        }
        if before < REWIND && self.since >= REWIND {
            self.line = self.rng.pick(&AGAIN);
            self.said = 0.;
        }
        if self.since > DONE {
            self.since = -35. - 45. * self.rng.next();
        }
        // Small talk, away from the falls.
        if self.said > 26. && self.since < -9. {
            self.line = self.rng.pick(&IDLE);
            self.said = 0.;
        }
    }

    /// How far the turning back is, from 0 to 1, smoothly. 0 when it isn't.
    fn rewind(&self) -> f32 {
        let k = ((self.since - REWIND) / (DONE - REWIND)).clamp(0., 1.);
        k * k * (3. - 2. * k)
    }

    /// How much the fire flares while the clock turns back.
    fn flare(&self) -> f32 {
        (self.rewind() * PI).sin().max(0.)
    }

    /// The angle something turning at `speed` has reached. Kept small, so it stays exact for weeks.
    fn phase(&self, speed: f64) -> f32 {
        (self.clock * speed % std::f64::consts::TAU) as f32
    }

    /// How far noise has moved at `speed`; it repeats after 256.
    fn drift(&self, speed: f64) -> f32 {
        (self.clock * speed % 256.) as f32
    }

    /// Where a cell is, from the end of the street.
    fn at(&self, x: i32, y: i32) -> (f32, f32) {
        let h = (self.rows as i32 * self.ch) as f32;
        let across = (x as f32 + 0.5 - self.cols as f32 * END.0) * self.cw as f32 / h;
        (across, (y as f32 + 0.5) / self.rows as f32 - END.1)
    }

    /// The other way round.
    fn to(&self, x: f32, y: f32) -> (i32, i32) {
        let h = (self.rows as i32 * self.ch) as f32;
        let col = x * h / self.cw as f32 + self.cols as f32 * END.0;
        (col.floor() as i32, ((y + END.1) * self.rows as f32).floor() as i32)
    }

    fn high(side: i64, block: i64) -> f32 {
        0.55 + 1.35 * hash(block, side, 1).powf(1.4)
    }

    /// The street: for every cell, what does the line of sight meet first?
    fn city(&mut self) {
        // We drive backwards, so that the bus stays where it is and the street runs away from us.
        let gone = -self.clock * 0.1 / f64::from(BLOCK);
        let (first, rest) = (gone.floor() as i64, (gone - gone.floor()) as f32 * BLOCK);
        let flicker = 0.88 + 0.12 * noise(self.drift(3.), 0.) + 0.5 * self.flare();
        let (smoke, ripple) = (self.drift(0.12), self.drift(0.7));
        for i in 0..self.cells.len() {
            let (x, y) = self.at((i % self.cols) as i32, (i / self.cols) as i32);
            let grain = self.grain[i];
            let side = if x < 0. { 0 } else { 1 };
            let wall = SIDE / x.abs().max(1e-3);
            let road = if y > 0. { EYES / y } else { f32::MAX };
            // The light of the clock in the haze.
            let (gx, gy) = (x, y - CLOCK);
            let glow = (-(gx * gx + gy * gy) / 0.13).exp() * flicker;

            if road < wall {
                self.cells[i] = self.road(x, road, road + rest, first, grain, flicker, ripple);
                continue;
            }
            let block = ((wall + rest) / BLOCK) as i64;
            let up = -y * wall;
            if wall < 13. && up < Self::high(side, first + block) {
                self.cells[i] = Self::facade(side, first + block, (wall + rest) % BLOCK, up, wall, grain, flicker);
                continue;
            }
            // Over that roof: the front of a higher building behind it?
            let behind = (block + 1..block + 7).find_map(|k| {
                let far = k as f32 * BLOCK - rest;
                let up = -y * far;
                (far > 0. && far < 13. && up < Self::high(side, first + k)).then_some((k, far, up))
            });
            self.cells[i] = if let Some((k, far, up)) = behind {
                let edge = Self::high(side, first + k) - up < 1.2 * far / self.rows as f32;
                let (u, v) = (((x.abs() * far - SIDE) / 0.13) as i64, (up / 0.12) as i64);
                if edge {
                    cell(b'_', STONE + 2)
                } else if hash(first + k, u * 8 + side, v + 90) > 0.93 {
                    cell(b'.', FIRE + 1)
                } else {
                    cell(if grain > 0.8 { b':' } else { b' ' }, STONE)
                }
            } else {
                // The sky: haze that drifts past, lit by the clock.
                let haze = noise(x * 5. + smoke, y * 11.) * 0.7 + noise(x * 11. - smoke, y * 23.) * 0.3;
                let light = glow * (0.35 + haze) + 0.12 * haze;
                match light + (grain - 0.5) * 0.1 {
                    l if l > 0.95 => cell(b':', FIRE + 2),
                    l if l > 0.72 => cell(if grain > 0.4 { b':' } else { b'.' }, FIRE + 1),
                    l if l > 0.42 => cell(if grain > 0.5 { b':' } else { b'.' }, FIRE),
                    l if l > 0.22 => cell(if grain > 0.6 { b'.' } else { b' ' }, FIRE),
                    _ => cell(if grain > 0.985 { b'.' } else { b' ' }, STONE + 1),
                }
            };
        }
    }

    /// The side of a building along the street.
    #[allow(clippy::too_many_arguments)]
    fn facade(side: i64, block: i64, along: f32, up: f32, far: f32, grain: f32, flicker: f32) -> u16 {
        // The clock is at the end of the street: far walls catch its light, near ones are dark.
        let light = (0.16 + 0.1 * far).min(0.75) * flicker;
        let tone = |l: f32| match l {
            l if l > 0.62 => FIRE + 1,
            l if l > 0.42 => FIRE,
            l if l > 0.27 => STONE + 1,
            _ => STONE,
        };
        let high = Self::high(side, block);
        if (high - up) < 0.02 * far {
            return cell(b'=', tone(light + 0.2) + 1);
        }
        if along < 0.028 * far {
            return cell(b'|', tone(light + 0.2));
        }
        if up < -EYES + 0.025 * far {
            return cell(b'_', STONE + 2);
        }
        // Shops and a door at the bottom, a sign on some, and windows.
        if up < -EYES + 0.15 {
            let lit = hash(block, side, 3) > 0.55 && (0.25..0.8).contains(&(along / BLOCK));
            return if lit { cell(if grain > 0.5 { b'#' } else { b'=' }, FIRE + 1) } else { cell(b':', STONE) };
        }
        if hash(block, side, 4) > 0.5 && (0.12..0.2).contains(&along) && (0.12..0.42).contains(&up) {
            let row = ((up - 0.12) / 0.03) as usize;
            return cell(b"#HX%=N8#+K"[(row + block.unsigned_abs() as usize) % 10], if row.is_multiple_of(3) { RED + 1 } else { RED + 2 });
        }
        // Far away several windows share a cell.
        let grow = if far > 5. { 4. } else if far > 2.6 { 2. } else { 1. };
        let (u, v) = (along / (0.12 * grow), (up + EYES) / (0.1 * grow));
        let own = hash(block * 2 + side, u as i64, v as i64 + 7);
        if u.fract() > 0.3 && u.fract() < 0.8 && v.fract() > 0.35 && v.fract() < 0.85 {
            if own > 0.82 {
                return cell(if far > 3.5 { b':' } else { b'#' }, if own > 0.94 { FIRE + 3 } else { FIRE + 2 });
            }
            return cell(if far > 3.5 { b'.' } else if own > 0.45 { b':' } else { b' ' }, tone(light));
        }
        // The courses of the bricks run to the end of the street.
        cell(if grain < 0.25 + light * 0.5 { if v.fract() < 0.2 { b'-' } else { b'.' } } else { b' ' }, tone(light))
    }

    /// The wet road, with the fire of the clock and the headlights in it.
    #[allow(clippy::too_many_arguments)]
    fn road(&self, x: f32, far: f32, along: f32, first: i64, grain: f32, flicker: f32, ripple: f32) -> u16 {
        let across = x * far;
        if across.abs() > SIDE * 0.86 {
            // The pavement.
            let slab = (along * 4.).fract() < 0.12;
            return cell(if slab { b'/' } else if grain > 0.75 { b'.' } else { b' ' }, STONE + 1);
        }
        if (across.abs() - SIDE * 0.85).abs() < 0.012 * far {
            return cell(b'_', STONE + 3);
        }
        let wave = noise(across * 9., along * 16. + first.rem_euclid(16) as f32 * BLOCK * 16. + ripple);
        // The fire, drawn out towards us.
        let fire = (-(x / 0.13).powi(2)).exp() * (0.4 + 0.9 * wave) * flicker;
        // Two cones from the bus.
        let ahead = (BUS_FAR.0 - far) / 0.6;
        let beam = |lamp: f32| {
            let wide = 0.07 + 0.12 * ahead;
            if ahead > 0. { (-((across - lamp) / wide).powi(2)).exp() * (1.15 - 0.7 * ahead).max(0.) } else { 0. }
        };
        let lamps = (beam(BUS.0 + 0.07) + beam(BUS.1 - 0.07)) * (0.55 + 0.7 * wave);
        let light = fire.max(lamps);
        if light > 0.22 {
            let color = match light {
                l if l > 0.95 => FIRE + 5,
                l if l > 0.72 => FIRE + 4,
                l if l > 0.5 => FIRE + 3,
                l if l > 0.34 => FIRE + 2,
                _ => FIRE + 1,
            };
            return cell(if wave > 0.6 { b'=' } else if wave > 0.35 { b'~' } else { b'-' }, color);
        }
        // Dashes along the middle.
        if across.abs() < 0.012 * far.max(0.6) && (along * 2.).fract() < 0.5 {
            return cell(b'|', STONE + 4);
        }
        match wave + grain * 0.35 {
            w if w > 0.95 => cell(b'-', STONE + 2),
            w if w > 0.72 => cell(b'.', STONE + 1),
            _ => cell(b' ', 0),
        }
    }

    /// The part of the grid around the clock, `reach` radii to each side.
    fn around(&self, reach: f32) -> impl Iterator<Item = (i32, i32, f32, f32)> + use<> {
        let (left, top) = self.to(-SIZE * reach, CLOCK - SIZE * reach);
        let (right, low) = self.to(SIZE * reach, CLOCK + SIZE * reach);
        let (cols, rows) = (self.cols as i32, self.rows as i32);
        let (x0, y0) = self.at(0, 0);
        let (x1, y1) = self.at(1, 1);
        (top.max(0)..=low.min(rows - 1)).flat_map(move |row| {
            (left.max(0)..=right.min(cols - 1)).map(move |col| {
                let (x, y) = (x0 + (x1 - x0) * col as f32, y0 + (y1 - y0) * row as f32);
                (col, row, x / SIZE, (y - CLOCK) / SIZE)
            })
        })
    }

    /// Dante's flames, black and gold.
    fn fire(&mut self) {
        let (rise, flare) = (self.drift(1.9), self.flare());
        let sway = 0.12 * self.phase(0.5).sin();
        for (col, row, x, y) in self.around(3.) {
            let up = (-y).max(0.);
            let x = x - sway * up * up * 0.5;
            // A drop: round below, drawn out to a tip above.
            let far = if y > 0. { x.hypot(y) } else { (x * (1. + 0.33 * up)).hypot(y * 0.57) };
            let wild = noise(x * 2.4 + 9., y * 1.7 + rise) * 0.65 + noise(x * 5.5, y * 3.6 + rise * 2.) * 0.35;
            let heat = 1.18 - far + (wild - 0.45) * (0.5 + 0.55 * up) + 0.22 * flare;
            if heat < 0. {
                continue;
            }
            // Black tongues inside the gold.
            let dark = noise(x * 3.2 + 40., y * 1.3 + rise * 0.8);
            let (char, color) = match heat {
                h if h < 0.07 => (b'.', FIRE + 1),
                h if h < 0.15 => (b':', FIRE + 2),
                h if h < 0.27 => (b'*', FIRE + 3),
                h if h < 0.4 => (b'%', FIRE + 4),
                _ if dark > 0.56 => (b' ', 0),
                _ if dark > 0.48 => (b':', FIRE + 1),
                h if h < 0.62 => (b'#', FIRE + 3),
                _ => (b'@', if wild > 0.5 { FIRE + 5 } else { FIRE + 4 }),
            };
            put(&mut self.cells, self.cols, &[char], col, row, color);
        }
    }

    /// The clock itself: a thick disc that looks from side to side.
    fn dante(&mut self) {
        let turn = 0.5 * self.phase(0.21).sin();
        let (wide, thick) = (turn.cos(), -turn.sin() * 0.42);
        let back = self.rewind();
        let hour = (self.now / 43_200. % 1.) as f32 * TAU - back * TAU;
        let minute = (self.now / 3_600. % 1.) as f32 * TAU - back * TAU * 3.;
        let second = (self.now.floor() / 60. % 1.) as f32 * TAU;
        // How far beside a hand, from the middle, and how far along it.
        let hand = |x: f32, y: f32, angle: f32| {
            let (s, c) = angle.sin_cos();
            ((x * c + y * s).abs(), x * s - y * c)
        };
        for (col, row, x, y) in self.around(1.5) {
            let (px, r) = (x / wide, (x / wide).hypot(y));
            if r > 1. {
                // Its side: does the disc cover this cell anywhere along its depth?
                let half = (1. - y * y).max(0.).sqrt() * wide;
                if y.abs() < 1. && x > (-half).min(thick - half) && x < half.max(thick + half) {
                    let edge = (x - thick).abs() > half - 0.07;
                    let (char, color) = if edge { (b'#', FIRE + 2) } else { (b"=-"[row as usize % 2], STONE + 3) };
                    put(&mut self.cells, self.cols, &[char], col, row, color);
                }
                continue;
            }
            let (char, color) = if r > 0.87 {
                // The rim, brighter where the fire is.
                let shine = 0.5 - 0.5 * y / r + 0.25 * (px * 3. - turn * 4.).sin();
                (b"#%@"[((shine * 3.).max(0.) as usize).min(2)], [STONE + 3, STONE + 4, FIRE + 3, FIRE + 4][((shine * 4.).max(0.) as usize).min(3)])
            } else if r > 0.8 {
                (b' ', 0)
            } else {
                let (m, h, s) = (hand(px, y, minute), hand(px, y, hour), hand(px, y, second));
                if r < 0.1 {
                    (b'@', FIRE + 5)
                } else if h.0 < 0.075 && h.1 > 0. && h.1 < 0.4 {
                    (b'#', FIRE + 4)
                } else if m.0 < 0.05 && m.1 > 0. && m.1 < 0.6 {
                    (if back > 0. && back < 1. { b'%' } else { stroke(PI / 2. - minute) }, FIRE + 4)
                } else if s.0 < 0.035 && s.1 > 0. && s.1 < 0.52 {
                    (b'.', PINK)
                } else {
                    (if r > 0.74 { b'.' } else { b' ' }, STONE + 2)
                }
            };
            put(&mut self.cells, self.cols, &[char], col, row, color);
        }
        // Two red circles, where 10 and 11 would be.
        for (angle, r) in [(-PI / 3., 0.42), (-PI / 6., 0.44)] {
            let (x, y) = self.to(angle.sin() * r * wide * SIZE, CLOCK - angle.cos() * r * SIZE);
            self.put("()", x, y, RED + 2);
        }
        // The Sinners.
        for i in 0..12 {
            let angle = (i + 1) as f32 * TAU / 12.;
            let (x, y) = self.to(angle.sin() * 0.68 * wide * SIZE, CLOCK - angle.cos() * 0.68 * SIZE);
            let out = i == self.fallen && self.since > 1.6 && self.since < DONE - 0.4;
            let dying = i == self.fallen && (0. ..=1.6).contains(&self.since);
            if out || dying && self.tick % 3 == 0 {
                self.put(" . ", x - 1, y, STONE + 3);
                continue;
            }
            let color = SINNER + i as u16;
            self.put(["(@)", "(%)", "{@}"][((self.tick / 3 + i as i64 * 5) % 3) as usize], x - 1, y, color);
            self.put(["'", ",", "`", "^"][((self.tick / 2 + i as i64 * 7) % 4) as usize], x, y - 1, color);
        }
    }

    /// Sparks that rise from the fire and drift over the street.
    fn embers(&mut self) {
        for i in 0..30 {
            let own = |k| hash(i, k, 77);
            let life = 9. + 9. * own(1);
            let age = ((self.clock / f64::from(life) + f64::from(own(2))) % 1.) as f32;
            let x = (own(3) - 0.5) * SIZE * 1.8 + age * (own(4) - 0.62) * 0.9 + 0.03 * (age * 20. + own(5) * 6.).sin();
            let y = CLOCK - SIZE * 0.8 - age * (0.1 + 0.25 * own(6)) + (age * age) * 0.45 * own(7);
            let (col, row) = self.to(x, y);
            let color = FIRE + if age < 0.25 { 4 } else if age < 0.6 { 3 } else { 2 };
            let char = if age < 0.4 { "*" } else if age < 0.75 { "'" } else { "." };
            self.put(char, col, row, color);
        }
    }

    /// Mephistopheles: a red box with the face of a steam engine.
    fn bus(&mut self) {
        let (front, rear) = BUS_FAR;
        let roof = EYES - BUS_HIGH;
        let (left, top) = self.to(BUS.0 / front, roof / front);
        let (right, low) = self.to(BUS.1 / rear, EYES / front);
        self.smoke();
        for row in top.max(0)..=low.min(self.rows as i32 - 1) {
            for col in left.max(0)..=right.min(self.cols as i32 - 1) {
                let (x, y) = self.at(col, row);
                let u = (x * front - BUS.0) / (BUS.1 - BUS.0);
                let v = (y * front - roof) / BUS_HIGH;
                let drawn = if (0. ..1.).contains(&u) {
                    if !(0. ..1.).contains(&v) { None } else { self.face(u, v) }
                } else if u >= 1. {
                    // The side we can see of it, up to where it ends.
                    let far = BUS.1 / x;
                    let v = (y * far - roof) / BUS_HIGH;
                    if !(front..rear).contains(&far) || !(0.03..1.).contains(&v) {
                        None
                    } else {
                        Some(self.flank((far - front) / (rear - front), v))
                    }
                } else {
                    None
                };
                if let Some((char, color)) = drawn {
                    put(&mut self.cells, self.cols, &[char], col, row, color);
                }
            }
        }
        let (x, y) = self.to((BUS.0 + BUS.1) / 2. / front, (roof + BUS_HIGH * 0.52) / front);
        self.put("[ L I M B U S ]", x - 7, y, FIRE + 5);
    }

    /// The front. `u` goes across and `v` down, from 0 to 1. None is where we see past it.
    fn face(&self, u: f32, v: f32) -> Option<(u8, u16)> {
        let x = (u - 0.5) * (BUS.1 - BUS.0) / BUS_HIGH;
        let grain = self.grain[((u * 97.) as usize * 61 + (v * 53.) as usize) % self.grain.len()];
        // A round roof on straight sides.
        let round = x.hypot((v - 0.5).min(0.));
        if v < 0.5 && round > 0.5 {
            return None;
        }
        // The cowcatcher: bars that spread towards the road.
        if v > 0.8 {
            let k = (v - 0.8) / 0.2;
            let half = 0.36 + 0.16 * k;
            if x.abs() > half {
                return ((v < 0.97) && x.abs() < 0.5).then_some((b'#', STONE));
            }
            let bar = (x / half * 6.).abs();
            return Some(if v > 0.96 {
                (b'=', SILVER)
            } else if bar.fract() < 0.42 {
                (if x < -0.05 { b'/' } else if x > 0.05 { b'\\' } else { b'|' }, if k < 0.4 { SILVER } else { STONE + 4 })
            } else {
                (b' ', 0)
            });
        }
        // The headlights.
        for lamp in [-0.36, 0.36] {
            let d = (x - lamp).hypot(v - 0.68);
            if d < 0.1 {
                return Some(if d < 0.065 { (b'@', FIRE + 5) } else { (b'O', FIRE + 3) });
            }
        }
        if v < 0.45 && round > 0.43 || x.abs() > 0.47 {
            return Some((b'#', if x > 0.1 { RED + 2 } else { RED + 1 }));
        }
        // The windshield is half a circle, with the light of the driver's seat behind it.
        if v < 0.44 {
            if round > 0.37 {
                return Some((b'=', STONE + 3));
            }
            if x.abs() < 0.015 {
                return Some((b'|', STONE + 3));
            }
            // Charon at the wheel, and Vergilius beside.
            let head = |hx: f32, hy: f32| (x - hx).hypot((v - hy) * 0.9) < 0.065 || (x - hx).abs() < 0.1 && v > hy + 0.07;
            if head(0.17, 0.3) {
                return Some((b'%', STONE + 1));
            }
            if head(-0.17, 0.25) {
                return Some((b'%', STONE + 1));
            }
            // A reflection crosses the glass.
            let shine = (x * 0.8 + v + self.drift(0.05).fract() * 2. - 1.).abs();
            return Some(if shine < 0.05 { (b'/', FIRE + 4) } else { (b":."[(grain * 2.) as usize], FIRE + 2) });
        }
        if v < 0.6 {
            return Some((if v < 0.47 || v > 0.57 { b'=' } else { b' ' }, SILVER));
        }
        // The smokebox: a round door with a grin.
        let door = x.hypot((v - 0.68) * 1.1);
        Some(match door {
            d if d < 0.05 => (b'O', SILVER),
            d if d < 0.13 => (b'%', STONE + 2),
            d if d < 0.17 => (b'o', STONE + 4),
            _ => (if grain > 0.4 { b'#' } else { b'%' }, if v > 0.76 { RED } else { RED + 1 }),
        })
    }

    /// The side: red below, barred windows with someone in each, and a silver wave.
    fn flank(&self, along: f32, v: f32) -> (u8, u16) {
        let seat = along * 6.;
        let wheel = |at: f32| ((along - at) * 3.2).hypot((v - 0.93) * 1.0) < 0.13;
        if wheel(0.14) || wheel(0.84) {
            return (b'@', STONE + 1);
        }
        if v > 0.93 {
            return (b' ', 0);
        }
        if v < 0.1 {
            return (b'=', STONE + 3);
        }
        if (0.2..0.46).contains(&v) {
            return match seat.fract() {
                f if f < 0.25 => (b'|', STONE + 3),
                f if (0.31..0.4).contains(&v) && f > 0.45 && f < 0.85 => (b'o', SINNER + (seat as u16 * 2).min(11)),
                _ => (b':', FIRE + 3),
            };
        }
        if (v - 0.6 - 0.04 * (along * 22.).sin()).abs() < 0.03 {
            return (b'~', SILVER);
        }
        (b'#', if v < 0.55 { STONE + 1 } else if along < 0.4 { RED + 1 } else { RED })
    }

    /// The chimney of the bus and what comes out of it.
    fn smoke(&mut self) {
        let front = BUS_FAR.0;
        let (x, y) = self.to((BUS.0 + BUS.1) / 2. / front, (EYES - BUS_HIGH) / front);
        let size = self.rows as f32 / 68.;
        let rise = self.drift(0.9);
        for up in 2..(20. * size) as i32 {
            let k = up as f32 / (20. * size);
            let middle = x as f32 - (k * k * 16. + 2. * (k * 5. - rise * 0.8).sin() * k) * size;
            let half = (2.5 + 9. * k) * size;
            for col in (middle - half) as i32..=(middle + half) as i32 {
                let side = (col as f32 - middle) / half;
                let thick = noise(col as f32 * 0.16 / size, up as f32 * 0.3 / size - rise + 256.) * 1.25 - side * side * 0.5 - k * 0.55;
                if thick > 0.12 {
                    let char = b".:*%"[((thick * 6.) as usize).min(3)];
                    put(&mut self.cells, self.cols, &[char], col, y - up, if thick > 0.4 { STONE + 3 } else { STONE + 2 });
                }
            }
        }
        self.put("[=====]", x - 3, y - 2, STONE + 4);
        self.put("|###|", x - 2, y - 1, STONE + 3);
        self.put("|###|", x - 2, y, STONE + 3);
    }

    fn put(&mut self, text: &str, x: i32, y: i32, color: u16) {
        put(&mut self.cells, self.cols, text.as_bytes(), x, y, color);
    }

    /// What Dante says, and who went out.
    fn words(&mut self) {
        let (right, y) = self.to(-SIZE * 2.1, CLOCK - SIZE * 0.9);
        if (0. ..6.).contains(&self.said) {
            let typed = ((self.said * 20.) as usize).min(self.line.len());
            let line = format!(" {} ", &self.line[..typed]);
            self.put(&line, right - self.line.len() as i32, y, FIRE + 5);
        }
        if self.since > 1. && self.since < DONE + 0.1 {
            let name = SINNERS[self.fallen];
            let back = self.since > DONE - 0.4;
            let line = format!(" {name} {} ", if back { "burns again." } else { "went out." });
            self.put(&line, right - line.len() as i32 + 2, y + 2, if back { SINNER + self.fallen as u16 } else { STONE + 4 });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_stays_in_range() {
        for (w, h) in [(1920, 1080), (1366, 768), (100, 100), (3840, 2160)] {
            let mut art = Art::new(w, h, 48, 42);
            let mut falls = 0;
            for i in 0..if w == 1366 { 10_000 } else { 1_500 } {
                let before = art.since;
                art.step(0.2);
                falls += usize::from(before < 0. && art.since >= 0.);
                assert!(art.cells.iter().all(|&c| (32..127).contains(&(c & 127)) && usize::from(c >> 7) < COLORS.len()), "{i}");
            }
            assert!(falls > 2);
        }
    }
}
