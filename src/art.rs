//! What the wallpaper shows: a grid of characters, computed from the time. Nothing here draws.

use std::f32::consts::TAU;

// Things worth tweaking.
const SPARK_X: f32 = 0.6;
const SPARK_Y: f32 = 0.43;
const SPARK_SIZE: f32 = 0.36;
const SPIN: f64 = 0.05;
pub const THOUGHTS: [&str; 16] = [
    "hmm", "why?", "what if", "let me check", "oh, interesting", "step 1", "found it", "try again",
    "hello", "one more look", "wait", "that works", "=>", "{ }", "yes, and", "good question",
];
const VERBS: [&str; 10] = [
    "Pondering", "Noodling", "Percolating", "Clauding", "Moseying", "Ruminating", "Simmering",
    "Spelunking", "Vibing", "Puttering",
];
/// 0xRRGGBB, from the background to cream.
pub const COLORS: [u32; 9] = [
    0x161512, 0x26231e, 0x37322b, 0x544c41, 0x7d4a38, 0xb4634a, 0xd97757, 0xeda082, 0xf3e9dc,
];

const DIM: u16 = 3;
const CLAY: u16 = 6;
const CREAM: u16 = 8;
const FIELD: &[u8; 9] = b"  ..::-=+";
pub const BODY: &[u8; 6] = b"+*##%@";
/// Uneven on purpose, like the hand-drawn mark: angle in degrees, length, half width.
pub const RAYS: [(f32, f32, f32); 12] = [
    (2., 0.97, 0.062), (31., 0.90, 0.058), (58., 1.0, 0.060), (88., 0.93, 0.064),
    (117., 0.98, 0.057), (149., 0.91, 0.061), (178., 1.0, 0.060), (209., 0.92, 0.063),
    (241., 0.97, 0.057), (268., 0.99, 0.062), (302., 0.90, 0.060), (333., 0.98, 0.058),
];
pub const CLAWD: [&str; 4] =
    ["   ############   ", "   ## ###### ##   ", " ################ ", "   ############   "];
pub const LEGS: [&str; 3] = ["    # #    # #    ", "   # #    # #     ", "     # #    # #   "];

pub const fn cell(char: u8, color: u16) -> u16 {
    color << 7 | char as u16
}

pub struct Rng(pub u64);

