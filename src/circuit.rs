//! Small Signal: a circuit at work. A sine wave comes in along the wire, the diode lets its upper half
//! through, the op-amp makes that bigger (and clips it when it is too big), and the transistor drives
//! the lamp, which is the spark. It lights up when a wave gets there. Clawd goes from part to part.
//! The board is a place in 3D: x to the right, y up and z away from us.

use crate::art::{self, BODY, Rng, cell, clawd, put, spark};
use std::f32::consts::TAU;

/// 0xRRGGBB: night, the board in four, copper in four, clay to cream in five, grey in five, the lower
/// half of a wave in two, the rings of a resistor, and a green light off and on.
pub const COLORS: [u32; 26] = [
    0x111114, 0x1d3027, 0x2a4a3b, 0x3d6a54, 0x5f9478, 0x3a2a20, 0x62432d, 0x9a6a45, 0xcf9a66, 0x5a3025, 0x96503a,
    0xd97757, 0xeda082, 0xf3e9dc, 0x1f1f23, 0x303035, 0x4a4a4f, 0x747276, 0xaaa5a2, 0x2f4850, 0x5a8391, 0x8a5230,
    0xc0453a, 0xd8b440, 0x2f5a35, 0x86c46a,
];
const BOARD: &[u16] = &[1, 2, 3, 4];
const COPPER: &[u16] = &[5, 6, 7, 8];
const GLASS: &[u16] = &[9, 10, 11, 12, 13];
const GREY: &[u16] = &[14, 15, 16, 17, 18];
const TIN: &[u16] = &[14, 15, 19, 19, 20];
const TAN: &[u16] = &[5, 6, 7, 8, 13];
const DARK_CLAY: u16 = 10;
const CLAY: u16 = 11;
const BLUSH: u16 = 12;
const CREAM: u16 = 13;
const SILK: u16 = 17;
const SEA: u16 = 19;
const SHADES: &[u8; 10] = b" .:-=+*#%@";

/// Where we stand, how far we look down, and how narrow the view is.
const EYE: [f32; 3] = [0., 4.5, -5.];
const PITCH: f32 = 0.45;
const FOCUS: f32 = 1.15;
/// The wire: its height and how far away it is, and where the parts are on it.
const WIRE: f32 = 0.55;
const ROW: f32 = 2.2;
const DIODE: f32 = -3.1;
const OPAMP: f32 = 0.;
const BJT: f32 = 3.4;
/// The spark, and the copper from the transistor to it.
const LAMP: [f32; 3] = [1.7, 2.25, 7.];
const LAMP_SIZE: f32 = 1.7;
const TRACE: [(f32, f32); 5] = [(BJT, ROW), (4.5, ROW), (4.5, 4.2), (1.7, 6.2), (1.7, 7.)];
/// A wave: its length, how fast it goes, and what happens to it.
const WAVE: f32 = 2.6;
const SPEED: f64 = 0.5;
const DROP: f32 = 0.1;
const GAIN: f32 = 3.2;
const RAIL: f32 = 1.3;
const TICKS: f64 = 8.;
/// Volts for a height of 1, which makes DROP the 0.7 volts of silicon.
const VOLTS: f32 = 7.;
/// The lights of the level meter.
const LEDS: i32 = 9;
/// Jumper wires: from, to, how high they rise, and the colour.
const JUMPERS: [((f32, f32), (f32, f32), f32, u16); 5] = [
    ((-6.6, 0.4), (-1.3, 5.7), 2.1, 22), ((6.3, 0.2), (3., 5.2), 2.4, 23), ((-7.6, 6.), (0.6, 9.2), 2., 24),
    ((5.4, 8.2), (8.6, 3.4), 1.7, 20), ((-3.9, 7.), (2.8, 8.4), 1.5, 22),
];

struct Part {
    at: f32,
    symbol: &'static [&'static str],
    name: &'static str,
    lines: [&'static str; 6],
}

const PARTS: [Part; 3] = [
    Part {
        at: DIODE,
        symbol: &[
            r"      |\  |      ", r"      | \ |      ", r"------|  >|------", r"      | / |      ",
            r"      |/  |      ",
        ],
        name: "D1  1N4148",
        lines: [
            "One way only. I checked.", "No returns, no refunds.", "It takes 0.7 volts. Every time.",
            "The arrow is not a suggestion.", "Bad days bounce off here.", "Half a wave is still a wave.",
        ],
    },
    Part {
        at: OPAMP,
        symbol: &[
            r"     |\          ", r"-----|- \        ", r"     |   >-------", r"-----|+ /        ",
            r"     |/          ",
        ],
        name: "U1  LM358",
        lines: [
            "It makes a big deal of everything.", "Feedback keeps it humble.", "It clipped. Too much ambition.",
            "Nothing goes in. Officially.", "Infinite gain, finite patience.", "Both inputs agree. Suspicious.",
        ],
    },
    Part {
        at: BJT,
        symbol: &[
            r"         /---- C ", r"       |/        ", r" B ----|         ", r"       |\        ",
            r"         \>--- E ",
        ],
        name: "Q1  2N3904",
        lines: [
            "A small push, a big river.", "All your base.", "Saturated. Me too.", "Beta is more of a mood.",
            "The arrow always points out.", "It's not a switch. It's a choice.",
        ],
    },
];

