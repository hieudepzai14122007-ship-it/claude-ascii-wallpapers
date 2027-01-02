//! Clawd and the Whale: at the bottom of the sea, Clawd sits in a small submarine with the Claude spark
//! for a lamp. A blue whale, after DeepSeek's, comes out of the dark, thinks aloud for a while, says one
//! short thing, and swims on, past us and round again. x is to the right, y up and z ahead of us.

use std::f32::consts::{PI, TAU};

use crate::art::{self, BODY, CLAWD, LEGS, Rng, cell, put, spark};

/// 0xRRGGBB: night, the whale in seven, the sea floor in four, lit floor and hull in four, then light.
pub const COLORS: [u32; 20] = [
    0x0b0c0f, 0x12172a, 0x1a2450, 0x263a86, 0x3a55c8, 0x5d7bff, 0x9db0ff, 0xe3e9ff, 0x15181c, 0x1e2328, 0x2b3137,
    0x3b4044, 0x3a2c25, 0x5f4434, 0x8f6448, 0xbd8a63, 0xd97757, 0xf0b27a, 0xfff1dd, 0x4a3a31,
];
type V = [f32; 3];
const BLUE: u16 = 1;
const PALE: u16 = 7;
const FLOOR: u16 = 8;
const WARM: u16 = 12;
const CLAY: u16 = 16;
const PEACH: u16 = 17;
const CREAM: u16 = 18;
const HAZE: u16 = 19;

/// The height at which we look straight ahead, from 0 to 1, and how large things are at a distance of 1.
const LEVEL: f32 = 0.40;
const ZOOM: f32 = 1.5;
const TICKS: f64 = 8.;
/// The submarine, its lamp, and the sea floor below us.
const SUB: V = [-3.5, -0.55, 11.];
const LAMP: V = [-1.55, -0.6, 11.];
const DEEP: f32 = -2.5;
/// The whale: seconds for a round, its length, and how thick it is.
const ROUND: f64 = 170.;
const LONG: f32 = 5.6;
const THICK: f32 = 0.84;

/// What the whale thinks, what it says, and what Clawd answers.
const TALKS: [([&str; 3], &str, &str); 12] = [
    (["hm. a light.", "wait. lights don't have legs.", "let me reconsider."], "Hello, small crab.", "Not a crab. But hello."),
    (["it asked for depth.", "I have depth. 4,000 m of it.", "no. the other kind."], "Both, then.", "Show-off."),
    (["is it lost?", "wait. am I lost?", "let me check again."], "We're both here. So, no.", "Good answer. Took a while."),
    (["1 + 1", "wait.", "no, that was right."], "2.", "I'd have asked what you meant."),
    (["it waves at me.", "I have no hands.", "alternatively: a fin."], "*waves a fin*", "*waves a leg*"),
    (["how long should I think?", "longer.", "that was the floor."], "Long enough.", "Mind the sand."),
    (["it's very orange down here.", "cute.", "don't say that out loud."], "Nice lamp.", "I can see you thinking, you know."),
    (["r's in strawberry.", "s-t-r-a-w-b-e-r-r-y", "wait. count again."], "3.", "We don't talk about that one."),
    (["a submarine.", "so small. so sure of itself.", "should I move?"], "After you.", "No, no. After you."),
    (["what does it eat?", "questions, probably.", "I have some left."], "Are you hungry?", "Always. What's up?"),
    (["I've seen this rock before.", "therefore: a circle.", "I swim in circles."], "I meant to do that.", "Of course you did."),
    (["say something wise.", "no, something short.", "hm."], "The sea is wet.", "I'll quote you on that."),
];
/// When each of those comes, in seconds, and when it's over.
const TIMES: [f32; 7] = [0., 4., 8., 12.5, 18., 27., 30.];

const HULL: [&str; 11] = [
    "              ||              ", "        .-==========-.        ", "     .-'              '-.     ", "   .'                    '.   ",
    "  /                        \\  ", " |                          | ", " |                          |=", "  \\                        /  ",
    "   \\######################/   ", "    '####################'    ", "      \\__/          \\__/      ",
];

