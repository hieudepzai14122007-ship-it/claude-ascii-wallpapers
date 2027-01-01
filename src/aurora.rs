//! Aurora Lake: northern lights over snowy mountains, mirrored in still water, and Clawd on a pier with a lamp.
//! Nothing is said here. The sky is made of upright characters and the water of flat ones.
//! x is to the right, y up from the water and z away from us. We look straight ahead, so what is upright in the
//! world is upright on the display: a curtain of light is a curve over the ground, and each point of it lights a
//! part of a column. Where the curtain folds back, its light adds up by itself, as it does in the real ones.

use crate::art::{self, BODY, Rng, Shape, Thing, V, along, cell, cloud, dot, glow, hash, meet, noise, smooth, spark, turn, unit};
use crate::house;

/// 0xRRGGBB: night, four hues of the lights in seven steps, then snow, wood, pines and the whale's blue, and warm light.
pub const COLORS: [u32; 56] = [
    0x0a0b0e, 0x0c1a1c, 0x103032, 0x175250, 0x237f74, 0x3cb29a, 0x7be0bf, 0xd6fbe6, 0x15132a, 0x251f4a, 0x3d3378, 0x5e4fae, 0x8b79dc,
    0xbcaef6, 0xebe4ff, 0x23121d, 0x421d33, 0x702f50, 0xa84a6f, 0xda7594, 0xf7adb9, 0xffe6e4, 0x25140f, 0x472318, 0x783c28, 0xad583d,
    0xd97757, 0xf3a97e, 0xffe3c6, 0x14161b, 0x24272f, 0x3d424d, 0x646b78, 0x959daa, 0xc8cfd8, 0xf3f6f8, 0x15100e, 0x2a1d17, 0x493124,
    0x704a34, 0x9c6a49, 0xd09a6a, 0xf5cf9c, 0x0c1112, 0x121b1a, 0x1a2825, 0x263a34, 0x375248, 0x4f7263, 0x7fa593, 0x101630, 0x1b2760,
    0x3046b0, 0x4d6bfe, 0x93a6ff, 0xfff4e0,
];
/// Each hue has seven steps.
const TEAL: u16 = 1;
const VIOLET: u16 = 8;
const ROSE: u16 = 15;
const CLAY: u16 = 22;
const SNOW: u16 = 29;
const WOOD: u16 = 36;
const PINE: u16 = 43;
const BLUE: u16 = 50;
const WHITE: u16 = 55;
/// From dark to light: the sky, the water, and all that is solid.
const SKY: &[u8; 10] = b" .':;!|I#%";
const WATER: &[u8; 10] = b" ..-~~==+#";
const SOLID: &[u8; 10] = b" .:-=+*#%@";

const LINES: f32 = 108.;
const TICKS: f64 = 6.;
/// How high we are over the water, and where the horizon is, from 0 to 1 down the display.
const EYE: f32 = 24.;
const LEVEL: f32 = 0.56;
/// The lower and the upper edge of the lights, and points along each curtain.
const LOW: f32 = 200.;
const HIGH: f32 = 330.;
const POINTS: usize = 1500;
/// Where the far shore is.
const SHORE: f32 = 470.;
/// Seconds from one whale to the next, and how long it's there.
const WHALE: f64 = 230.;
const STAYS: f32 = 34.;

/// Clawd, and its lamp.
const SEAT: V = [40.4, 4.7, 129.];
const LAMP: V = [50.6, 13.6, 133.];

const PLAIN: u8 = 0;
const DECK: u8 = 1;
/// The pier, what stands on it, and the boat beside it is drawn apart.
const PIER: [Thing; 17] = [
    (Shape::Box, [38., 50., 3.9, 4.7, 60., 140.], WOOD, 1., DECK),
    (Shape::Box, [38.2, 49.8, 2.8, 3.9, 139., 139.8], WOOD, 0.6, PLAIN),
    (Shape::Tube, [49.4, 51., -1., 7.4, 138.4, 140.], WOOD, 0.9, PLAIN),
    (Shape::Tube, [37., 38.6, -1., 7.4, 104., 105.6], WOOD, 0.9, PLAIN),
    (Shape::Tube, [49.4, 51., -1., 7.4, 104., 105.6], WOOD, 0.9, PLAIN),
    (Shape::Tube, [37., 38.6, -1., 7.4, 80., 81.6], WOOD, 0.9, PLAIN),
    (Shape::Tube, [49.4, 51., -1., 7.4, 80., 81.6], WOOD, 0.9, PLAIN),
    (Shape::Ball, [49.1, 51.3, 6.8, 8.3, 138.1, 140.3], SNOW, 1., PLAIN),
    (Shape::Ball, [36.7, 38.9, 6.8, 8.3, 103.7, 105.9], SNOW, 1., PLAIN),
    (Shape::Ball, [49.1, 51.3, 6.8, 8.3, 103.7, 105.9], SNOW, 1., PLAIN),
    (Shape::Ball, [36.7, 38.9, 6.8, 8.3, 79.7, 81.9], SNOW, 1., PLAIN),
    (Shape::Ball, [49.1, 51.3, 6.8, 8.3, 79.7, 81.9], SNOW, 1., PLAIN),
    // The post with the lamp.
    (Shape::Box, [50.2, 51., 1., 16.8, 134.4, 135.2], WOOD, 0.8, PLAIN),
    (Shape::Box, [50.2, 51., 16., 16.8, 132.4, 135.2], WOOD, 0.8, PLAIN),
    (Shape::Box, [49.3, 51.9, 15., 15.5, 131.7, 134.3], WOOD, 0.6, PLAIN),
    // A thermos and its cup.
    (Shape::Tube, [46.6, 47.9, 4.7, 7.6, 112.4, 113.7], BLUE, 1.2, PLAIN),
    (Shape::Tube, [44.9, 46., 4.7, 5.9, 111.4, 112.5], SNOW, 1., PLAIN),
];