/// What a cell shows when nothing moves. The view never changes, so this is worked out once.
#[derive(Clone, Copy)]
struct Spot {
    far: f32,
    char: u8,
    ramp: &'static [u16],
    tone: f32,
    /// How much of the lamp's light gets here.
    glow: f32,
    /// How far along the copper to the lamp this is; negative elsewhere.
    along: f32,
    /// Where on another copper line it is, for the pulses that run there; negative elsewhere.
    line: f32,
    /// Which thing it is, and which of its faces; negative for the board.
    face: i32,
}

enum Shape {
    Block([f32; 3], [f32; 3]),
    /// Along x: the middle, the radius and half the length.
    Lying([f32; 3], f32, f32),
    /// Upright: the middle of its foot, the radius, the height, and where a flat front cuts it.
    Standing([f32; 3], f32, f32, f32),
}

/// What it's made of, for the drawing on it.
#[derive(Clone, Copy, PartialEq)]
enum Look {
    Chip,
    Metal,
    Diode,
    Resistor,
    Can,
    Coil,
    Tiny,
    Led,
}

pub struct Art {
    pub cw: i32,
    pub ch: i32,
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<u16>,
    grain: Vec<f32>,
    still: Vec<Spot>,
    /// Which light of the meter a cell belongs to, or -1.
    leds: Vec<i8>,
    clock: f64,
    tick: i64,
    rng: Rng,
    walker: f32,
    stop: usize,
    wait: f32,
    said: f32,
    line: &'static str,
}

impl Shape {
    /// Where a ray from our eyes meets it first: how far, and which way the surface faces.
    fn hit(&self, d: [f32; 3]) -> Option<(f32, [f32; 3])> {
        let point = |t: f32| [EYE[0] + d[0] * t, EYE[1] + d[1] * t, EYE[2] + d[2] * t];
        match *self {
            Shape::Block(low, high) => {
                let (mut near, mut far, mut side) = (0f32, f32::MAX, 0);
                for i in 0..3 {
                    let inv = 1. / if d[i].abs() < 1e-6 { 1e-6 } else { d[i] };
                    let (a, b) = ((low[i] - EYE[i]) * inv, (high[i] - EYE[i]) * inv);
                    if a.min(b) > near {
                        (near, side) = (a.min(b), i);
                    }
                    far = far.min(a.max(b));
                }
                let mut normal = [0.; 3];
                normal[side] = -d[side].signum();
                (near > 0. && near < far).then_some((near, normal))
            }
            Shape::Lying(c, r, half) => {
                let (y, z) = (EYE[1] - c[1], EYE[2] - c[2]);
                let (a, b) = (d[1] * d[1] + d[2] * d[2], y * d[1] + z * d[2]);
                let root = b * b - a * (y * y + z * z - r * r);
                let t = (-b - root.max(0.).sqrt()) / a;
                let p = point(t);
                (root > 0. && t > 0. && (p[0] - c[0]).abs() < half)
                    .then_some((t, [0., (p[1] - c[1]) / r, (p[2] - c[2]) / r]))
            }
            Shape::Standing(c, r, high, cut) => {
                let inside = |p: [f32; 3]| {
                    (p[0] - c[0]).hypot(p[2] - c[2]) < r && p[2] > c[2] - cut - 1e-3 && p[1] > c[1] && p[1] < c[1] + high + 1e-3
                };
                let top = (c[1] + high - EYE[1]) / d[1];
                let flat = (c[2] - cut - EYE[2]) / d[2];
                let (x, z) = (EYE[0] - c[0], EYE[2] - c[2]);
                let (a, b) = (d[0] * d[0] + d[2] * d[2], x * d[0] + z * d[2]);
                let root = b * b - a * (x * x + z * z - r * r);
                let round = (-b - root.max(0.).sqrt()) / a;
                let p = point(round);
                let mut best = None;
                if top > 0. && inside(point(top)) {
                    best = Some((top, [0., 1., 0.]));
                } else if cut < r && inside(point(flat)) {
                    best = Some((flat, [0., 0., -1.]));
                } else if root > 0. && round > 0. && p[1] > c[1] && p[1] < c[1] + high && p[2] > c[2] - cut {
                    best = Some((round, [(p[0] - c[0]) / r, 0., (p[2] - c[2]) / r]));
                }
                best
            }
        }
    }
}