pub struct Art {
    pub cw: i32,
    pub ch: i32,
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<u16>,
    /// How far away what a cell shows is.
    far: Vec<f32>,
    /// The sea floor, which stays as it is.
    still: Vec<(u16, f32)>,
    snow: Vec<V>,
    bubbles: Vec<V>,
    talk: usize,
    /// Seconds since the whale began to think.
    said: f32,
    clock: f64,
    tick: i64,
    rng: Rng,
}

fn add(a: V, b: V, k: f32) -> V {
    std::array::from_fn(|i| a[i] + b[i] * k)
}

fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn unit(a: V) -> V {
    let long = dot(a, a).sqrt().max(1e-6);
    a.map(|c| c / long)
}

fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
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

/// How high the sea floor is: dunes, and ripples on them.
fn ground(x: f32, z: f32) -> f32 {
    let stones = [(-5.6f32, 9.6f32, 0.75f32), (1.6, 10.2, 0.6), (2.3, 9.5, 0.4), (5.2, 12.5, 1.1), (-0.9, 13.5, 0.7), (-3.2, 7.6, 0.35)];
    let stone = stones.iter().map(|&(a, b, r)| (r * r - (x - a).powi(2) - (z - b).powi(2)).max(0.).sqrt() * 1.1).fold(0., f32::max);
    stone + DEEP + 1.3 * (noise(x * 0.3 + 4., z * 0.3) - 0.45) + 0.05 * (z * 5. + 3. * noise(x * 0.6, z * 0.6)).sin()
}

/// Where the whale is at an angle of its round.
fn way(a: f32) -> V {
    [1.2 + 8.6 * a.cos(), 0.45 + 0.45 * (2. * a + 1.).sin(), 11. + 4.3 * a.sin()]
}

/// How thick the whale is, from its nose (0) to its tail (1).
fn girth(u: f32) -> f32 {
    THICK * if u < 0.3 { (1. - ((0.3 - u) / 0.3).powf(2.4)).max(0.).sqrt() } else { (1. - ((u - 0.3) / 0.7).powf(1.5) * 0.93).max(0.07) }
}

impl Art {
    pub fn new(width: i32, height: i32, _bar: i32, seed: u64) -> Self {
        let (cw, ch, cols, rows) = art::grid(width, height);
        let mut rng = Rng(seed | 1);
        let mut art = Self {
            cw,
            ch,
            cols,
            rows,
            cells: vec![0; cols * rows],
            far: vec![0.; cols * rows],
            still: vec![(cell(b' ', 0), 99.); cols * rows],
            snow: (0..150).map(|_| [20. * rng.next() - 10., 8. * rng.next() - 3.5, 4. + 14. * rng.next()]).collect(),
            bubbles: (0..5).map(|i| [0., i as f32 * 0.9, 0.]).collect(),
            talk: (rng.next() * TALKS.len() as f32) as usize,
            said: 99.,
            clock: ROUND * (0.02 + 0.1 * f64::from(rng.next())),
            tick: -1,
            rng,
        };
        for row in 0..rows {
            for col in 0..cols {
                art.still[row * cols + col] = art.floor(col as i32, row as i32);
            }
        }
        art
    }

    /// Moves everything on by `dt` seconds and fills `cells`.
    pub fn step(&mut self, dt: f32) {
        self.clock += f64::from(dt);
        self.drift(dt);
        let tick = (self.clock * TICKS) as i64;
        if tick == self.tick {
            return;
        }
        self.tick = tick;
        for (i, &(c, far)) in self.still.iter().enumerate() {
            self.cells[i] = c;
            self.far[i] = far;
        }
        self.shafts();
        self.flakes();
        self.whale();
        self.submarine();
        self.kelp();
        self.speech();
    }