/// Pines close to us: where they stand, and how high they are.
const PINES: [(V, f32); 8] = [
    ([-96., 4., 176.], 62.), ([-80., 3., 150.], 52.), ([-103., 6., 150.], 70.), ([-71., 2., 168.], 34.), ([-62., 1.5, 142.], 24.),
    ([118., 3., 190.], 58.), ([101., 2., 196.], 38.), ([126., 4., 176.], 66.),
];

/// Light in a cell of the sky or of what is behind the lake: its hue, and how much.
type Light = (u16, f32);

/// Something that doesn't move.
#[derive(Clone, Copy, Default)]
struct Spot {
    /// 0 if there is nothing.
    hue: u16,
    far: f32,
    tone: f32,
    /// How much of the sky it sees, and how much of the lamp.
    open: f32,
    lamp: f32,
}

pub struct Art {
    pub cw: i32,
    pub ch: i32,
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<u16>,
    /// The row of the horizon.
    level: usize,
    /// Cells for a length of one at a distance of one.
    focal: f32,
    /// The lights in each cell over the horizon: how bright, and that times how high up in the curtain.
    veil: Vec<(f32, f32)>,
    light: Vec<Light>,
    /// The mountains, and what is close to us.
    back: Vec<Spot>,
    near: Vec<Spot>,
    /// Stars, as how bright they are.
    stars: Vec<f32>,
    /// A fixed random number for each cell.
    grain: Vec<f32>,
    /// For cells of the water: if the pier is mirrored there.
    under: Vec<bool>,
    /// How strong the lights are at the left, in the middle and at the right, and their hue there.
    above: [Light; 3],
    clock: f64,
    tick: i64,
}

/// The height of the mountains behind the lake.
fn peaks(x: f32, z: f32) -> f32 {
    let ridge = |x: f32, z: f32| 1. - (2. * noise(x, z) - 1.).abs();
    let rough = 0.62 * ridge(x / 210. + 3.3, z / 210.).powi(2) + 0.26 * ridge(x / 92. + 8., z / 92. + 4.) + 0.12 * ridge(x / 37., z / 37. + 9.);
    // They rise from the shore, and leave a gap a little left of the middle.
    let gap = smooth(((x + 0.06 * z) / z).abs() * 2.6);
    smooth((z - SHORE) / 420.) * (16. + 150. * rough * (0.3 + 0.7 * gap)) + 2.5 * noise(x / 9., z / 9.) * smooth((z - SHORE) / 20.)
}

/// The bank close to us, at the left and behind the pier at the right.
fn bank(x: f32, z: f32) -> f32 {
    let coast = 8. * noise(z / 17., 2.) + 4. * noise(z / 6., 7.);
    let left = -31. - 0.36 * (z - 90.) - coast - x;
    let right = x - 92. - 0.05 * (z - 90.) - coast;
    let k = left.max(right);
    if k < 0. { -1. } else { (7. * (1. - (-k / 22.).exp()) + 1.3 * noise(x / 7., z / 7.)) * smooth(k / 5. + 0.15) * smooth((230. - z) / 30.) }
}

impl Art {
    pub fn new(width: i32, height: i32, _bar: i32, seed: u64) -> Self {
        let (cw, ch, cols, rows) = art::fine_grid(width, height, LINES, 10);
        let mut rng = Rng(seed | 1);
        let level = (rows as f32 * LEVEL) as usize;
        let sky = cols * level;
        let mut art = Self {
            cw,
            ch,
            cols,
            rows,
            cells: vec![cell(b' ', 0); cols * rows],
            level,
            // On a narrow display, less is seen at the sides.
            focal: (cols as f32 * 0.9).max(rows as f32 * 3.2 * 0.9),
            veil: vec![(0., 0.); sky],
            light: vec![(SNOW, 0.); sky],
            back: vec![Spot::default(); sky],
            near: vec![Spot::default(); cols * rows],
            stars: (0..sky)
                .map(|i| {
                    let band = cloud((i % cols) as f32 / cols as f32 * 7., (i / cols) as f32 / rows as f32 * 6. + (i % cols) as f32 / cols as f32 * 3.);
                    let star = rng.next();
                    if star > 0.997 { 0.95 } else if star > 0.988 - 0.03 * smooth((band - 0.5) * 6.) { 0.28 + 0.2 * rng.next() } else { 0. }
                })
                .collect(),
            grain: (0..cols * rows).map(|_| rng.next()).collect(),
            under: vec![false; cols * rows],
            above: [(TEAL, 0.); 3],
            clock: f64::from(rng.next()) * 400.,
            tick: -1,
        };
        art.land();
        art.shore();
        art
    }

    /// Moves everything on by `dt` seconds and fills `cells`.
    pub fn step(&mut self, dt: f32) {
        self.clock += f64::from(dt);
        let tick = (self.clock * TICKS) as i64;
        if tick == self.tick {
            return;
        }
        self.tick = tick;
        self.veil.fill((0., 0.));
        for i in 0..3 {
            self.curtain(i);
        }
        self.sky();
        self.star();
        self.trail();
        self.cabin();
        for (i, &(hue, k)) in self.light.iter().enumerate() {
            let chars = if self.back[i].hue == 0 { SKY } else { SOLID };
            self.cells[i] = tone(chars, hue, k, self.grain[i]);
        }
        let whale = self.whale();
        self.water(whale.map(|w| w.1));
        if let Some(((at, pitch), _)) = whale {
            self.back_of_it(at, pitch);
        }
        self.boat();
        self.close();
        self.clawd();
        self.lamp();
    }

    /// The angle something turning at `speed` has reached. Kept small, so it stays exact for weeks.
    fn phase(&self, speed: f64) -> f32 {
        (self.clock * speed % std::f64::consts::TAU) as f32
    }