/// Everything on the board.
fn things() -> Vec<(Shape, Look)> {
    let chip = |x: f32, z: f32, wide: f32, high: f32, deep: f32| {
        (Shape::Block([x - wide, 0.2, z - deep], [x + wide, 0.2 + high, z + deep]), Look::Chip)
    };
    let mut all = vec![
        (Shape::Lying([DIODE, WIRE, ROW], 0.34, 0.62), Look::Diode),
        chip(OPAMP, ROW, 1.05, 0.62, 0.6),
        (Shape::Standing([BJT, 0.62, ROW], 0.72, 1.25, 0.3), Look::Chip),
        // The socket of the lamp.
        (Shape::Standing([LAMP[0], 0., LAMP[2]], 0.75, 0.35, 9.), Look::Metal),
        (Shape::Standing([LAMP[0], 0.35, LAMP[2]], 0.42, 0.5, 9.), Look::Metal),
        // The town behind.
        (Shape::Standing([-5.4, 0., 6.4], 0.85, 2.3, 9.), Look::Can),
        (Shape::Standing([-3.3, 0., 8.2], 0.6, 1.5, 9.), Look::Can),
        (Shape::Standing([7.2, 0., 6.6], 0.8, 1.9, 9.), Look::Can),
        (Shape::Lying([-2.1, 0.3, 5.], 0.27, 0.75), Look::Resistor),
        (Shape::Lying([-0.6, 0.3, 6.6], 0.27, 0.75), Look::Resistor),
        (Shape::Lying([6.6, 0.3, 4.2], 0.27, 0.75), Look::Resistor),
        chip(-7.8, 9., 1.5, 0.5, 0.7),
        chip(5.2, 9.6, 1.6, 0.5, 0.9),
        chip(-1., 11.5, 2.4, 0.6, 1.),
        // Close to us, half out of the picture.
        (Shape::Standing([-4.5, 0., -0.8], 0.75, 1.1, 9.), Look::Can),
        (Shape::Block([3.9, 0., -1.5], [7., 0.75, -0.7]), Look::Chip),
        (Shape::Lying([-6.3, 0.45, 3.7], 0.42, 0.8), Look::Coil),
        (Shape::Lying([3.4, 0.45, 9.4], 0.42, 0.9), Look::Coil),
        (Shape::Block([-3.9, 0., 5.9], [-2.9, 0.4, 6.4]), Look::Metal),
    ];
    // A heatsink: fins side by side.
    for i in 0..7 {
        let x = 4.9 + i as f32 * 0.24;
        all.push((Shape::Block([x, 0., 5.2], [x + 0.1, 1.5, 6.]), Look::Metal));
    }
    for i in 0..LEDS {
        all.push((Shape::Standing([Art::led(i), 0., 4.5], 0.11, 0.34, 9.), Look::Led));
    }
    // Pins of the connector in front.
    for i in 0..5 {
        let x = 4.1 + i as f32 * 0.5;
        all.push((Shape::Block([x, 0.75, -1.2], [x + 0.12, 1.15, -1.05]), Look::Metal));
    }
    // Small parts, wherever there is room.
    for i in 0..90 {
        let (x, z) = (-9. + 18. * hash(i, 1), 3.5 + 8.5 * hash(i, 2));
        let (wide, deep) = if hash(i, 3) > 0.5 { (0.24, 0.11) } else { (0.11, 0.2) };
        let near = |x0: f32, x1: f32, z0: f32, z1: f32| x + 0.3 > x0 && x - 0.3 < x1 && z + 0.3 > z0 && z - 0.3 < z1;
        let trace = TRACE.windows(2).any(|p| near(p[0].0.min(p[1].0), p[0].0.max(p[1].0), p[0].1.min(p[1].1), p[0].1.max(p[1].1)));
        if !trace && !near(-7., -2.4, 3.3, 4.9) {
            all.push((Shape::Block([x - wide, 0., z - deep], [x + wide, 0.17, z + deep]), Look::Tiny));
        }
    }
    for i in 0..4 {
        let x = OPAMP - 0.78 + i as f32 * 0.52;
        all.push((Shape::Block([x - 0.08, 0., ROW - 0.72], [x + 0.08, 0.42, ROW - 0.6]), Look::Metal));
    }
    for i in -1..=1 {
        let x = BJT + i as f32 * 0.36;
        all.push((Shape::Block([x - 0.05, 0., ROW - 0.1], [x + 0.05, 0.64, ROW]), Look::Metal));
    }
    all
}

fn hash(a: i64, b: i64) -> f32 {
    let h = (a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B)) as u64;
    ((h ^ h >> 15).wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32 / (1u64 << 24) as f32
}

impl Art {
    /// Where a light of the meter is, across.
    fn led(i: i32) -> f32 {
        -5.2 + i as f32 * 0.31
    }

    pub fn new(width: i32, height: i32, _bar: i32, seed: u64) -> Self {
        let (cw, ch, cols, rows) = art::grid(width, height);
        let mut rng = Rng(seed | 1);
        let mut art = Self {
            cw,
            ch,
            cols,
            rows,
            cells: vec![0; cols * rows],
            grain: (0..cols * rows).map(|_| rng.next()).collect(),
            still: Vec::new(),
            leds: Vec::new(),
            clock: 0.,
            tick: -1,
            walker: cols as f32 * 0.1,
            stop: 0,
            wait: 9.,
            said: -9.,
            line: PARTS[0].lines[0],
            rng,
        };
        let things = things();
        art.still = (0..cols * rows).map(|i| art.look(i, &things)).collect();
        let first = things.iter().position(|t| t.1 == Look::Led).unwrap_or(0) as i32;
        art.leds = art.still.iter().map(|s| s.face / 3 - first).zip(&art.still)
            .map(|(k, s)| if s.face >= 0 && (0..LEDS).contains(&k) { k as i8 } else { -1 }).collect();
        // Lines around the parts, and along their edges.
        let still = art.still.clone();
        let far_side = |i: usize, j: Option<usize>| {
            let there = j.and_then(|j| still.get(j)).map_or(-1, |s| s.face);
            there < 0 || there / 3 != still[i].face / 3 && still[j.unwrap()].far > still[i].far
        };
        for (i, spot) in art.still.iter_mut().enumerate() {
            if spot.face < 0 || matches!(things[spot.face as usize / 3].1, Look::Metal | Look::Tiny | Look::Led) {
                continue;
            }
            let up = i.checked_sub(cols);
            let (left, right) = (far_side(i, i.checked_sub(1)), far_side(i, Some(i + 1)));
            let round = !matches!(things[spot.face as usize / 3].0, Shape::Block(..));
            let hero = matches!(spot.face / 3, 0..3);
            let more = if hero { 0.34 } else { 0.16 };
            if left || right {
                spot.char = if round && spot.face % 3 == 1 { if left { b'(' } else { b')' } } else { b'|' };
                spot.tone += more;
            } else if far_side(i, up) || far_side(i, Some(i + cols)) {
                spot.char = b'=';
                spot.tone += more;
            } else if up.is_some_and(|j| still[j].face != spot.face && still[j].face / 3 == spot.face / 3) {
                spot.char = b'-';
                spot.tone += more;
            }
        }
        art.jumpers();
        art
    }