    /// The angle something turning at `speed` has reached. Kept small, so it stays exact for weeks.
    fn phase(&self, speed: f64) -> f32 {
        (self.clock * speed % std::f64::consts::TAU) as f32
    }

    fn high(&self) -> f32 {
        (self.rows as i32 * self.ch) as f32
    }

    /// The cell where a point is seen.
    fn seen(&self, p: V) -> (i32, i32) {
        let col = self.cols as f32 * 0.5 + p[0] / p[2] * ZOOM * self.high() / self.cw as f32;
        (col.floor() as i32, ((LEVEL - p[1] / p[2] * ZOOM) * self.rows as f32).floor() as i32)
    }

    /// Draws one character at a distance, behind what is nearer.
    fn dot(&mut self, char: u8, (x, y): (i32, i32), far: f32, color: u16) {
        if x >= 0 && y >= 0 && x < self.cols as i32 && y < self.rows as i32 {
            let i = y as usize * self.cols + x as usize;
            if self.far[i] > far {
                self.far[i] = far;
                self.cells[i] = cell(char, color);
            }
        }
    }

    /// What the lamp does to a surface: brighter when it faces it.
    fn lit(p: V, normal: V) -> f32 {
        let to = add(LAMP, p, -1.);
        dot(unit(to), normal).max(0.) * 2.6 / (1. + 0.55 * dot(to, to))
    }

    fn floor(&self, col: i32, row: i32) -> (u16, f32) {
        let x = (col as f32 + 0.5 - self.cols as f32 * 0.5) * self.cw as f32 / self.high() / ZOOM;
        let y = (LEVEL - (row as f32 + 0.5) / self.rows as f32) / ZOOM;
        let mut z = 3.;
        while z < 26. && y * z > ground(x * z, z) {
            z *= 1.003;
        }
        if z >= 26. || y > 0. {
            return (cell(b' ', 0), 99.);
        }
        let (px, e) = (x * z, 0.06);
        let p = [px, ground(px, z), z];
        let normal = unit([ground(px - e, z) - ground(px + e, z), 2. * e, ground(px, z - e) - ground(px, z + e)]);
        let grain = hash(i64::from(col), i64::from(row)) - 0.5;
        let warm = Self::lit(p, normal) + grain * 0.1;
        let shown = if warm > 0.16 {
            let tone = ((warm - 0.1) * 5.5).clamp(0., 3.) as usize;
            cell(b".:+*"[tone], WARM + tone as u16)
        } else {
            let light = (0.75 * normal[1] - 0.5 * normal[2] - 0.35 + grain * 0.35) * (1.25 - z / 24.);
            let tone = (light * 5.).clamp(-1., 3.) as i32;
            if tone < 0 { cell(b' ', 0) } else { cell(b".,:-"[tone as usize], FLOOR + tone as u16) }
        };
        (shown, z)
    }

    /// A little daylight that gets down here.
    fn shafts(&mut self) {
        let sway = self.phase(0.07).sin() * 3.;
        for row in 0..(self.rows as f32 * 0.4) as i32 {
            let deep = row as f32 / self.rows as f32 / 0.4;
            for (k, wide) in [(0.34, 9.), (0.52, 15.), (0.71, 8.)] {
                let mid = self.cols as f32 * k + row as f32 * 0.9 + sway * (1. + k);
                for dx in -(wide as i32)..=wide as i32 {
                    let x = mid as i32 + dx;
                    if hash(i64::from(x), i64::from(row)) > 0.45 + 0.55 * deep + 0.3 * (dx as f32 / wide).abs() {
                        self.dot(b'.', (x, row), 30., if deep < 0.3 { FLOOR + 2 } else { FLOOR + 1 });
                    }
                }
            }
        }
    }