impl Rng {
    /// xorshift64*, from 0 to 1.
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn pick(&mut self, list: &[&'static str]) -> &'static str {
        list[(self.next() * list.len() as f32) as usize]
    }
}

struct Thought {
    age: f32,
    angle: f32,
    text: &'static str,
}

struct Clawd {
    x: f32,
    goal: f32,
    wait: f32,
    said: f32,
    blink: f32,
    verb: &'static str,
}

struct Ray {
    cos: f32,
    sin: f32,
    len: f32,
    half: f32,
    rim: f32,
    edge: u8,
}

pub struct Art {
    pub cw: i32,
    pub ch: i32,
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<u16>,
    width: f32,
    height: f32,
    floor: i32,
    grain: Vec<f32>,
    clock: f64,
    rng: Rng,
    thoughts: Vec<Thought>,
    clawd: Clawd,
}

/// The character that leans the way a ray does.
pub fn stroke(angle: f32) -> u8 {
    match angle.to_degrees().rem_euclid(180.) {
        d if !(22. ..=158.).contains(&d) => b'-',
        d if d < 75. => b'\\',
        d if d < 105. => b'|',
        _ => b'/',
    }
}

/// The size of a character in pixels, and the grid that covers a display.
pub fn grid(width: i32, height: i32) -> (i32, i32, usize, usize) {
    fine_grid(width, height, 67.5, 12)
}

/// The same with about as many `lines` as asked for, but no character lower than `least` pixels.
pub fn fine_grid(width: i32, height: i32, lines: f32, least: i32) -> (i32, i32, usize, usize) {
    let ch = ((height as f32 / lines / 2.).round() as i32 * 2).max(least);
    let cw = ch / 2;
    (cw, ch, (width as usize).div_ceil(cw as usize).max(1), (height as usize).div_ceil(ch as usize).max(1))
}

/// Writes text into a grid; what falls outside is left out.
pub fn put(cells: &mut [u16], cols: usize, text: &[u8], x: i32, y: i32, color: u16) {
    if y < 0 || y as usize >= cells.len() / cols {
        return;
    }
    for (x, &c) in (x..).zip(text) {
        if x >= 0 && x < cols as i32 {
            cells[y as usize * cols + x as usize] = cell(c, color);
        }
    }
}

/// Writes the first `n` characters of what somebody says, on a dark ground, so that it can be read over anything.
/// `x` is where it starts. It's moved if it would leave the display.
pub fn say(cells: &mut [u16], cols: usize, text: &str, n: usize, x: i32, y: i32, color: u16) {
    let (blank, len) = ([b' '; 64], text.len() as i32);
    let x = x.clamp(1, (cols as i32 - len - 1).max(1));
    for row in -1..=1 {
        let less = i32::from(row != 0);
        put(cells, cols, &blank[..(len + 4 - 2 * less) as usize], x - 2 + less, y + row, 0);
    }
    put(cells, cols, &text.as_bytes()[..n], x, y, color);
}

/// Clawd, 18 cells wide and 5 high with its feet. `step` is None when it stands still.
pub fn clawd(cells: &mut [u16], cols: usize, x: i32, y: i32, step: Option<usize>, blink: bool, colors: (u16, u16)) {
    let legs = LEGS[step.map_or(0, |s| 1 + s % 2)];
    for (row, line) in (y..).zip(CLAWD.iter().chain([&legs])) {
        for (i, c) in (0..).zip(line.bytes()) {
            if c == b'#' {
                put(cells, cols, b"#", x + i, row, colors.0);
            } else if row == y + 1 && (i == 5 || i == 12) {
                put(cells, cols, if blink { b"-" } else { b" " }, x + i, row, colors.1);
            }
        }
    }
}

/// How far a point is outside the spark (below 0 is inside), and the angle of the nearest ray.
/// The spark's radius is 1.
pub fn spark(x: f32, y: f32, spin: f32, breath: f32) -> (f32, f32) {
    if x * x + y * y > 1.25 * 1.25 {
        return (9., 0.);
    }
    RAYS.iter().fold((9f32, 0f32), |best, &(deg, len, half)| {
        let (angle, len, half) = (deg.to_radians() + spin, len * breath, half * 1.15);
        let (sin, cos) = angle.sin_cos();
        let along = x * cos + y * sin;
        let gap = ((y * cos - x * sin).abs() - half * (1.15 - 0.4 * along / len)).max(along - len);
        if along >= 0. && gap < best.0 { (gap, angle) } else { best }
    })
}

impl Art {
    /// `bar` is the height of the taskbar, which Clawd stays above.
    pub fn new(width: i32, height: i32, bar: i32, seed: u64) -> Self {
        let (cw, ch, cols, rows) = grid(width, height);
        let mut rng = Rng(seed | 1);
        Self {
            cw,
            ch,
            cols,
            rows,
            cells: vec![0; cols * rows],
            width: width as f32,
            height: height as f32,
            floor: (height - bar) / ch - 2,
            grain: (0..cols * rows).map(|_| rng.next()).collect(),
            clock: 0.,
            thoughts: (0..9)
                .map(|i| Thought { age: i as f32 / 9., angle: i as f32 * 2.4, text: THOUGHTS[i] })
                .collect(),
            clawd: Clawd { x: 30., goal: 60., wait: 0., said: 0., blink: 3., verb: VERBS[0] },
            rng,
        }
    }

    /// Moves everything on by `dt` seconds and fills `cells`.
    pub fn step(&mut self, dt: f32) {
        self.clock += f64::from(dt);
        self.field();
        self.drift(dt);
        self.walk(dt);
    }

    /// The angle something turning at `speed` has reached. Kept small, so it stays exact for weeks.
    fn phase(&self, speed: f64) -> f32 {
        (self.clock * speed % std::f64::consts::TAU) as f32
    }

    fn put(&mut self, text: &[u8], x: i32, y: i32, color: u16) {
        put(&mut self.cells, self.cols, text, x, y, color);
    }

    fn radius(&self) -> f32 {
        self.width.min(self.height) * SPARK_SIZE
    }

    fn field(&mut self) {
        let (cw, ch, radius) = (self.cw as f32, self.ch as f32, self.radius());
        let (cx, cy) = (self.width * SPARK_X, self.height * SPARK_Y);
        let breath = 1. + 0.035 * self.phase(0.8).sin();
        let (spin, wobble) = (self.phase(SPIN), self.phase(0.9));
        let mut i = 0.;
        let rays = RAYS.map(|(deg, len, half)| {
            let angle = deg.to_radians() + spin;
            let (sin, cos) = angle.sin_cos();
            i += 2.4;
            Ray {
                cos,
                sin,
                half,
                len: len * breath * (1. + 0.07 * (wobble + i).sin()),
                // An outline one cell thick: cells are twice as tall as wide, so flat rays need more.
                rim: (cw * sin.abs() + ch * cos.powi(8)) * 0.95 / radius,
                edge: stroke(angle),
            }
        });
        let ring = (self.clock * 0.22 % 3.2) as f32;
        let (wave, a, b, c, d) =
            (self.phase(2.2), self.phase(0.17), self.phase(0.13), self.phase(0.11), self.phase(0.09));
        let across: Vec<(f32, f32)> = (0..self.cols)
            .map(|x| ((x as f32 + 0.5) * cw - cx) / radius)
            .map(|x| (x, 2. * (x * 1.3 - d).sin()))
            .collect();

        for (row, (cells, grain)) in
            self.cells.chunks_mut(self.cols).zip(self.grain.chunks(self.cols)).enumerate()
        {
            let y = ((row as f32 + 0.5) * ch - cy) / radius;
            let bend = 1.5 * (y * 1.9 + a).sin() + b;
            for ((out, &grain), &(x, sway)) in cells.iter_mut().zip(grain).zip(&across) {
                let r = (x * x + y * y).sqrt();
                if r < 1.2 {
                    let (best, ray) = rays
                        .iter()
                        .filter_map(|q| {
                            let along = x * q.cos + y * q.sin;
                            let side = (y * q.cos - x * q.sin).abs();
                            let half = q.half * (1.15 - 0.4 * along / q.len);
                            (along >= 0.).then(|| ((side - half).max(along - q.len), q))
                        })
                        .min_by(|a, b| a.0.total_cmp(&b.0))
                        .unwrap_or((9., &rays[0]));
                    if best < 0. {
                        let ink = (0.5 + 0.5 * (r * 8. - wave).sin()) * 0.75 + grain * 0.25;
                        let color = if ink > 0.86 { 7 } else if ink < 0.16 { 5 } else { CLAY };
                        *out = cell(BODY[(ink * 5.99) as usize], color);
                        continue;
                    }
                    if best < ray.rim {
                        *out = cell(ray.edge, 5);
                        continue;
                    }
                }
                let mut v = 0.5 + 0.25 * (x * 2.6 + bend).sin() + 0.25 * (y * 3.4 - c + sway).sin();
                v = v * 0.75 + (grain - 0.5) * 0.3;
                let off = r - ring;
                if off.abs() < 0.5 {
                    v += 0.4 * (-off * off * 40.).exp() * (1. - ring / 3.2);
                }
                let n = ((v * 9.).max(0.) as usize).min(8);
                *out = cell(FIELD[n], if n < 5 { 1 } else if n < 7 { 2 } else { DIM });
            }
        }
    }

    /// Thoughts drift out of the spark and fade.
    fn drift(&mut self, dt: f32) {
        let radius = self.radius();
        for i in 0..self.thoughts.len() {
            let mut age = self.thoughts[i].age + dt / 16.;
            if age >= 1. {
                age = 0.;
                self.thoughts[i].angle = self.rng.next() * TAU;
                self.thoughts[i].text = self.rng.pick(&THOUGHTS);
            }
            self.thoughts[i].age = age;
            let Thought { angle, text, .. } = self.thoughts[i];
            let color = match age {
                a if a < 0.06 => 5,
                a if a < 0.45 => CREAM,
                a if a < 0.6 => 7,
                a if a < 0.75 => 5,
                a if a < 0.9 => 4,
                _ => DIM,
            };
            let far = (1.12 + age * 1.1) * radius;
            let x = (self.width * SPARK_X + angle.cos() * far) / self.cw as f32 - text.len() as f32 / 2.;
            let y = ((self.height * SPARK_Y + angle.sin() * far) / self.ch as f32).round() as i32;
            if y < self.floor - 9 {
                self.put(format!(" {text} ").as_bytes(), x.round() as i32 - 1, y, color);
            }
        }
    }

    fn walk(&mut self, dt: f32) {
        let floor = self.floor;
        for x in 0..self.cols as i32 {
            let c = b"_____.___,____'__"[((x * 7 + (x >> 3)) % 17) as usize];
            self.put(&[c], x, floor + 1, DIM);
        }

        let cols = self.cols as f32;
        let c = &mut self.clawd;
        let gap = c.goal - c.x;
        let walking = c.wait <= 0.;
        if walking {
            c.x += gap.clamp(-7. * dt, 7. * dt);
            if gap.abs() < 0.5 {
                c.wait = 6. + self.rng.next() * 8.;
                c.verb = self.rng.pick(&VERBS);
                c.said = 0.;
            }
        } else {
            c.wait -= dt;
            c.said += dt;
            if c.wait <= 0. {
                c.goal = 2. + self.rng.next() * (cols - 22.).max(1.);
            }
        }
        c.blink = if c.blink < -0.15 { 2. + self.rng.next() * 4. } else { c.blink - dt };

        let (x, blink, said, verb) = (c.x.round() as i32, c.blink < 0., c.said, c.verb);
        let quarter = (self.clock * 4.) as usize;
        let legs = LEGS[if walking { 1 + quarter % 2 } else { 0 }];
        for (row, line) in (floor - 4..).zip(CLAWD.iter().chain([&legs])) {
            for (i, &c) in (0..).zip(line.as_bytes()) {
                if c == b'#' {
                    self.put(b"#", x + i, row, CLAY);
                } else if row == floor - 3 && (i == 5 || i == 12) {
                    self.put(if blink { b"-" } else { b" " }, x + i, row, CREAM);
                }
            }
        }
        if !walking {
            let spinner = ["*", "+", "x", "+"][quarter % 4];
            let line = format!("{spinner} {verb}{}", &"..."[..1 + quarter / 2 % 3]);
            let typed = ((said * 18.) as usize).min(line.len());
            self.put(&line.as_bytes()[..typed], (x + 1).min(self.cols as i32 - 18), floor - 6, CREAM);
        }
    }
}

/// From dark to light, for all that is solid.
pub const SOLID: &[u8; 10] = b" .:-=+*#%@";

/// The character and colour for so much light, from 0 to 1. A hue is seven colours, and `own` a fixed random number.
pub fn tone(chars: &[u8; 10], hue: u16, k: f32, own: f32) -> u16 {
    let level = k * 9.4 + (own - 0.5) * 0.8;
    if level < 1. {
        return cell(b' ', 0);
    }
    cell(chars[level.min(9.) as usize], hue + (k * 6.9 + (own - 0.5) * 0.4).clamp(0., 6.) as u16)
}

/// A place or a way in space.
pub type V = [f32; 3];

pub fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn along(o: V, d: V, t: f32) -> V {
    std::array::from_fn(|k| o[k] + d[k] * t)
}

pub fn unit(a: V) -> V {
    let long = dot(a, a).sqrt().max(1e-6);
    a.map(|c| c / long)
}

/// A fixed random number from 0 to 1 for a place.
pub fn hash(a: i64, b: i64) -> f32 {
    let h = a.wrapping_mul(0x1E37_79B9_7F4A_7C15).wrapping_add(b.wrapping_mul(0x42B2_AE3D_27D4_EB4F)) as u64;
    let h = (h ^ h >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    ((h ^ h >> 27).wrapping_mul(0x94D0_49BB_1331_11EB) >> 40) as f32 / (1u64 << 24) as f32
}

pub fn noise(x: f32, y: f32) -> f32 {
    let (i, j, f, g) = (x.floor(), y.floor(), x - x.floor(), y - y.floor());
    let at = |a: f32, b: f32| hash((i + a) as i64, (j + b) as i64);
    let (f, g) = (f * f * (3. - 2. * f), g * g * (3. - 2. * g));
    let (a, b) = (at(0., 0.) + (at(1., 0.) - at(0., 0.)) * f, at(0., 1.) + (at(1., 1.) - at(0., 1.)) * f);
    a + (b - a) * g
}

/// Noise with finer noise on it, from 0 to 1.
pub fn cloud(x: f32, y: f32) -> f32 {
    0.53 * noise(x, y) + 0.27 * noise(x * 2.1 + 9., y * 2.1) + 0.13 * noise(x * 4.3, y * 4.3 + 5.) + 0.07 * noise(x * 8.7, y * 8.7)
}

pub fn smooth(k: f32) -> f32 {
    let k = k.clamp(0., 1.);
    k * k * (3. - 2. * k)
}

/// How much of a small round light reaches a place at this distance.
pub fn glow(d2: f32, size: f32) -> f32 {
    (-d2 / (size * size)).exp()
}

#[derive(Clone, Copy, PartialEq)]
pub enum Shape {
    Box,
    Ball,
    Tube,
}

/// A thing: its shape, which fills a box given as x, y and z from and to, its hue, how light it is, and what's on it.
pub type Thing = (Shape, [f32; 6], u16, f32, u8);

/// Turns a place around the upright axis.
pub fn turn(p: V, a: f32) -> V {
    let (sin, cos) = a.sin_cos();
    [p[0] * cos + p[2] * sin, p[1], p[2] * cos - p[0] * sin]
}

/// Where a ray goes into a thing, and the way out of its surface there.
pub fn enter(shape: Shape, b: &[f32; 6], o: V, d: V) -> Option<(f32, V)> {
    let inv = d.map(|c| 1. / if c.abs() < 1e-6 { 1e-6 } else { c });
    let (mut near, mut out, mut side) = (f32::MIN, f32::MAX, 0);
    for k in 0..3 {
        let (p, q) = ((b[2 * k] - o[k]) * inv[k], (b[2 * k + 1] - o[k]) * inv[k]);
        if p.min(q) > near {
            (near, side) = (p.min(q), k);
        }
        out = out.min(p.max(q));
    }
    if near >= out || out <= 0. {
        return None;
    }
    let mut normal = [0.; 3];
    normal[side] = -d[side].signum();
    if shape == Shape::Box {
        return (near > 0.).then_some((near, normal));
    }
    let half: V = std::array::from_fn(|k| (b[2 * k + 1] - b[2 * k]) / 2.);
    let (mut p, mut v): (V, V) = (std::array::from_fn(|k| (o[k] - b[2 * k] - half[k]) / half[k]), std::array::from_fn(|k| d[k] / half[k]));
    if shape == Shape::Tube {
        // First its flat ends.
        if side == 1 && near > 0. && (p[0] + v[0] * near).hypot(p[2] + v[2] * near) < 1. {
            return Some((near, normal));
        }
        (p[1], v[1]) = (0., 0.);
    }
    let (a, c, e) = (dot(v, v), dot(p, v), dot(p, p) - 1.);
    let root = c * c - a * e;
    if root <= 0. {
        return None;
    }
    let t = (-c - root.sqrt()) / a;
    let at = along(p, v, t);
    (t > 0. && t >= near - 1e-3 && t <= out + 1e-3).then(|| (t, unit(std::array::from_fn(|k| at[k] / half[k]))))
}

/// The first thing on a ray.
pub fn meet<'a>(things: impl Iterator<Item = &'a Thing>, o: V, d: V) -> Option<(f32, V, &'a Thing)> {
    let mut best: Option<(f32, V, &Thing)> = None;
    for thing in things {
        if let Some((t, normal)) = enter(thing.0, &thing.1, o, d) && best.as_ref().is_none_or(|b| t < b.0) {
            best = Some((t, normal, thing));
        }
    }
    best
}

/// Clawd as boxes, nine wide, standing on y 0 and looking towards us (-z). `step` is None when it stands still.
/// The colour of its eyes is 0.
pub fn crab(color: u16, arms: (f32, f32), step: Option<f32>, blink: bool) -> Vec<Thing> {
    let mut parts = vec![
        (Shape::Box, [-3.5, 3.5, 1.1, 5.4, -1.9, 1.9], color, 1., 0),
        (Shape::Box, [-4.7, -3.5, 2.3 + arms.0, 3.5 + arms.0, -0.9, 0.9], color, 1., 0),
        (Shape::Box, [3.5, 4.7, 2.3 + arms.1, 3.5 + arms.1, -0.9, 0.9], color, 1., 0),
    ];
    for (i, x) in [-2.9, -1.5, 0.7, 2.1].into_iter().enumerate() {
        let up = step.map_or(0., |s| 0.5 * (s + i as f32 * std::f32::consts::PI).sin().max(0.));
        parts.push((Shape::Box, [x, x + 0.8, up, 1.2, -0.8, 0.8], color, 1., 0));
    }
    for x in [-2.5, 1.4] {
        let (low, high) = if blink { (3.7, 4.) } else { (3.2, 4.5) };
        parts.push((Shape::Box, [x, x + 1.1, low, high, -2.1, -1.8], 0, 0., 0));
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_hour_at_several_sizes_stays_in_range() {
        for (w, h) in [(1920, 1080), (1366, 768), (100, 100), (3840, 2160)] {
            let mut art = Art::new(w, h, 48, 42);
            for i in 0..if w < 1920 { 40_000 } else { 4_000 } {
                art.step(0.09);
                assert!(art.clawd.x >= 2. && art.clawd.x <= (art.cols as f32).max(61.), "{i}");
                assert!(art.cells.iter().all(|&c| (32..127).contains(&(c & 127)) && usize::from(c >> 7) < COLORS.len()));
            }
        }
    }
}