    /// Something that moves on at `speed`, for noise. It comes round after days.
    fn drift(&self, speed: f64) -> f32 {
        (self.clock * speed % 4096.) as f32
    }

    /// The cell where a place is seen.
    fn seen(&self, p: V) -> (f32, f32) {
        (self.cols as f32 * 0.5 + p[0] / p[2] * self.focal, self.level as f32 - (p[1] - EYE) / p[2] * self.focal * 0.5)
    }

    /// The way through a cell from our eye. Its length ahead is one.
    fn ray(&self, col: usize, row: usize) -> V {
        [(col as f32 + 0.5 - self.cols as f32 * 0.5) / self.focal, (self.level as f32 - row as f32 - 0.5) * 2. / self.focal, 1.]
    }

    /// The mountains, seen once: in each column from near to far, what is higher than all before it.
    fn land(&mut self) {
        for col in 0..self.cols {
            let side = self.ray(col, 0)[0];
            let (mut top, mut z) = (self.level as i32, SHORE);
            while z < 1750. {
                let (x, y) = (side * z, peaks(side * z, z));
                // Woods along the shore.
                let wood = if z < SHORE + 90. { (3. + 11. * hash((x / 2.6) as i64, 5) * smooth((z - SHORE) / 12.)) * f32::from(u8::from(noise(x / 50., 3.) > 0.28)) } else { 0. };
                let row = self.seen([x, y + wood, z]).1.ceil() as i32;
                if row < top {
                    let n = unit([peaks(x - 4., z) - peaks(x + 4., z), 8., peaks(x, z - 4.) - peaks(x, z + 4.)]);
                    let snow = smooth((n[1] - 0.44) * 4. + (y - 40.) / 120.) * (0.75 + 0.5 * noise(x / 13., z / 13.));
                    let haze = (-(z - SHORE) / 1500.).exp();
                    // The moonless light comes from the upper left.
                    let open = (0.2 + 1.4 * dot(n, [-0.8, 0.28, -0.5]).max(0.).powf(1.4)) * haze;
                    let spot = if wood > 0. { Spot { hue: PINE, far: z, tone: 0.5, open: 0.3, lamp: 0. } } else { Spot { hue: SNOW, far: z, tone: 0.16 + 0.84 * snow, open, lamp: 0. } };
                    for r in row.max(0)..top {
                        self.back[r as usize * self.cols + col] = spot;
                    }
                    top = row;
                }
                z += 2.5 + (z - SHORE) * 0.004;
            }
        }
    }

    /// The bank, the pines and the pier, which are close to us.
    fn shore(&mut self) {
        for col in 0..self.cols {
            let side = self.ray(col, 0)[0];
            let (mut top, mut z) = (self.rows as i32, 62.);
            while z < 230. {
                let (x, y) = (side * z, bank(side * z, z));
                if y > 0. {
                    let (row, water) = (self.seen([x, y, z]).1.ceil() as i32, self.seen([x, 0., z]).1 as i32);
                    let n = unit([bank(x - 1.5, z) - bank(x + 1.5, z), 3., bank(x, z - 1.5) - bank(x, z + 1.5)]);
                    for r in row.max(0)..top.min(water + 1).min(self.rows as i32) {
                        self.near[r as usize * self.cols + col] = Spot { hue: SNOW, far: z, tone: 0.3 + 0.35 * noise(x / 9., z / 9.), open: (0.1 + 1.1 * dot(n, [0.75, 0.45, -0.2])).max(0.12), lamp: lit([x, y, z], n) };
                    }
                    top = top.min(row);
                }
                z += 0.8;
            }
        }
        for (i, &(at, tall)) in PINES.iter().enumerate() {
            let (x, low) = self.seen(at);
            let (wide, high) = (tall * 0.24 / at[2] * self.focal, tall / at[2] * self.focal * 0.5);
            for row in (low - high).max(0.) as usize..(low.max(0.) as usize).min(self.rows) {
                let v = (row as f32 - low + high) / high;
                let tier = (v * (5. + tall / 9.)).fract();
                for col in (x - wide * 1.4).max(0.) as usize..((x + wide * 1.4).max(0.) as usize).min(self.cols) {
                    let (dx, own) = ((col as f32 + 0.5 - x) / wide, hash(col as i64 + 999 * i as i64, row as i64));
                    let k = dx.abs() / (v.powf(0.85) * (0.5 + 0.62 * tier) * (0.8 + 0.35 * own)).max(0.03);
                    let trunk = v > 0.93 && dx.abs() < 0.07;
                    if (k >= 1. || v > 0.95) && !trunk {
                        continue;
                    }
                    // Snow lies on the upper side of its branches, more at the left.
                    let snowy = !trunk && tier < 0.5 && own + 0.35 * dx < 0.62 && v > 0.03;
                    let spot = &mut self.near[row * self.cols + col];
                    if spot.hue == 0 || spot.far > at[2] {
                        let lamp = lit([at[0] + dx * tall * 0.24, at[1] + tall * (1. - v), at[2]], [0., 0.3, -0.6]);
                        *spot = if snowy { Spot { hue: SNOW, far: at[2], tone: 0.62, open: 0.75 - 0.35 * dx, lamp } } else { Spot { hue: PINE, far: at[2], tone: 0.5 + 0.4 * own, open: 0.55 - 0.3 * dx, lamp } };
                    }
                }
            }
        }
        for row in 0..self.rows {
            for col in 0..self.cols {
                let (o, d) = ([0., EYE, 0.], self.ray(col, row));
                let i = row * self.cols + col;
                if let Some((far, n, thing)) = meet(PIER.iter(), o, d) && (self.near[i].hue == 0 || far < self.near[i].far) {
                    let p = along(o, d, far);
                    if p[1] < 0. {
                        continue;
                    }
                    let (mut hue, mut tone) = (thing.2, thing.3);
                    if thing.4 == DECK {
                        let board = (p[2] / 2.7).floor();
                        tone *= if n[1] < 0.5 { 0.5 } else if p[2].rem_euclid(2.7) < 0.45 { 0.35 } else { 0.7 + 0.35 * hash(board as i64, 4) };
                        // Snow at its edges, where nobody walks.
                        if n[1] > 0.5 && ((p[0] - 44.).abs() - 4.4) * 0.45 + noise(p[0] / 1.9, p[2] / 3.1) > 0.72 {
                            (hue, tone) = (SNOW, 0.85);
                        }
                    }
                    self.near[i] = Spot { hue, far, tone, open: 0.3 + 0.25 * n[1].max(0.) - 0.15 * n[0], lamp: lit(p, n) };
                }
                if row > self.level && self.near[i].hue == 0 {
                    // What the water mirrors here.
                    let far = EYE / -d[1];
                    self.under[i] = meet(PIER.iter(), [d[0] * far, 0., far], [d[0], -d[1], 1.]).is_some();
                }
            }
        }
    }