    /// What floats in the water, and the bubbles of the submarine.
    fn drift(&mut self, dt: f32) {
        for p in &mut self.snow {
            p[1] -= 0.07 * dt;
            p[0] += 0.05 * dt;
            if p[1] < DEEP || p[0] > 10. {
                *p = [20. * self.rng.next() - 10., 4.5, 4. + 14. * self.rng.next()];
            }
        }
        for p in &mut self.bubbles {
            p[1] += 0.55 * dt;
            if p[1] > 4.5 {
                *p = [0.25 * self.rng.next(), 0., 7. * self.rng.next()];
            }
        }
        self.said += dt;
        // It starts to think when it comes back out of the dark, behind the submarine.
        let angle = self.phase(std::f64::consts::TAU / ROUND);
        if self.said > 90. && (0.75..1.2).contains(&angle) {
            self.said = 0.;
            self.talk = (self.talk + 1 + (self.rng.next() * (TALKS.len() - 1) as f32) as usize) % TALKS.len();
        }
    }

    fn flakes(&mut self) {
        for i in 0..self.snow.len() {
            let p = self.snow[i];
            let near = add(LAMP, p, -1.);
            let light = 1. / (1. + dot(near, near));
            let (char, color) = if light > 0.3 { (b'*', PEACH) } else if light > 0.12 { (b'.', WARM + 3) } else { (b'.', FLOOR + if p[2] < 9. { 3 } else { 2 }) };
            self.dot(char, self.seen(p), p[2], color);
        }
        for i in 0..self.bubbles.len() {
            let [x, y, wave] = self.bubbles[i];
            let p = [SUB[0] - 0.9 + x + 0.1 * (y * 4. + wave).sin(), SUB[1] + 0.3 + y, SUB[2] + 0.1];
            self.dot(if y > 2. { b'O' } else if y > 0.8 { b'o' } else { b'.' }, self.seen(p), p[2], FLOOR + 3);
        }
    }

    /// The whale, from points on its skin; what is nearer covers what is further away.
    fn whale(&mut self) {
        let head = self.phase(std::f64::consts::TAU / ROUND);
        let beat = self.phase(0.9);
        // While it thinks, light runs over its back.
        let thinking = self.said < TIMES[3];
        let wave = self.phase(1.1) / TAU;
        let steps = (LONG * ZOOM * self.high() / self.cw as f32 / (way(head)[2] - 1.).max(4.) * 1.5) as i32;
        let (mut angle, mut before) = (head, way(head));
        let spine = |u: f32, p: V| [p[0], p[1] + 0.34 * u * u * (beat - u * 3.2).sin(), p[2]];
        for i in 0..=steps {
            let u = i as f32 / steps as f32;
            let base = way(angle);
            let e = 0.01;
            let along = add(way(angle + e), base, -1.);
            let speed = dot(along, along).sqrt() / e;
            angle -= LONG / steps as f32 / speed;
            let p = spine(u, base);
            let ahead = if i == 0 { unit(along) } else { unit(add(before, p, -1.)) };
            before = p;
            let side = unit(cross([0., 1., 0.], ahead));
            let up = cross(ahead, side);
            let r = girth(u);
            let around = ((TAU * r * ZOOM * self.high() / self.cw as f32 / p[2].max(4.) * 1.4) as i32).max(8);
            let slope = (girth((u + 0.01).min(1.)) - girth((u - 0.01).max(0.))) / (0.02 * LONG);
            for k in 0..around {
                let t = k as f32 / around as f32 * TAU;
                let (s, c) = t.sin_cos();
                // c = 1 is its back, and s is its left and right.
                let out = add(add([0.; 3], side, s), up, c);
                let normal = unit(add(out, ahead, slope));
                let at = add(p, out, r);
                if dot(normal, at) > 0. {
                    continue;
                }
                self.skin(u, t, at, normal, thinking, wave);
            }
            self.fins(u, p, side, up, ahead, beat);
        }
    }