    /// Moves everything on by `dt` seconds and fills `cells`.
    pub fn step(&mut self, dt: f32) {
        self.clock += f64::from(dt);
        self.walk(dt);
        let tick = (self.clock * TICKS) as i64;
        if tick == self.tick {
            return;
        }
        self.tick = tick;
        self.board();
        self.lamp();
        self.labels();
        self.graphs();
        self.clawd();
    }

    /// The angle something turning at `speed` has reached. Kept small, so it stays exact for weeks.
    fn phase(&self, speed: f64) -> f32 {
        (self.clock * speed % std::f64::consts::TAU) as f32
    }

    /// The direction we look in through a cell.
    fn ray(&self, i: usize) -> [f32; 3] {
        let h = (self.rows as i32 * self.ch) as f32;
        let x = (((i % self.cols) as f32 + 0.5) * self.cw as f32 - self.cols as f32 * self.cw as f32 / 2.) / h;
        let y = 0.5 - ((i / self.cols) as f32 + 0.5) / self.rows as f32;
        let (sin, cos) = PITCH.sin_cos();
        [x, y * cos - FOCUS * sin, y * sin + FOCUS * cos]
    }

    /// The cell where a point of the board is seen, and how big a length of 1 is there, in rows.
    fn seen(&self, p: [f32; 3]) -> (f32, f32, f32) {
        let (sin, cos) = PITCH.sin_cos();
        let (y, z) = (p[1] - EYE[1], p[2] - EYE[2]);
        let (up, deep) = (y * cos + z * sin, z * cos - y * sin);
        let size = FOCUS / deep * self.rows as f32;
        let wide = self.ch as f32 / self.cw as f32;
        (self.cols as f32 / 2. + (p[0] - EYE[0]) * size * wide, self.rows as f32 / 2. - up * size, size)
    }

    /// What is in a cell when nothing moves.
    fn look(&self, i: usize, things: &[(Shape, Look)]) -> Spot {
        let (d, grain) = (self.ray(i), self.grain[i]);
        let ground = if d[1] < 0. { -EYE[1] / d[1] } else { f32::MAX };
        let mut best: Option<(f32, [f32; 3], usize)> = None;
        for (k, (shape, _)) in things.iter().enumerate() {
            if let Some((t, n)) = shape.hit(d) && t < best.map_or(ground, |b| b.0) {
                best = Some((t, n, k));
            }
        }
        let far = best.map_or(ground, |b| b.0);
        let p = [EYE[0] + d[0] * far, EYE[1] + d[1] * far, EYE[2] + d[2] * far];
        let to = [LAMP[0] - p[0], LAMP[1] - p[1], LAMP[2] - p[2]];
        let away = (to[0] * to[0] + to[1] * to[1] + to[2] * to[2]).sqrt();
        let haze = ((p[2] - 3.) * 0.035).clamp(0., 0.4);
        let empty = Spot { far, char: b' ', ramp: BOARD, tone: 0., glow: 0., along: -1., line: -1., face: -1 };

        let Some((_, n, k)) = best else {
            if p[2] > 16. || ground == f32::MAX {
                return Spot { char: if grain > 0.985 { b'.' } else { b' ' }, ..empty };
            }
            let glow = 1.6 * (to[1] / away) / (1. + 0.12 * away * away);
            return self.copper(p, far, grain, Spot { glow, tone: 0.36 - haze, ..empty });
        };
        // Lit softly from the upper left, and by the lamp.
        let soft = (-0.42 * n[0] + 0.72 * n[1] - 0.5 * n[2]).max(0.);
        let lit = ((to[0] * n[0] + to[1] * n[1] + to[2] * n[2]) / away).max(0.) * 3. / (1. + 0.1 * away * away);
        let mut spot = Spot { ramp: GREY, tone: 0.1 + 0.62 * soft - haze, glow: lit, ..empty };
        spot.face = k as i32 * 3 + if n[1] > 0.7 { 1 } else if n[0].abs() > 0.99 { 2 } else { 0 };
        let shape = &things[k].0;
        match (things[k].1, shape) {
            (Look::Diode, Shape::Lying(c, _, half)) => {
                let u = (p[0] - c[0]) / half;
                spot.ramp = if (0.45..0.72).contains(&u) { GREY } else { GLASS };
                spot.tone = if (0.45..0.72).contains(&u) { 0.55 + 0.4 * soft } else { 0.08 + 0.72 * soft };
                if u.abs() > 0.9 {
                    spot.ramp = GREY;
                }
            }
            (Look::Resistor, Shape::Lying(c, _, half)) => {
                let u = (p[0] - c[0]) / half;
                spot.ramp = TAN;
                for (at, color) in [(-0.6, &[21u16]), (-0.25, &[22]), (0.1, &[23]), (0.6, &[8])] {
                    if (u - at).abs() < 0.11 {
                        spot.ramp = color;
                    }
                }
            }
            (Look::Can, Shape::Standing(c, r, ..)) => {
                // The pale stripe of a capacitor, and the cross on its top.
                let u = (p[0] - c[0]) / r;
                spot.ramp = if n[1] > 0.5 || (0.25..0.6).contains(&u) { GREY } else { TIN };
                if n[1] > 0.5 {
                    spot.tone += 0.12;
                    spot.char = if u.abs() < 0.12 || (p[2] - c[2]).abs() < 0.12 { b'+' } else { b'=' };
                } else if (0.25..0.6).contains(&u) {
                    spot.tone += 0.35;
                    spot.char = if (p[1] * 2.5).fract() < 0.4 { b'-' } else { b'#' };
                }
            }
            (Look::Metal, _) => spot.tone += 0.25,
            (Look::Coil, Shape::Lying(c, _, half)) => {
                spot.ramp = COPPER;
                let u = ((p[0] - c[0]) / half + 1.) * 6.;
                spot.char = if u.fract() < 0.5 { b'(' } else { b'%' };
                spot.tone += if u.fract() < 0.5 { 0.3 } else { 0.05 };
            }
            (Look::Tiny, Shape::Block(low, high)) => {
                // Two bright ends and a body between.
                let long = usize::from(high[0] - low[0] < high[2] - low[2]) * 2;
                let u = (p[long] - low[long]) / (high[long] - low[long]);
                let end = !(0.25..0.75).contains(&u);
                spot.ramp = if end { GREY } else { TAN };
                spot.char = if end { b'[' + (u > 0.5) as u8 * 2 } else { b'#' };
                spot.tone += if end { 0.3 } else { 0.1 };
            }
            (Look::Led, _) => spot.char = if n[1] > 0.5 { b'o' } else { b'#' },
            (Look::Chip, _) => spot.tone = spot.tone * 0.6 + if k < 3 { 0.08 } else { -0.04 },
            _ => {}
        }
        if spot.char == b' ' {
            let shade = spot.tone + 0.16 + (grain - 0.5) * 0.06;
            spot.char = SHADES[((shade * 10.) as usize).clamp(2, 9)];
        }
        spot
    }