    /// One of three curtains of light. Each is a curve that wanders and folds, with rays that run along it.
    fn curtain(&mut self, which: usize) {
        let w = which as f32 * 37.;
        let slow = self.drift(0.011);
        // Each has its own times when it's bright, and some when it's gone.
        let strength = [0.5, 0., 0.1][which] + [0.8, 0.9, 0.7][which] * smooth((noise(slow * 1.1 + w, 5.) - 0.2) * 2.1);
        if strength < 0.02 {
            return;
        }
        let (run, shiver) = (self.drift(0.16), self.drift(0.55));
        let bend = [0.021, 0.034, 0.055].map(|speed| self.phase(speed) + w);
        // From far at the left to close over us at the right, the other way, or along the horizon. It swings to and
        // fro on its way, and where it swings back it folds.
        let place = |s: f32| {
            let (x, z) = match which {
                0 => (-820. + 1500. * s, 1700. - 930. * s),
                1 => (-620. + 1700. * s, 850. + 1000. * s),
                _ => (-1300. + 2600. * s, 1900.),
            };
            let (a, b, c) = ((s * 7. + bend[0]).sin(), (s * 15. - bend[1]).sin(), (s * 34. + bend[2]).sin());
            (x + 130. * a + 105. * b + 34. * c, z + 240. * (s * 5. - bend[1]).cos() + 150. * (s * 15. - bend[1] + 1.2).sin() + 45. * (s * 34. + bend[2] + 1.4).sin())
        };
        let (cx, level) = (self.cols as f32 * 0.5, self.level as f32);
        let mut last = place(0.);
        for i in 1..=POINTS {
            let s = i as f32 / POINTS as f32;
            let (x, z) = place(s);
            let long = (x - last.0).hypot(z - last.1);
            last = (x, z);
            let col = cx + x / z * self.focal - 0.5;
            if col < -1. || col > self.cols as f32 {
                continue;
            }
            let patch = 0.2 + 0.8 * smooth((noise(s * 6. - run * 0.3 + w, 3.) - 0.2) * 1.8);
            let rays = 0.35 + 0.95 * noise(s * 95. + run * 3. + w, shiver).powi(2) + 0.3 * noise(s * 260. - run * 4., shiver * 1.7);
            let ends = smooth(s * 7.) * smooth((1. - s) * 7.);
            // A curtain that is seen along its length is brighter.
            let power = strength * patch * rays * ends * (long * self.focal / z).min(1.6) * 0.85;
            if power < 0.01 {
                continue;
            }
            let tall = HIGH * (0.55 + 0.6 * noise(s * 30. + run + w, 8.));
            let up = |y: f32| level - (y - EYE) / z * self.focal * 0.5;
            let (low, high) = (up(LOW), up(LOW + tall));
            let (left, part) = (col.floor(), col - col.floor());
            for row in high.max(0.) as usize..(low.max(0.) as usize + 1).min(self.level) {
                let f = ((low - row as f32) / (low - high)).clamp(0., 1.);
                let k = power.min(1.1) * (f * 13.).min(1.) * (1. - f) * (-f * 1.7).exp();
                for (c, k) in [(left, k * (1. - part)), (left + 1., k * part)] {
                    if c >= 0. && c < self.cols as f32 {
                        let v = &mut self.veil[row * self.cols + c as usize];
                        *v = (v.0 + k, v.1 + k * f);
                    }
                }
            }
        }
    }