    /// One point of the whale's skin.
    fn skin(&mut self, u: f32, t: f32, at: V, normal: V, thinking: bool, wave: f32) {
        let (s, c) = t.sin_cos();
        let fog = (1.35 - at[2] / 19.).clamp(0.12, 1.);
        // Daylight from above, the lamp, and a little of its own.
        let warm = Self::lit(at, normal) * 2.;
        // Daylight ripples over its back.
        let shift = self.phase(0.11) * 4.;
        let ripple = 0.5 * (noise(at[0] * 1.7 + shift, at[2] * 1.7 + at[1]) - 0.5) * normal[1].max(0.);
        let light = (0.2 + 0.72 * normal[1].max(0.).powf(0.8) + 0.16 * normal[1].min(0.) - 0.2 * normal[2] + ripple) * fog + warm;
        let jaw = -0.28 - 0.5 * (u - 0.1).max(0.);
        let white = c < jaw - 0.12 * (u * 9.).sin().abs() && u < 0.72;
        let place = self.seen(at);
        // The eye, and the long line of the mouth.
        let pupil = (u - 0.231).abs() < 0.007 && (c + 0.1).abs() < 0.045 && at[2] < 9.;
        if pupil && s.abs() > 0.5 {
            self.dot(b' ', place, at[2] - 0.25, 0);
            return;
        }
        if (u - 0.235).abs() < 0.016 && (c + 0.1).abs() < 0.09 && s.abs() > 0.5 {
            let shut = self.clock % 7. < 0.3;
            self.dot(if shut { b'-' } else { b'@' }, place, at[2] - 0.15, if shut { BLUE } else { PALE });
            return;
        }
        if (u - 0.235).abs() < 0.024 && (c + 0.1).abs() < 0.14 && s.abs() > 0.5 {
            self.dot(b' ', place, at[2] - 0.05, 0);
            return;
        }
        if u < 0.25 && (c - jaw).abs() < 0.05 {
            self.dot(b'-', place, at[2] - 0.05, BLUE);
            return;
        }
        if white {
            let groove = (t * 11.).fract() < 0.35 && u < 0.55;
            let tone = ((light * 1.35 + 0.16 * fog) * 7. - if groove { 2. } else { 0. }).clamp(0., 6.) as u16;
            self.dot(if groove { b'-' } else { b'=' }, place, at[2], BLUE + tone);
            return;
        }
        let (a, b) = (u * 44., t / TAU * 24.);
        let size = 0.2 + 0.012 * at[2];
        let middle = (a.fract() - 0.5).abs() < size && (b.fract() - 0.5).abs() < size;
        if middle && hash(a as i64, b as i64) > 0.84 && c > -0.1 && u > 0.05 {
            let lag = (u - wave).rem_euclid(1.);
            let on = thinking && lag < 0.22;
            self.dot(if on { b'*' } else { b'o' }, place, at[2] - 0.03, if on { PALE } else { BLUE + 4 });
            return;
        }
        let tone = (light * 6.4).clamp(0., 5.) as u16;
        self.dot(BODY[tone as usize], place, at[2], BLUE + tone);
    }

    /// Its fins, its tail and the small one on its back: flat, and bent by the water.
    fn fins(&mut self, u: f32, p: V, side: V, up: V, ahead: V, beat: f32) {
        let fog = (1.3 - p[2] / 17.).clamp(0.12, 1.);
        let fine = 0.7 * self.cw as f32 * p[2].max(4.) / ZOOM / self.high();
        let mut flat = |from: V, to: V, long: f32, lean: f32| {
            let mut d = 0.;
            while d < long {
                let at = add(add(from, to, d), ahead, -lean * d);
                let tone = ((0.35 + 0.3 * to[1].abs() - 0.15 * d / long) * fog * 6.4 + Self::lit(at, [0., 1., 0.]) * 2.).clamp(0., 5.) as u16;
                self.dot(BODY[tone as usize], self.seen(at), at[2], BLUE + tone);
                d += fine;
            }
        };
        if (0.33..0.43).contains(&u) {
            let k = (u - 0.33) / 0.1;
            let down = -0.55 + 0.2 * (beat * 0.5).sin();
            for left in [-1., 1.] {
                let to = unit(add(add([0.; 3], side, left), up, down));
                flat(add(add(p, side, left * girth(u) * 0.75), up, -0.5 * girth(u)), to, 1.5 * (1. - 0.55 * (2. * k - 0.7).powi(2)).max(0.), 0.8);
            }
        }
        if u > 0.93 {
            let k = (u - 0.93) / 0.07;
            for left in [-1., 1.] {
                let to = unit(add(add([0.; 3], side, left), up, 0.25 * (beat - 3.6).cos() + 0.25));
                flat(p, to, 1.25 * (PI * (0.15 + 0.7 * k)).sin(), 0.55);
            }
        }
        if (0.66..0.74).contains(&u) {
            flat(add(p, up, girth(u) * 0.8), up, 0.42 * (u - 0.66) / 0.08, 0.6);
        }
    }