    /// The board itself: copper, holes and the green between.
    fn copper(&self, p: [f32; 3], far: f32, grain: f32, spot: Spot) -> Spot {
        let (x, z) = (p[0], p[2]);
        // A line along z leans towards the point where all of them meet.
        let lean = match x / (z - EYE[2]) {
            k if k > 0.3 => b'\\',
            k if k < -0.3 => b'/',
            _ => b'|',
        };
        // The way to the lamp.
        let mut gone = 0.;
        for pair in TRACE.windows(2) {
            let ((ax, az), (bx, bz)) = (pair[0], pair[1]);
            let long = (bx - ax).hypot(bz - az);
            let t = (((x - ax) * (bx - ax) + (z - az) * (bz - az)) / (long * long)).clamp(0., 1.);
            if (x - ax - (bx - ax) * t).hypot(z - az - (bz - az) * t) < 0.13 {
                let char = if az == bz { b'=' } else if ax == bx { lean } else { b'\\' };
                return Spot { char, ramp: COPPER, tone: 0.5, along: gone + t * long, ..spot };
            }
            gone += long;
        }
        // The shadows under the parts keep them on the ground.
        let shadow = [(DIODE, 0.75), (OPAMP, 1.2), (BJT, 0.8)].iter().any(|&(at, w)| (x - at - 0.15).abs() < w && (z - ROW).abs() < 0.62);
        if shadow {
            return Spot { char: if grain > 0.8 { b'.' } else { b' ' }, tone: 0., glow: spot.glow * 0.3, ..spot };
        }
        if z > 3.3 || z < -0.4 || x.abs() > 6.4 {
            let (grid, thin) = (0.62, 0.007 * far);
            let (i, j) = ((x / grid).round(), (z / grid).round());
            let row = (z - j * grid).abs() < thin * 1.6 && hash((x / 1.9).floor() as i64, j as i64) > 0.62;
            let col = (x - i * grid).abs() < thin && hash(i as i64 + 900, (z / 1.9).floor() as i64) > 0.62;
            if row && col {
                return Spot { char: b'o', ramp: COPPER, tone: spot.tone + 0.2, ..spot };
            }
            if row || col {
                let line = if row { x + 20. + j.abs() * 37.7 } else { z + 20. + i.abs() * 53.3 };
                return Spot { char: if row { b'-' } else { lean }, ramp: COPPER, tone: spot.tone, line, ..spot };
            }
        }
        let char = if grain > 0.72 { b':' } else if grain > 0.2 { b'.' } else { b' ' };
        Spot { char, ..spot }
    }

    /// The signal `s` along the wire, at each point of the circuit.
    fn source(&self, s: f32) -> f32 {
        let turn = s / WAVE * TAU;
        let speed = std::f64::consts::TAU / f64::from(WAVE) * SPEED;
        let loud = 0.42 + 0.15 * (turn * 0.13 - self.phase(speed * 0.13)).sin();
        loud * (turn - self.phase(speed)).sin()
    }

    fn rectified(&self, s: f32) -> f32 {
        (self.source(s) - DROP).max(0.)
    }

    fn output(&self, s: f32) -> f32 {
        (self.rectified(s) * GAIN).min(RAIL)
    }