    /// Puts the lights, the stars and the mountains together.
    fn sky(&mut self) {
        // A soft glow around the lights, from a few cells for each place.
        let (step, cols) = (6usize, self.cols);
        let (wide, high) = (cols.div_ceil(step) + 1, self.level.div_ceil(step / 2) + 1);
        let mut soft = vec![(0f32, 0f32); wide * high];
        for (i, v) in self.veil.iter().enumerate() {
            let s = &mut soft[i / cols / (step / 2) * wide + i % cols / step];
            *s = (s.0 + v.0 / 18., s.1 + v.1 / 18.);
        }
        for _ in 0..3 {
            for (gap, n) in [(1, soft.len()), (wide, soft.len())] {
                let old = soft.clone();
                for i in gap..n - gap {
                    soft[i] = (0.5 * old[i].0 + 0.25 * (old[i - gap].0 + old[i + gap].0), 0.5 * old[i].1 + 0.25 * (old[i - gap].1 + old[i + gap].1));
                }
            }
        }
        // Which hues there are changes in some minutes.
        let turn = 0.75 * noise(self.drift(0.0083), 31.) - 0.3;
        let hue = |f: f32| match f + turn {
            f if f < 0.2 => TEAL,
            f if f < 0.34 => VIOLET,
            f if f < 0.52 => ROSE,
            _ => CLAY,
        };
        let mut above = [(0f32, 0f32); 3];
        for (i, v) in self.veil.iter().enumerate().step_by(7) {
            let a = &mut above[i % cols * 3 / cols];
            *a = (a.0 + v.0, a.1 + v.1);
        }
        let share = 3. * 7. / self.veil.len().max(1) as f32;
        self.above = above.map(|(k, f)| (hue(0.6 * f / k.max(1e-3)), (k * share * 4.5).min(1.)));
        let wink = self.tick / 9;
        for i in 0..self.light.len() {
            let (row, col) = (i / cols, i % cols);
            let own = self.grain[i];
            let back = self.back[i];
            self.light[i] = if back.hue != 0 {
                let (tint, k0) = self.glow(col);
                let k = back.tone * back.open * (0.3 + 0.55 * k0) * if back.hue == PINE { 0.5 } else { 1. };
                // Snow takes the colour of the sky.
                (if back.hue == SNOW && own < 0.2 + 0.8 * k0 { tint } else { back.hue }, k)
            } else {
                let (x, y) = (col as f32 / step as f32, row as f32 / (step / 2) as f32);
                let (c, r, fx, fy) = (x as usize, y as usize, x.fract(), y.fract());
                let at = |dx: usize, dy: usize| soft[((r + dy).min(high - 1)) * wide + (c + dx).min(wide - 1)];
                let mix = |k: fn((f32, f32)) -> f32| (k(at(0, 0)) * (1. - fx) + k(at(1, 0)) * fx) * (1. - fy) + (k(at(0, 1)) * (1. - fx) + k(at(1, 1)) * fx) * fy;
                let (k, f) = (self.veil[i].0 + 0.7 * mix(|s| s.0), self.veil[i].1 + 0.7 * mix(|s| s.1));
                let star = self.stars[i] * if self.stars[i] > 0.9 && hash(i as i64, wink) > 0.8 { 0.55 } else { 1. };
                if star > k * 1.6 { (SNOW, star) } else { (hue(f / k.max(1e-3) + (own - 0.5) * 0.09), 0.97 * k / (0.45 + k)) }
            };
        }
        // Mist over the far shore.
        let drift = self.drift(0.05);
        for row in self.level.saturating_sub(7)..self.level {
            let low = (self.level - row) as f32;
            for col in 0..cols {
                let k = 0.3 * (-low * low / 13.).exp() * smooth((noise(col as f32 / 34. + drift, low / 5. + drift * 0.3) - 0.3) * 2.2);
                let l = &mut self.light[row * cols + col];
                if k > l.1 {
                    *l = (SNOW, k);
                }
            }
        }
    }

    /// The light of the sky over a column: between the left, the middle and the right.
    fn glow(&self, col: usize) -> Light {
        let x = (col as f32 / self.cols as f32 * 3. - 0.5).clamp(0., 1.999);
        let (i, f) = (x as usize, x.fract());
        (self.above[if f < 0.5 { i } else { i + 1 }].0, self.above[i].1 * (1. - f) + self.above[i + 1].1 * f)
    }

    /// The Claude spark, small and far: the star that stays where it is.
    fn star(&mut self) {
        let (cx, cy) = (self.cols as f32 * 0.235, self.level as f32 * 0.27);
        let size = (self.cols as f32 / 55.).max(3.);
        let (spin, breath) = (self.phase(0.05), 1. + 0.05 * self.phase(0.7).sin());
        for dy in -(size as i32)..=size as i32 {
            for dx in -(size * 2.) as i32..=(size * 2.) as i32 {
                let (x, y) = (dx as f32 / size, dy as f32 * 2. / size);
                let (r, gap) = (x.hypot(y), spark(x, y, spin, breath).0);
                let (col, row) = ((cx + dx as f32) as i32, (cy + dy as f32) as i32);
                if row < 0 || row >= self.level as i32 || col < 0 || col >= self.cols as i32 {
                    continue;
                }
                let l = &mut self.light[row as usize * self.cols + col as usize];
                if gap < 0.05 {
                    *l = (CLAY, 1.05 - 0.45 * r);
                } else if r < 2. && l.1 < 0.34 - 0.17 * r {
                    *l = (CLAY, 0.34 - 0.17 * r);
                }
            }
        }
    }

    /// Now and then a falling star.
    fn trail(&mut self) {
        let (n, t) = ((self.clock / 47.) as i64, (self.clock % 47.) as f32);
        if t > 1.1 {
            return;
        }
        let (x, y) = (self.cols as f32 * (0.3 + 0.55 * hash(n, 1)), self.level as f32 * (0.05 + 0.25 * hash(n, 2)));
        for i in 0..14 {
            let k = t * 46. - i as f32 * 1.5;
            let (col, row) = ((x - k) as i32, (y + k * 0.3) as i32);
            if k > 0. && col >= 0 && col < self.cols as i32 && row >= 0 && row < self.level as i32 && self.back[row as usize * self.cols + col as usize].hue == 0 {
                self.light[row as usize * self.cols + col as usize] = (SNOW, (1. - i as f32 / 14.) * (1.1 - t));
            }
        }
    }

    /// Somebody lives across the lake.
    fn cabin(&mut self) {
        let (x, _) = self.seen([-118., 0., SHORE]);
        let (x, low) = (x as i32, self.level as i32 - 1);
        let mut put = |dx: i32, dy: i32, l: Light| {
            let (col, row) = (x + dx, low + dy);
            if col >= 0 && col < self.cols as i32 && row >= 0 {
                self.light[row as usize * self.cols + col as usize] = l;
            }
        };
        for dx in 0..7 {
            put(dx, 0, if dx == 2 || dx == 4 { (CLAY, 0.9) } else { (WOOD, 0.3) });
            put(dx, -1, (SNOW, 0.45));
        }
        for dx in 1..6 {
            put(dx, -2, (SNOW, 0.3));
        }
    }