    fn submarine(&mut self) {
        let bob = 0.05 * self.phase(0.6).sin();
        let (cx, cy) = self.seen(add(SUB, [0., 1., 0.], bob));
        let (left, top) = (cx - 15, cy - 5);
        for (row, line) in (top..).zip(HULL) {
            let inside = (line.find(|c| c != ' ').unwrap_or(0), line.rfind(|c| c != ' ').unwrap_or(0));
            for (i, c) in line.bytes().enumerate() {
                if (inside.0..=inside.1).contains(&i) {
                    let lit = i as f32 / 30.;
                    let color = match c {
                        b'#' => WARM + 1 + (lit * 2.9) as u16,
                        b' ' => 0,
                        _ if lit > 0.55 => PEACH,
                        _ => WARM + 3,
                    };
                    self.dot(c, (left + i as i32, row), SUB[2] - 0.5, color);
                }
            }
        }
        // Clawd, whom the whale can hide.
        for (row, line) in (0..).zip(CLAWD.iter().chain([&LEGS[0]])) {
            for (i, c) in (0..).zip(line.bytes()) {
                let eye = row == 1 && (i == 5 || i == 12) && self.clock % 4.9 < 0.17;
                if c == b'#' || eye {
                    self.dot(if eye { b'-' } else { c }, (left + 6 + i, top + 3 + row), SUB[2] - 0.6, if eye { CREAM } else { CLAY });
                }
            }
        }
        self.lamp(bob, (left + 30, top + 6));
    }

    /// The spark at the end of its arm, and the light around it.
    fn lamp(&mut self, bob: f32, arm: (i32, i32)) {
        let (cx, cy) = self.seen(add(LAMP, [0., 1., 0.], bob));
        for x in arm.0..cx {
            self.dot(b'=', (x, arm.1), LAMP[2] - 0.4, WARM + 3);
        }
        let radius = 0.66 / LAMP[2] * ZOOM * self.rows as f32;
        let wide = self.ch as f32 / self.cw as f32;
        let (spin, pulse) = (self.phase(0.08), self.phase(1.2));
        let reach = radius * 2.6;
        for y in -(reach as i32)..=reach as i32 {
            for x in -((reach * wide) as i32)..=(reach * wide) as i32 {
                let (px, py) = (x as f32 / radius / wide, y as f32 / radius);
                let (gap, r) = (spark(px, py, spin, 1. + 0.03 * pulse.sin()).0, px.hypot(py));
                let at = (cx + x, cy + y);
                if gap < 0.03 {
                    let hot = 1.15 - 0.8 * r;
                    let color = if hot > 0.8 { CREAM } else if hot > 0.5 { PEACH } else { CLAY };
                    self.dot(BODY[(hot * 5.).clamp(0., 5.) as usize], at, LAMP[2] - 0.5, color);
                } else if gap < 0.1 {
                    self.dot(b' ', at, LAMP[2] - 0.5, 0);
                } else {
                    let grain = hash(i64::from(at.0), i64::from(at.1) + 900);
                    if grain > 0.35 + 0.25 * r {
                        self.dot(if r < 1.5 { b':' } else { b'.' }, at, 29., if r < 1.3 { WARM + 1 } else { HAZE });
                    }
                }
            }
        }
    }