    /// The board in the light of now, with the waves standing on the wire.
    fn board(&mut self) {
        let end: f32 = TRACE.windows(2).map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1)).sum();
        let lamp = self.output(BJT + end) / RAIL;
        let level = self.output(OPAMP) / RAIL;
        let pulse = (self.clock * 1.3 % (5.3 * 4096.)) as f32;
        for i in 0..self.cells.len() {
            let spot = self.still[i];
            let mut tone = spot.tone + spot.glow * (0.1 + 0.6 * lamp);
            let mut ramp = spot.ramp;
            let mut char = spot.char;
            if spot.along >= 0. {
                // The current on its way.
                let flow = self.output(BJT + spot.along) / RAIL;
                if flow > 0.1 {
                    (ramp, tone) = (GLASS, 0.25 + 0.75 * flow);
                    char = if flow > 0.6 { b'#' } else { char };
                }
            }
            if spot.line >= 0. {
                // Something is always being said on the other lines.
                let at = (spot.line - pulse) / 5.3;
                if at.rem_euclid(1.) < 0.05 && hash(at.floor() as i64, 31) > 0.45 {
                    (ramp, tone, char) = (GLASS, 0.7, b'*');
                }
            }
            let k = self.leds[i];
            if k >= 0 {
                    let on = level * LEDS as f32 > f32::from(k) + 0.3;
                    let color = match k {
                        k if k > 7 => if on { 22 } else { 9 },
                        k if k > 5 => if on { 23 } else { 5 },
                        _ => if on { 25 } else { 24 },
                    };
                    self.cells[i] = cell(if on { b'@' } else { char }, color);
                    continue;
            }
            self.cells[i] = cell(char, ramp[((tone * ramp.len() as f32).max(0.) as usize).min(ramp.len() - 1)]);

            // The wire and the wave on it, if nothing is in front, and both again in the varnish.
            let d = self.ray(i);
            let t = (ROW - EYE[2]) / d[2];
            let (x, y) = (EYE[0] + d[0] * t, EYE[1] + d[1] * t);
            let mirror = y < 0.;
            if !mirror && t > spot.far || y.abs() > 2.2 {
                continue;
            }
            let y = y.abs() - WIRE;
            let wave = |x: f32| match x {
                x if x < DIODE - 0.62 => Some(self.source(x)),
                x if x > DIODE + 0.62 && x < OPAMP - 1.05 => Some(self.rectified(x)),
                x if x > OPAMP + 1.05 && x < BJT - 0.62 => Some(self.output(x)),
                _ => None,
            };
            let Some(v) = wave(x) else {
                continue;
            };
            let slope = (wave(x + 0.03).unwrap_or(v) - v) / 0.03;
            let off = (y - v).abs() / (1. + slope * slope).sqrt();
            let (low, strong) = (v < -0.02, x > OPAMP);
            let drawn = if off < 0.055 {
                Some((if slope > 1. { b'/' } else if slope < -1. { b'\\' } else { b'=' }, if low { SEA + 1 } else if strong { CREAM } else { BLUSH }))
            } else if y.abs() < 0.045 {
                Some((b'-', COPPER[2]))
            } else if (y > 0.) == (v > 0.) && y.abs() < v.abs() {
                Some((if strong { b'|' } else { b':' }, if low { SEA } else { DARK_CLAY }))
            } else {
                None
            };
            if let Some((char, color)) = drawn {
                self.cells[i] = if !mirror {
                    cell(char, color)
                } else if (i / self.cols + self.tick as usize / 5).is_multiple_of(2) && self.grain[i] > 0.25 {
                    // Broken up by the varnish.
                    cell(if char == b'-' { b'.' } else { b'-' }, if low { SEA } else if off < 0.055 { DARK_CLAY } else { 9 })
                } else {
                    continue;
                };
            }
        }
    }

    /// The spark, as bright as the wave that has arrived.
    fn lamp(&mut self) {
        let end: f32 = TRACE.windows(2).map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1)).sum();
        let power = self.output(BJT + end) / RAIL;
        let (cx, cy, size) = self.seen(LAMP);
        let radius = size * LAMP_SIZE;
        let wide = self.ch as f32 / self.cw as f32;
        let (spin, wave) = (self.phase(0.05), self.phase(1.6));
        let reach = radius * 2.;
        for row in (cy - reach) as i32..=(cy + radius * 1.05) as i32 {
            for col in (cx - reach * wide) as i32..=(cx + reach * wide) as i32 {
                if row < 0 || col < 0 || col >= self.cols as i32 || row >= self.rows as i32 {
                    continue;
                }
                let (x, y) = ((col as f32 + 0.5 - cx) / radius / wide, (row as f32 + 0.5 - cy) / radius);
                let (gap, r) = (spark(x, y, spin, 0.92 + 0.1 * power).0, x.hypot(y));
                let i = row as usize * self.cols + col as usize;
                if gap < 0. {
                    let hot = 0.25 + 1.05 * power - 0.45 * r + 0.08 * (r * 7. - wave).sin();
                    let color = match hot {
                        h if h > 0.85 => CREAM,
                        h if h > 0.6 => BLUSH,
                        h if h > 0.15 => CLAY,
                        _ => DARK_CLAY,
                    };
                    self.cells[i] = cell(BODY[((hot * 5.).clamp(0., 5.)) as usize], color);
                } else if gap < 0.08 {
                    self.cells[i] = cell(b' ', 0);
                } else {
                    // Its light in the air.
                    let light = power * (1.25 - 0.62 * r) + (self.grain[i] - 0.5) * 0.5;
                    if light > 0.35 && self.cells[i] & 127 == 32 {
                        self.cells[i] = cell(if light > 0.7 { b':' } else { b'.' }, if light > 0.8 { DARK_CLAY } else { 9 });
                    }
                }
            }
        }
    }

    /// The symbols and names printed on the board, brighter when the part has work to do.
    fn labels(&mut self) {
        let row = (self.rows as f32 * 0.69) as i32;
        for (k, part) in PARTS.iter().enumerate() {
            let x = self.seen([part.at, 0., 0.9]).0 as i32;
            let busy = [self.rectified(part.at) > 0., self.output(part.at) > 0.4, self.output(part.at) > 0.4][k];
            let color = if busy { CREAM } else { SILK };
            for (y, line) in (row..).zip(part.symbol) {
                for (dx, c) in (0..).zip(line.bytes()) {
                    if c != b' ' {
                        put(&mut self.cells, self.cols, &[c], x - part.symbol[0].len() as i32 / 2 + dx, y, color);
                    }
                }
            }
            self.put(part.name, x - part.name.len() as i32 / 2, row + 6, SILK);
            let rule = ["Vout = Vin - 0.7", "Vout = 3.2 x Vin", "Ic = B x Ib"][k];
            self.put(rule, x - rule.len() as i32 / 2, row + 7, DARK_CLAY);
        }
        // What is printed on the parts.
        let (x, y, _) = self.seen([OPAMP, 0.5, ROW - 0.6]);
        self.put("LM358", x as i32 - 2, y as i32, SILK + 1);
        let (x, y, _) = self.seen([BJT, 1.3, ROW - 0.3]);
        self.put("2N", x as i32 - 1, y as i32, SILK + 1);
        self.put("3904", x as i32 - 2, y as i32 + 1, SILK + 1);
    }

    /// Wires that arch over the board, drawn into the still picture.
    fn jumpers(&mut self) {
        for (k, &((ax, az), (bx, bz), high, color)) in JUMPERS.iter().enumerate() {
            let point = |t: f32| [ax + (bx - ax) * t, high * (1. - (2. * t - 1.).powi(4)).max(0.), az + (bz - az) * t];
            let ramp: &'static [u16] = match color {
                22 => &[9, 22, 22],
                23 => &[6, 21, 23],
                24 => &[24, 24, 25],
                _ => &[19, 19, 20],
            };
            let steps = 900;
            let mut before = self.seen(point(0.));
            for i in 1..=steps {
                let p = point(i as f32 / steps as f32);
                let now = self.seen(p);
                let (dx, dy) = ((now.0 - before.0) * 0.5, now.1 - before.1);
                before = now;
                let far = self.rows as f32 / now.2;
                // Two cells thick when it's near.
                for up in 0..if now.2 * 0.13 > 1.1 { 2 } else { 1 } {
                    let (col, row) = (now.0 as i32, now.1 as i32 - up);
                    if col < 0 || row < 0 || col >= self.cols as i32 || row >= self.rows as i32 {
                        continue;
                    }
                    let spot = &mut self.still[row as usize * self.cols + col as usize];
                    if far > spot.far {
                        continue;
                    }
                    let char = if dy.abs() < dx.abs() * 0.5 { b'=' } else if dx.abs() < dy.abs() * 0.3 { b'|' } else if dx * dy > 0. { b'\\' } else { b'/' };
                    let tone = 0.3 + 0.5 * p[1] / high - 0.03 * far;
                    *spot = Spot { far, char, ramp, tone, glow: 0.4, along: -1., line: -1., face: -2 - k as i32 };
                }
                // Its foot is soldered in.
                if i == 1 || i == steps {
                    let (col, row) = (now.0 as i32, now.1 as i32);
                    if (1..self.cols as i32 - 1).contains(&col) && (0..self.rows as i32).contains(&row) {
                        let spot = &mut self.still[row as usize * self.cols + col as usize];
                        *spot = Spot { char: b'@', ramp: GREY, tone: 0.8, line: -1., ..*spot };
                    }
                }
            }
        }
    }

    /// What each part does, as the graph from its datasheet, with the point where it is now.
    fn graphs(&mut self) {
        let size = (self.rows as f32 / 68.).min(self.cols as f32 / 240.);
        let (wide, high) = ((33. * size) as i32, (13. * size) as i32);
        if wide < 16 || high < 7 {
            return;
        }
        let (source, half) = (self.source(DIODE), self.rectified(OPAMP));
        let (out, base) = (self.output(OPAMP), self.output(BJT) / RAIL);
        let volts = |v: f32| format!("{:+.1} V", v * VOLTS);
        // Each graph: its left side, its name, what it reads, its curves and its point, from 0 to 1.
        type Curve = (fn(f32, f32) -> f32, f32, u16);
        let diode: fn(f32, f32) -> f32 = |x, _| ((x * 1.2 - 0.6 - DROP) * 14.).exp().min(9.) * 0.11 + 0.12;
        let gain: fn(f32, f32) -> f32 = |x, _| (x * 0.55 * GAIN).min(RAIL) / RAIL * 0.86;
        let collector: fn(f32, f32) -> f32 = |x, ib| ib * (1. - (-x * 16.).exp()) * (1. + 0.08 * x);
        let load: fn(f32, f32) -> f32 = |x, _| 0.9 - x;
        // Forward, a diode keeps its 0.7 volts and the current grows; backward it's the other way round.
        let flow = 0.12 + 0.85 * (self.rectified(DIODE) / 0.47).min(1.);
        let at = if source > DROP { (((flow - 0.12) / 0.11).max(0.02).ln() / 14. + 0.6 + DROP) / 1.2 } else { (source + 0.6) / 1.2 };
        let ic = 0.86 * base;
        let steps: Vec<Curve> = (1..=4).map(|i| {
            let ib = i as f32 * 0.215;
            (collector, ib, if (ib - ic).abs() < 0.11 { CLAY } else { 9 })
        }).chain([(load, 0., SILK - 1)]).collect();
        let panels: [(f32, &str, String, Vec<Curve>, (f32, f32)); 3] = [
            (0.16, "I / V", format!("in {}", volts(source)), vec![(diode, 0., CLAY)], (at, if source > DROP { flow } else { diode(at, 0.) })),
            (0.36, "Vout / Vin", format!("out {}", volts(out)), vec![(gain, 0., CLAY)], (half / 0.55, gain(half / 0.55, 0.))),
            (0.79, "Ic / Vce", format!("Ic {:.0} mA", base * 20.), steps, ((0.9 - ic).max(0.04), ic)),
        ];
        for (k, (left, name, reads, curves, point)) in panels.into_iter().enumerate() {
            let (x, y) = ((self.cols as f32 * left) as i32, (self.rows as f32 * [0.04, 0.03, 0.04][k]) as i32);
            // Dots down to the part it belongs to.
            let (px, py, _) = self.seen([PARTS[k].at, [1., 0.9, 2.][k], ROW]);
            let (sx, sy) = ((x + wide / 2) as f32, (y + high + 1) as f32);
            for i in 0..14 {
                let t = (i as f32 + (self.tick % 8) as f32 / 8.) / 14.;
                self.put(".", (sx + (px - sx) * t) as i32, (sy + (py - sy) * t) as i32, DARK_CLAY);
            }
            for row in 0..=high {
                for col in 0..=wide {
                    let edge = (row == 0 || row == high, col == 0 || col == wide);
                    let (char, color) = match edge {
                        (true, true) => (b'+', SILK),
                        (true, _) => (b'-', SILK - 1),
                        (_, true) => (b'|', SILK - 1),
                        _ if row % 3 == 0 && col % 6 == 0 => (b'.', SILK - 1),
                        _ => (b' ', 0),
                    };
                    put(&mut self.cells, self.cols, &[char], x + col, y + row, color);
                }
            }
            let (w, h) = ((wide - 3) as f32, (high - 3) as f32);
            let spot = |u: f32, v: f32| (x + 2 + (u * w) as i32, y + high - 1 - (v * h).round() as i32);
            for (f, a, color) in curves {
                let mut last = f(0., a);
                for col in 0..=w as i32 {
                    let u = col as f32 / w;
                    let v = f(u, a);
                    if (0. ..=1.05).contains(&v) {
                        let (cx, cy) = spot(u, v);
                        let slope = (v - last) * h;
                        let char = if slope > 1.6 { "|" } else if slope > 0.35 { "/" } else if slope < -0.25 { "\\" } else { "-" };
                        self.put(char, cx, cy, color);
                        // No holes where it's steep.
                        for r in cy + 1..spot(u, last.max(0.)).1 {
                            self.put("|", cx, r, color);
                        }
                    }
                    last = v;
                }
            }
            let (cx, cy) = spot(point.0.clamp(0., 1.), point.1.clamp(0., 1.));
            for row in cy + 1..y + high {
                self.put(":", cx, row, DARK_CLAY);
            }
            self.put("(@)", cx - 1, cy, CREAM);
            self.put(&format!(" {name} "), x + 2, y, CREAM);
            self.put(&format!(" {reads} "), x + wide - reads.len() as i32 - 3, y + high, BLUSH);
        }
    }

    fn put(&mut self, text: &str, x: i32, y: i32, color: u16) {
        put(&mut self.cells, self.cols, text.as_bytes(), x, y, color);
    }

    /// Clawd's round: a stop at every part, and something to say about it.
    fn walk(&mut self, dt: f32) {
        self.said += dt;
        let goal = self.seen([PARTS[self.stop].at, 0., 0.9]).0 - 9.;
        let left = goal - self.walker;
        if left.abs() > 0.3 {
            self.walker += left.clamp(-dt * 7., dt * 7.);
            if (goal - self.walker).abs() <= 0.3 {
                self.wait = 14. + 14. * self.rng.next();
                self.line = self.rng.pick(&PARTS[self.stop].lines);
                self.said = -1.;
            }
            return;
        }
        self.wait -= dt;
        if self.wait < 0. {
            self.stop = (self.stop + 1) % 3; // the way the signal goes
            self.wait = 9.;
        }
    }

    fn clawd(&mut self) {
        let (x, y) = (self.walker.round() as i32, (self.rows as f32 * 0.87) as i32);
        let goal = self.seen([PARTS[self.stop].at, 0., 0.9]).0 - 9.;
        let step = ((goal - self.walker).abs() > 0.3).then_some((self.tick / 2) as usize);
        clawd(&mut self.cells, self.cols, x, y, step, self.clock % 5.3 < 0.17, (CLAY, CREAM));
        if (0. ..7.).contains(&self.said) {
            let typed = ((self.said * 18.) as usize).min(self.line.len());
            let line = format!(" {} ", &self.line[..typed]);
            self.put(&line, x + 19, y + 1, CREAM);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_circuit_stays_in_range() {
        for (w, h) in [(1920, 1080), (1366, 768), (100, 100), (3840, 2160)] {
            let mut art = Art::new(w, h, 48, 42);
            let (mut stops, mut clipped) = ([false; 3], false);
            for i in 0..if w == 1366 { 10_000 } else { 1_500 } {
                art.step(0.2);
                stops[art.stop] = true;
                // What the parts promise.
                assert!(art.rectified(1.) >= 0. && art.output(1.) <= RAIL);
                clipped |= art.output(1.) == RAIL;
                assert!(art.cells.iter().all(|&c| (32..127).contains(&(c & 127)) && usize::from(c >> 7) < COLORS.len()), "{i}");
            }
            assert!(clipped && stops == [true; 3], "{w}: {clipped} {stops:?}");
        }
    }
}