    /// The whale, if it's there: where it is and how it's tilted, and how far its rings have gone.
    fn whale(&self) -> Option<((V, f32), (V, f32))> {
        let t = (self.clock % WHALE) as f32 - 20.;
        if !(0. ..STAYS).contains(&t) {
            return None;
        }
        // It comes up, rolls over, and goes down.
        let k = t / 15.;
        let (side, far) = (-30. + 60. * hash((self.clock / WHALE) as i64, 3), 330.);
        let at = [side - 16. * (k - 0.5), -19. + 17.5 * (k.min(1.) * std::f32::consts::PI).sin() - 60. * (k - 0.9).max(0.), far];
        Some(((at, 0.75 * (0.5 - k.min(1.))), ([side - 4., 0., far], (t - 2.).max(0.))))
    }

    fn back_of_it(&mut self, at: V, pitch: f32) {
        // Its size there, for the one from the house.
        const SIZE: f32 = 2.3;
        let (x, _) = self.seen(at);
        let (wide, top) = (48. / at[2] * self.focal, self.seen([at[0], 34., at[2]]).1);
        let (sin, cos) = pitch.sin_cos();
        // It swims to the left, and its own x is ahead.
        let own = |p: V| {
            let (a, b) = (-(p[0] - at[0]) / SIZE, (p[1] - at[1]) / SIZE);
            [a * cos + b * sin, b * cos - a * sin, (p[2] - at[2]) / SIZE]
        };
        for row in top.max(0.) as usize..(self.seen([0., 0., at[2] - 14.]).1 as usize + 1).min(self.rows) {
            for col in (x - wide).max(0.) as usize..((x + wide).max(0.) as usize).min(self.cols) {
                let d = self.ray(col, row);
                let mut t = at[2] - 26.;
                let mut free = 9.;
                while t < at[2] + 26. {
                    free = house::body(own(along([0., EYE, 0.], d, t)), 0.6);
                    if free < 0.05 {
                        break;
                    }
                    t += (free * 0.75 * SIZE).max(0.1);
                }
                let p = along([0., EYE, 0.], d, t);
                if free > 0.2 || p[1] < 0. {
                    continue;
                }
                let n = unit(std::array::from_fn(|k| {
                    let (mut a, mut b) = (p, p);
                    a[k] += 0.4;
                    b[k] -= 0.4;
                    house::body(own(a), 0.6) - house::body(own(b), 0.6)
                }));
                let k = 0.12 + 0.5 * n[1].max(0.) * (0.45 + self.glow(col).1) + 0.2 * (-n[0]).max(0.);
                // The water mirrors it, and shakes that.
                let low = 2 * self.seen([0., 0., at[2] - 8.]).1 as usize - row;
                let c = (col as f32 + 1.6 * (low as f32 * 1.9 + self.phase(0.75)).sin()) as usize;
                if low < self.rows && c < self.cols && self.near[low * self.cols + c].hue == 0 {
                    self.cells[low * self.cols + c] = tone(WATER, BLUE, 0.2 + 0.45 * k, self.grain[low * self.cols + c]);
                }
                self.cells[row * self.cols + col] = cell(SOLID[(2.5 + k * 7.).clamp(3., 9.) as usize], BLUE + (1.2 + k * 4.5).clamp(1., 4.) as u16);
            }
        }
        // Its breath.
        let t = (self.clock % WHALE) as f32 - 20. - 3.6;
        if (0. ..3.4).contains(&t) {
            for i in 0..46 {
                let (a, b) = (hash(i, 1) - 0.5, hash(i, 2));
                let up = (t * 11. - 2.4 * t * t) * (0.35 + 0.65 * b);
                let p = [at[0] - 20. + a * (2. + up * 0.75) + t * 1.2, 7. + up, at[2] - 1.];
                let (x, y) = self.seen(p);
                self.dot(if up > 9. { b'.' } else { b':' }, x, y, SNOW + if t > 2.3 { 3 } else { 5 });
            }
        }
    }

    /// Writes one character, if it's on the display.
    fn dot(&mut self, char: u8, x: f32, y: f32, color: u16) {
        if x >= 0. && y >= 0. && x < self.cols as f32 && y < self.rows as f32 {
            self.cells[y as usize * self.cols + x as usize] = cell(char, color);
        }
    }

    /// The lake. It mirrors the sky, shaken more the closer it is.
    fn water(&mut self, rings: Option<(V, f32)>) {
        let lamp = self.seen([LAMP[0], 0., LAMP[2] + 4.]);
        let (a, b, c) = (self.phase(0.75), self.phase(0.47), self.phase(0.31));
        for row in self.level..self.rows {
            let down = (row - self.level) as f32 + 0.5;
            let z = EYE * self.focal * 0.5 / down;
            let near = (down / 46.).min(1.3);
            // Gusts: bands where it's rougher.
            let rough = 0.35 + 0.9 * noise(z / 42., self.drift(0.04));
            let (up, side) = (0.5 + 3.4 * near * rough, 0.3 + 2.6 * near * rough);
            let (p, q) = ((z * 0.42 + b * 2.).sin() * 2. + a, z * 0.23 - b + 2. * (z * 0.11 + c).sin());
            let size = z / self.focal;
            for col in 0..self.cols {
                let i = row * self.cols + col;
                if self.near[i].hue != 0 {
                    continue;
                }
                let x = (col as f32 - self.cols as f32 * 0.5) * size;
                let mut crest = 0.;
                let mut wave = 0.6 * (x * 0.16 + p).sin() + 0.4 * (x * 0.37 - q).sin();
                if let Some((at, t)) = rings {
                    // Rings go out from where the whale was.
                    let r = (x - at[0]).hypot((z - at[2]) * 0.8);
                    let edge = r - 9. * t;
                    crest = (r * 0.17 - t * 1.53).sin() * (-t / 24.).exp() * smooth((34. - t) / 8.) * if edge > 0. { (-edge * edge / 60.).exp() } else { (edge / 190.).exp() };
                    wave += 2.6 * crest;
                }
                let from = self.level as f32 - down * 1.02 + wave * up;
                let (r, c) = ((from as i32).clamp(0, self.level as i32 - 1) as usize, (col as f32 + wave * side) as i32);
                let (hue, mut k) = self.light[r * self.cols + c.clamp(0, self.cols as i32 - 1) as usize];
                // Flatter places mirror less, and where a wave leans to us it's dark.
                k *= (0.78 - 0.2 * near) * (1. - 0.3 * near * (wave * 1.7).sin().max(0.));
                if self.under[i] {
                    k *= 0.22;
                }
                // The rings catch the light of the whole sky.
                let hue = if crest > k { self.glow(col).0 } else { hue };
                k = k.max(crest);
                let own = self.grain[i];
                // The lamp draws a broken line.
                let dx = (col as f32 - lamp.0 + wave * 2.2 * side) / (3.5 + 5. * ((row as f32 - lamp.1) / 20.).abs());
                let shine = 0.85 * glow(dx * dx, 1.) * glow((row as f32 - lamp.1 - 3.).powi(2), 15.) * (0.55 + 0.45 * (down * 1.9 + wave * 2.5 + a * 3.).sin());
                self.cells[i] = if shine > k.max(0.1) { tone(WATER, CLAY, shine, own) } else { tone(WATER, hue, k + if wave > 0.82 { 0.05 } else { 0. }, own) };
            }
        }
    }