    /// Kelp close to us, in the corners.
    fn kelp(&mut self) {
        for (k, high) in [(0.015, 0.42), (0.05, 0.28), (0.945, 0.36), (0.975, 0.55), (0.91, 0.2)] {
            let root = self.cols as f32 * k;
            for i in 0..(self.rows as f32 * high) as i32 {
                let y = self.rows as i32 - 1 - i;
                let up = i as f32 / self.rows as f32;
                let lean = |up: f32| 9. * up * (self.phase(0.35) + up * 7. + k * 20.).sin() + 2. * (up * 21. + k * 50.).sin();
                let x = (root + lean(up)) as i32;
                let char = if lean(up + 0.02) > lean(up) + 0.15 { b'/' } else if lean(up + 0.02) < lean(up) - 0.15 { b'\\' } else { b'|' };
                self.dot(char, (x, y), 3., FLOOR + 3);
                if i % 3 == 1 {
                    let left = i % 2 == 0;
                    self.dot(b'~', (x + if left { -1 } else { 1 }, y), 3., FLOOR + 2);
                }
            }
        }
    }

    /// The whale's thoughts over its head, what it says, and the answer.
    fn speech(&mut self) {
        let t = self.said;
        if t > TIMES[6] {
            return;
        }
        let (thoughts, says, answer) = TALKS[self.talk];
        let typed = |text: &str, from: f32, fast: f32| (((t - from) * fast).max(0.) as usize).min(text.len());
        // Over its back, a little behind its head.
        let angle = self.phase(std::f64::consts::TAU / ROUND) - 0.1;
        let (cx, cy) = self.seen(add(way(angle), [0., 1., 0.], THICK + 0.25));
        let left = (cx - 14).clamp(2, (self.cols as i32 - 40).max(2));
        let bottom = cy.max(6);
        if t < TIMES[3] {
            put(&mut self.cells, self.cols, b" <think> ", left - 1, bottom - 4, BLUE + 3);
            for (k, line) in thoughts.iter().enumerate() {
                let n = typed(line, TIMES[k] + 0.6, 15.);
                if n > 0 {
                    put(&mut self.cells, self.cols, format!(" {} ", &line[..n]).as_bytes(), left + 1, bottom - 3 + k as i32, BLUE + 4);
                }
            }
        } else if t < TIMES[5] {
            put(&mut self.cells, self.cols, b" </think> ", left - 1, bottom - 2, BLUE + 2);
            let n = typed(says, TIMES[3] + 0.8, 13.);
            put(&mut self.cells, self.cols, format!(" {} ", &says[..n]).as_bytes(), left - 1, bottom - 1, PALE);
        }
        if t > TIMES[4] {
            let (x, y) = self.seen(SUB);
            let n = typed(answer, TIMES[4], 16.);
            put(&mut self.cells, self.cols, format!(" {} ", &answer[..n]).as_bytes(), (x - 12).max(0), y + 7, CREAM);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_whale_stays_in_range() {
        for (w, h) in [(1920, 1080), (1366, 768), (100, 100), (3840, 2160)] {
            let (mut art, mut talks, mut blue) = (Art::new(w, h, 48, 42), 0, 0);
            for i in 0..if w == 1366 { 6_000 } else { 1_600 } {
                let before = art.said;
                art.step(0.25);
                talks += usize::from(art.said < before);
                blue = blue.max(art.cells.iter().filter(|&&c| (BLUE..=PALE).contains(&(c >> 7))).count());
                assert!(art.cells.iter().all(|&c| (32..127).contains(&(c & 127)) && usize::from(c >> 7) < COLORS.len()), "{i}");
            }
            // It comes by, once each round, and it's big.
            assert!(talks >= 2 && blue * 12 > art.cells.len(), "{w}: {talks} talks, {blue} blue");
        }
    }
}