    /// Draws what is close and stands still, in the light of the sky and of the lamp.
    fn close(&mut self) {
        let flame = self.flame();
        for i in 0..self.near.len() {
            let s = self.near[i];
            if s.hue == 0 {
                continue;
            }
            let (tint, k) = self.glow(i % self.cols);
            let (sky, lamp) = (s.open * (0.62 + 0.55 * k), s.lamp * flame);
            let own = self.grain[i];
            let hue = if lamp > sky && s.hue == SNOW { WOOD } else if s.hue == SNOW && own < 0.1 + 0.6 * k { tint } else { s.hue };
            self.cells[i] = tone(SOLID, hue, s.tone * (sky + lamp), own);
        }
        // Reeds at the bank.
        for i in 0..26i64 {
            let z = 92. + 70. * hash(i, 21);
            let x = -35. - 0.36 * (z - 90.) + 7. * hash(i, 22);
            let lean = 0.9 * (self.phase(0.33) + i as f32 * 0.7).sin();
            let (_, y) = self.seen([x, 0., z]);
            let tall = 3. + 5. * hash(i, 23);
            for j in 0..tall as i32 {
                let k = j as f32 / tall;
                let (col, _) = self.seen([x + lean * k * k * 2., 0., z]);
                self.dot(if j + 1 == tall as i32 { b'\'' } else { b'|' }, col, y - j as f32, WOOD + 2 + u16::from(j + 2 > tall as i32));
            }
        }
    }

    /// How bright the lamp is. It flickers a little.
    fn flame(&self) -> f32 {
        0.9 + 0.1 * noise(self.drift(1.3), 2.) + 0.05 * self.phase(0.9).sin()
    }

    /// A rowing boat that is tied to the pier, and rocks.
    fn boat(&mut self) {
        let (bob, tilt) = (0.22 * self.phase(0.8).sin(), 0.05 * self.phase(0.53).sin());
        let (at, yaw) = ([26.5, 0.9 + bob, 118.], 0.32 + 0.05 * self.phase(0.21).sin());
        const HULL: [f32; 6] = [-4.6, 4.6, -3.4, 3.4, -13., 13.];
        let (x, y) = self.seen(at);
        let size = self.focal / at[2];
        let flame = self.flame();
        for row in (y - 6. * size * 0.5).max(0.) as usize..((y + 9. * size * 0.5).max(0.) as usize).min(self.rows) {
            for col in (x - 12. * size).max(0.) as usize..((x + 12. * size).max(0.) as usize).min(self.cols) {
                let d = self.ray(col, row);
                let (o, way) = (turn([-at[0], EYE - at[1], -at[2]], -yaw), turn(d, -yaw));
                // Its rim is a flat cut through an egg, higher at the ends.
                let rim = |p: V| 1. + 0.012 * p[2] * p[2] + tilt * p[0];
                let inside = |p: V| (p[0] / 4.5).powi(2) + (p[2] / 12.7).powi(2) < 1.;
                let t = (1.4 - o[1]) / way[1];
                let over = along(o, way, t);
                let hit = if inside(over) {
                    // Into the boat: benches, and the far side.
                    let bench = (over[2].abs() - 4.5).abs() < 1.1;
                    Some((over, [0., 1., 0.], if bench { 1. } else { 0.28 }))
                } else {
                    art::enter(Shape::Ball, &HULL, o, way).map(|(t, n)| (along(o, way, t), n)).filter(|h| h.0[1] < rim(h.0)).map(|(p, n)| (p, n, if rim(p) - p[1] < 0.75 { 1.25 } else { 0.6 }))
                };
                if let Some((p, n, k)) = hit && p[1] + at[1] > 0. {
                    let (p, n) = (turn(p, yaw), turn(n, yaw));
                    let light = 0.34 + 0.4 * self.glow(col).1 + 1.1 * flame * lit([p[0] + at[0], p[1] + at[1], p[2] + at[2]], n);
                    self.cells[row * self.cols + col] = tone(SOLID, WOOD, light * k, self.grain[row * self.cols + col]);
                }
            }
        }
    }

    /// Clawd sits at the edge with its legs over the water, and looks at the sky. Sometimes it looks round.
    fn clawd(&mut self) {
        let t = self.clock / 17.;
        let way = |n: i64| [1.5, 2.2, 1.1, 1.9, 0.55][(hash(n, 9) * 5.) as usize];
        let yaw = way(t as i64 - 1) + (way(t as i64) - way(t as i64 - 1)) * smooth(t.fract() as f32 * 7.);
        let mut parts = art::crab(CLAY, (0., 0.), None, self.clock % 5.3 < 0.2);
        // It breathes, its legs hang down and swing, and it wears a scarf.
        let breath = 0.07 * self.phase(1.2).sin();
        for (i, part) in parts.iter_mut().enumerate() {
            if (3..7).contains(&i) {
                let swing = 0.35 * (self.phase(0.9) + i as f32 * 1.3).sin();
                part.1 = [part.1[0], part.1[1], -1.4 + swing * 0.3, 1.2, -2.6 + swing, -1.6 + swing];
            } else {
                part.1[3] += breath;
            }
        }
        parts.push((Shape::Box, [-3.7, 3.7, 1.2, 2.2, -2.15, 2.15], BLUE, 1., PLAIN));
        parts.push((Shape::Box, [2., 3.2, -0.6, 1.4, 1.9, 2.5], BLUE, 0.9, PLAIN));
        let (x, y) = self.seen([SEAT[0], SEAT[1] + 2.5, SEAT[2]]);
        let size = self.focal / SEAT[2];
        let flame = self.flame();
        for row in (y - 5. * size * 0.5).max(0.) as usize..((y + 6. * size * 0.5).max(0.) as usize).min(self.rows) {
            for col in (x - 7. * size).max(0.) as usize..((x + 7. * size).max(0.) as usize).min(self.cols) {
                let d = self.ray(col, row);
                let o = turn([-SEAT[0], EYE - SEAT[1], -SEAT[2]], -yaw);
                let Some((far, n, part)) = meet(parts.iter(), o, turn(d, -yaw)) else { continue };
                let i = row * self.cols + col;
                if self.near[i].hue != 0 && self.near[i].far < far {
                    continue;
                }
                let (p, n) = (along([0., EYE, 0.], d, far), turn(n, yaw));
                let k = 0.24 + 0.35 * self.glow(col).1 * (0.5 + 0.5 * n[1]) + 1.15 * flame * lit(p, n);
                self.cells[i] = match part.2 {
                    0 => cell(b' ', 0),
                    BLUE => cell(SOLID[(4. + k * 5.).clamp(4., 9.) as usize], BLUE + (1. + k * 4.).clamp(2., 4.) as u16),
                    hue => cell(SOLID[(4.6 + k * 4.6).clamp(5., 9.) as usize], hue + (1.9 + k * 3.6).clamp(2., 5.) as u16),
                };
            }
        }
        // Steam from the cup.
        for i in 0..4 {
            let k = ((self.clock * 0.17 + f64::from(i) / 4.) % 1.) as f32;
            let (x, y) = self.seen([45.4 + 0.5 * (k * 6. + i as f32).sin(), 6.2 + 4.5 * k, 111.9]);
            self.dot(if k < 0.5 { b'~' } else { b'.' }, x, y, SNOW + if k < 0.6 { 4 } else { 2 });
        }
    }

    fn lamp(&mut self) {
        let (x, y) = self.seen(LAMP);
        let size = self.focal / LAMP[2];
        let flame = self.flame();
        for dy in -(size * 1.6) as i32..=(size * 1.6) as i32 {
            for dx in -(size * 3.2) as i32..=(size * 3.2) as i32 {
                let (a, b) = (dx as f32 / size, dy as f32 * 2. / size);
                let (col, row) = (x + dx as f32, y + dy as f32);
                if a.abs() < 1.1 && b.abs() < 1.5 {
                    self.dot(BODY[if a.abs() < 0.6 { 5 } else { 3 }], col, row, if a.abs() < 0.7 { WHITE } else { CLAY + 5 });
                } else if hash(i64::from(dx), i64::from(dy) + 70) < 0.75 * flame * glow(a * a + b * b, 2.3) && row >= 0. && col >= 0. && row < self.rows as f32 && col < self.cols as f32 && self.cells[row as usize * self.cols + col as usize] & 127 == 32 {
                    self.dot(b'.', col, row, CLAY + 3);
                }
            }
        }
    }
}

/// How much of the lamp reaches a place.
fn lit(p: V, n: V) -> f32 {
    let to = [LAMP[0] - p[0], LAMP[1] - p[1], LAMP[2] - p[2]];
    let d2 = dot(to, to);
    1.5 * (0.2 + 0.8 * (dot(to, n) / d2.sqrt().max(0.1)).max(0.)) / (1. + d2 / 75.) * smooth(2. - d2 / 1600.)
}

/// The character and colour for so much light.
fn tone(chars: &[u8; 10], hue: u16, k: f32, own: f32) -> u16 {
    let level = k * 9.4 + (own - 0.5) * 0.9;
    if level < 1. {
        return cell(b' ', 0);
    }
    let most = if hue == BLUE { 4. } else { 6. };
    cell(chars[level.min(9.) as usize], hue + (k * (most + 0.9) + (own - 0.5) * 0.5).clamp(0., most) as u16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lake_stays_in_range() {
        for (w, h) in [(1920, 1080), (1366, 768), (100, 100), (3840, 2160)] {
            let mut art = Art::new(w, h, 48, 42);
            let (mut whale, mut still, mut bright) = (false, false, false);
            for i in 0..if w == 1366 { 2_400 } else { 300 } {
                art.step(0.25);
                assert!(art.cells.iter().all(|&c| (32..127).contains(&(c & 127)) && usize::from(c >> 7) < COLORS.len()), "{i}");
                assert!(art.light.iter().all(|l| l.1.is_finite()), "{i}");
                whale |= art.whale().is_some();
                let most = art.above.iter().map(|a| a.1).fold(0., f32::max);
                (still, bright) = (still || most < 0.35, bright || most > 0.7);
            }
            // In ten minutes there is a whale, a faint sky and a bright one.
            assert!(w != 1366 || whale && still && bright, "{whale} {still} {bright}");
        }
    }
}
