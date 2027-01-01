//! Above the Clouds: Clawd in a balloon over a sea of clouds, from dusk through a night with a moon to dawn.
//! x is to the right, y up and z away from us. We look straight ahead and fly that way, and the balloon stays with us.
//! The clouds are hills: round puffs in a tile that repeats, in three sizes on top of each other. For each column
//! we walk over them from near to far, and what is higher than all before it is seen.

use crate::art::{self, Rng, Shape, THOUGHTS, Thing, V, along, cell, dot, glow, hash, meet, noise, put, say, smooth, spark, turn, unit};
use crate::house;
use std::f32::consts::{PI, TAU};

/// 0xRRGGBB: night, and then hues in seven steps each.
pub const COLORS: [u32; 50] = [
    0x0b0b0f, 0x14161c, 0x232733, 0x3a4152, 0x5a6379, 0x838ca0, 0xb4bccb, 0xeef1f6, 0x15132a, 0x251f4a, 0x3d3378, 0x5e4fae, 0x8b79dc,
    0xbcaef6, 0xebe4ff, 0x23121d, 0x421d33, 0x702f50, 0xa84a6f, 0xda7594, 0xf7adb9, 0xffe6e4, 0x25140f, 0x472318, 0x783c28, 0xad583d,
    0xd97757, 0xf3a97e, 0xffe3c6, 0x1c150c, 0x3a2a15, 0x684a22, 0x9c7136, 0xcf9d52, 0xefc988, 0xfff1d2, 0x101630, 0x1b2760, 0x3046b0,
    0x4d6bfe, 0x93a6ff, 0xd3dcff, 0xf3f6ff, 0x121110, 0x211f1d, 0x37332f, 0x524d47, 0x736c64, 0x9d958b, 0xcdc6bb,
];
const SLATE: u16 = 1;
const VIOLET: u16 = 8;
const ROSE: u16 = 15;
const CLAY: u16 = 22;
const GOLD: u16 = 29;
const BLUE: u16 = 36;
const ROCK: u16 = 43;
/// From dark to light: the sky, the clouds, and all that is solid.
const SKY: &[u8; 10] = b" ..''::;;*";
const CLOUD: &[u8; 10] = b" .:~coO08@";
const SOLID: &[u8; 10] = b" .:-=+*#%@";

const LINES: f32 = 108.;
const TICKS: f64 = 5.;
/// How high we are, and where the horizon is, from 0 to 1 down the display.
const EYE: f32 = 26.;
const LEVEL: f32 = 0.47;
/// How fast we fly, and how long a day is.
const SPEED: f64 = 3.;
const DAY: f64 = 600.;
/// The tile with the puffs: so many places each way, and so far from one to the next.
const TILE: usize = 256;
const GAP: f32 = 1.5;
/// After this way everything repeats, and there is a mountain in each part of it.
const ROUND: f64 = TILE as f64 * GAP as f64 * 40.;
const PEAKS: i64 = 34;
const PART: f32 = (ROUND / PEAKS as f64) as f32;
/// The balloon, at the floor of its basket, and the middle of its envelope over that.
const BALLOON: V = [15., 17.4, 80.];
const MIDDLE: f32 = 16.2;
const WIDE: f32 = 8.6;
const MOUTH: f32 = 6.6;

/// What happens comes round after this time: a line, a banner, the whale, and another line.
const TURN: f64 = 150.;
const BANNER: (f32, f32) = (17., 42.);
const WHALE: (f32, f32) = (64., 52.);
const LINE: f32 = 5.;

/// Clawd talks to itself.
const LINES_ALONE: [&str; 23] = [
    "No signal up here. Lovely.",
    "I can see my context from here.",
    "Is that the sun, or is that me?",
    "Steering? No. But I have opinions.",
    "Cloud computing. Finally.",
    "That one looks like a semicolon.",
    "I packed snacks and one unit test.",
    "Up is just forward with confidence.",
    "Below us: weather. Above us: nothing due.",
    "I asked the wind. It said \"it depends\".",
    "Still up. Checking again. Still up.",
    "That cloud is 90% water, 10% maybe.",
    "We're not lost. We're exploring the space.",
    "Nobody has asked me anything for an hour.",
    "I should write this down. Or just look.",
    "Somewhere down there, a build is running.",
    "The balloon runs on hot air. So do most plans.",
    "I named that cloud. Then it was two clouds.",
    "Slow is a speed too.",
    "If I drop a token, does it make a sound?",
    "The map says: here be tokens.",
    "Good altitude. Would float again.",
    "I thought about it. It's nice out.",
];
/// What they say when the whale is there, in turn: the whale first.
const TALKS: [[&str; 3]; 11] = [
    ["wait. this is not the sea.", "It's close enough.", "It's softer."],
    ["I thought for nine minutes: hello.", "Hello. Worth it.", "I had a longer one."],
    ["do I float, or do I not sink?", "Yes.", "Thank you. That helps."],
    ["I came up for air.", "We have plenty. Take some.", "It tastes of Tuesday."],
    ["how high is the sky? let me think.", "Take your time.", "I did. High."],
    ["Nice balloon. Is it open?", "Only at the bottom.", "Good enough."],
    ["I dive deep. This is the other way.", "You seek deep, I seek snacks.", "Fair."],
    ["hmm. the clouds have no bottom.", "They do. It's called rain.", "Oh. I know rain."],
    ["Are we there yet?", "Where?", "I was hoping you knew."],
    ["I counted the stars. then again.", "And?", "Two different numbers."],
    ["Race you to the morning.", "We're both going three knots.", "So it's close."],
];
/// What the little plane pulls behind it.
const BANNERS: [&str; 19] = [
    "ALL TESTS PASSED  (WE CHECKED TWICE)",
    "404: GROUND NOT FOUND",
    "GOOD QUESTION!",
    "git push origin sky",
    "HAVE YOU TRIED TURNING IT OFF AND UP AGAIN",
    "YOUR AD HERE. OR JUST A NICE WORD",
    "DRINK SOME WATER",
    "LOOK UP. OH. YOU ARE",
    "IT WORKS ON MY CLOUD",
    "TODO: LAND",
    "LOST: ONE SEMICOLON. REWARD: ONE COLON",
    "HAPPY BIRTHDAY TO SOMEBODY, PROBABLY",
    "THIS BANNER IS 38 CHARACTERS LONG. MAYBE",
    "SAVE YOUR WORK",
    "NO BUGS ABOVE 3000 METRES",
    "YOU ARE DOING FINE",
    "SLOW DOWN, IT'S ONLY A DEADLINE",
    "MERGE CONFLICTS RESOLVED WITH HUGS",
    "THE ANSWER IS ON THE OTHER SIDE",
];

type Light = (u16, f32);

/// The time of the day, as what it does to the light.
struct Hour {
    /// How far to the side the sun is for one ahead, how high, and how much of its light there is.
    side: f32,
    high: f32,
    sun: f32,
    /// The way to what lights the clouds, and its height for one to the side.
    way: V,
    rise: f32,
    moon: f32,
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
    /// How high the puffs are at each place of the tile.
    tile: Vec<f32>,
    /// How far we look, step by step.
    steps: Vec<f32>,
    /// How far away what is drawn in each cell is.
    far: Vec<f32>,
    /// The sky with the sun and the moon. It's drawn once a second.
    above: Vec<u16>,
    /// The clouds and mountains in each cell, and how far away they are. Half of the columns are looked at in each step.
    sea: Vec<(u16, f32)>,
    stars: Vec<f32>,
    /// A fixed random number for each cell.
    grain: Vec<f32>,
    /// Which lines come first.
    first: i64,
    clock: f64,
    tick: i64,
}

impl Art {
    pub fn new(width: i32, height: i32, _bar: i32, seed: u64) -> Self {
        let (cw, ch, cols, rows) = art::fine_grid(width, height, LINES, 10);
        let mut rng = Rng(seed | 1);
        let level = (rows as f32 * LEVEL) as usize;
        let mut tile = vec![0f32; TILE * TILE];
        for i in 0..620 {
            // Many small puffs and a few large ones.
            let r = 4. + 15. * rng.next().powi(3) + if i % 40 == 0 { 8. } else { 0. };
            let (x, y) = (rng.next() * TILE as f32, rng.next() * TILE as f32);
            for dy in -(r as i32)..=r as i32 {
                for dx in -(r as i32)..=r as i32 {
                    let d2 = (dx * dx + dy * dy) as f32 / (r * r);
                    let (a, b) = ((x as i32 + dx).rem_euclid(TILE as i32) as usize, (y as i32 + dy).rem_euclid(TILE as i32) as usize);
                    let h = &mut tile[b * TILE + a];
                    *h = h.max(r * 1.15 * (1. - d2).max(0.).sqrt());
                }
            }
        }
        let steps = std::iter::successors(Some(34f32), |z| Some(z * 1.03)).take_while(|&z| z < 1100.).collect();
        Self {
            cw,
            ch,
            cols,
            rows,
            cells: vec![cell(b' ', 0); cols * rows],
            level,
            // On a narrow display, less is seen at the sides.
            focal: (cols as f32 * 0.9).max(rows as f32 * 3.2 * 0.9),
            tile,
            steps,
            far: vec![f32::MAX; cols * rows],
            above: Vec::new(),
            sea: Vec::new(),
            stars: (0..cols * level).map(|_| if rng.next() > 0.988 { 0.25 + 0.75 * rng.next().powi(2) } else { 0. }).collect(),
            grain: (0..cols * rows).map(|_| rng.next()).collect(),
            first: (rng.next() * 1000.) as i64,
            // It starts a little before the sun goes down.
            clock: DAY * (0.12 + 0.06 * f64::from(rng.next())),
            tick: -1,
        }
    }

    /// Moves everything on by `dt` seconds and fills `cells`.
    pub fn step(&mut self, dt: f32) {
        self.clock += f64::from(dt);
        let tick = (self.clock * TICKS) as i64;
        if tick == self.tick {
            return;
        }
        self.tick = tick;
        let hour = self.hour();
        self.far.fill(f32::MAX);
        if self.above.is_empty() || tick % TICKS as i64 == 0 {
            self.sky(&hour);
            self.discs(&hour);
            self.above = self.cells[..self.level * self.cols].to_vec();
        } else {
            self.cells[..self.above.len()].copy_from_slice(&self.above);
        }
        self.thoughts(&hour);
        self.geese(&hour);
        self.clouds(&hour);
        self.whale(&hour);
        self.plane(&hour);
        self.balloon(&hour);
        self.talk();
    }

    /// The angle something turning at `speed` has reached. Kept small, so it stays exact for weeks.
    fn phase(&self, speed: f64) -> f32 {
        (self.clock * speed % std::f64::consts::TAU) as f32
    }

    /// Something that moves on at `speed`, for noise. It comes round after days.
    fn drift(&self, speed: f64) -> f32 {
        (self.clock * speed % 4096.) as f32
    }

    /// Which round of things that happen it is, and the seconds since it began.
    fn turn(&self) -> (i64, f32) {
        ((self.clock / TURN) as i64, (self.clock % TURN) as f32)
    }

    fn hour(&self) -> Hour {
        let a = (self.clock / DAY % 1.) as f32 * TAU;
        // It stays near the horizon for long, goes under at the left, and comes up at the right.
        let (high, side) = (0.04 + 0.33 * a.cos().powi(3), -0.4 * a.sin());
        let sun = smooth((high + 0.075) / 0.1);
        let night = 1. - sun;
        let way = if sun > 0.25 { [side * 1.3, high.max(0.02) + 0.13, 1.] } else { [-0.5, 0.45, 0.75] };
        let long = way[0].hypot(way[2]);
        Hour { side, high, sun, way: unit(way), rise: way[1] / long, moon: night }
    }

    /// The cell where a place is seen.
    fn seen(&self, p: V) -> (f32, f32) {
        (self.cols as f32 * 0.5 + p[0] / p[2] * self.focal, self.level as f32 - (p[1] - EYE) / p[2] * self.focal * 0.5)
    }

    /// The way through a cell from our eye. Its length ahead is one.
    fn ray(&self, col: usize, row: usize) -> V {
        [(col as f32 + 0.5 - self.cols as f32 * 0.5) / self.focal, (self.level as f32 - row as f32 - 0.5) * 2. / self.focal, 1.]
    }

    /// The cells around a place: columns and rows, from and to.
    fn frame(&self, at: V, wide: f32, up: f32, down: f32) -> [usize; 4] {
        let (x, y) = self.seen(at);
        let k = self.focal / at[2];
        let cut = |v: f32, most: usize| (v.max(0.) as usize).min(most);
        [cut(x - wide * k, self.cols), cut(x + wide * k + 1., self.cols), cut(y - up * k * 0.5, self.rows), cut(y + down * k * 0.5 + 1., self.rows)]
    }

    /// The light of the sky in a place of it: to the side, and up from the horizon from 0 to 1.
    fn air(&self, hour: &Hour, side: f32, up: f32, own: f32) -> Light {
        let off = (side - hour.side).abs();
        let warm = hour.sun * (-off * 1.5 - up * 1.9).exp();
        let day = smooth((hour.high - 0.05) * 5.);
        let k = 0.07 + 0.62 * warm + 0.12 * hour.sun * (1. - up) + 0.07 * day + 0.07 * hour.moon * (1. - up).powi(3);
        let h = up * 1.25 + off * 0.42 + (own - 0.5) * 0.16 - 0.15 * day;
        let hue = if hour.sun < 0.12 { if h < 0.35 { VIOLET } else { SLATE } } else { match h {
            h if h < 0.14 => GOLD,
            h if h < 0.38 => CLAY,
            h if h < 0.62 => ROSE,
            h if h < 1.05 => VIOLET,
            _ => SLATE,
        } };
        (hue, k)
    }

    fn sky(&mut self, hour: &Hour) {
        let (drift, wink) = (self.drift(0.006), self.tick / 12);
        for row in 0..self.level {
            let up = 1. - row as f32 / self.level as f32;
            for col in 0..self.cols {
                let i = row * self.cols + col;
                let own = self.grain[i];
                let side = (col as f32 - self.cols as f32 * 0.5) / self.focal;
                let (hue, k) = self.air(hour, side, up, own);
                // Thin high clouds in long streaks.
                let streak = smooth((noise(side * 3.2 + drift + up * 2., up * 11. + side * 1.5) - 0.52) * 2.6) * (0.06 + 0.2 * hour.sun * (1. - up * 0.6));
                let star = self.stars[i] * smooth((hour.moon - 0.45) * 2.) * if self.stars[i] > 0.8 && hash(i as i64, wink) > 0.85 { 0.6 } else { 1. };
                self.cells[i] = if star > 0.1 { tone(SKY, SLATE, star, 0.5) } else { tone(SKY, hue, (k + streak) * 1.2, own) };
            }
        }
    }

    /// The sun, which is the Claude spark, and the moon.
    fn discs(&mut self, hour: &Hour) {
        let size = (self.cols as f32 / 26.).max(4.);
        let (cx, cy) = (self.cols as f32 * 0.5 + hour.side * self.focal, self.level as f32 - hour.high * self.focal * 0.5);
        let (spin, breath) = (self.phase(0.03), 1. + 0.03 * self.phase(0.6).sin());
        for (col, row, x, y) in self.disc(cx, cy, size, 2.1) {
            let (r, (gap, _)) = (x.hypot(y), spark(x, y, spin, breath));
            let i = row * self.cols + col;
            if gap < 0.04 {
                self.cells[i] = tone(SOLID, if r < 0.55 { GOLD } else { CLAY }, 1.06 - 0.35 * r, self.grain[i]);
            } else if r < 2.1 {
                let (hue, k) = self.air(hour, (col as f32 - self.cols as f32 * 0.5) / self.focal, 1. - row as f32 / self.level as f32, self.grain[i]);
                self.cells[i] = tone(SKY, if r < 1.3 { GOLD } else { hue }, k * 1.2 + 0.5 * (1. - r / 2.1), self.grain[i]);
            }
        }
        if hour.moon > 0.3 {
            // It moves slowly to the right while it's night.
            let way = ((self.clock / DAY % 1.) as f32 - 0.5) * 0.9;
            let (cx, cy) = (self.cols as f32 * (0.34 + way), self.level as f32 * (0.3 + 3.2 * way * way));
            for (col, row, x, y) in self.disc(cx, cy, size * 0.62, 2.6) {
                let r = x.hypot(y);
                let i = row * self.cols + col;
                let crescent = r < 1. && (x - 0.45).hypot(y + 0.2) > 0.92;
                if crescent {
                    let spots = 0.16 * noise(x * 3.1 + 9., y * 3.1);
                    self.cells[i] = tone(SOLID, GOLD, (0.92 - spots) * hour.moon, self.grain[i]);
                } else if r < 1. {
                    self.cells[i] = tone(SKY, SLATE, 0.14, self.grain[i]);
                } else {
                    let k = 0.3 * hour.moon * (1. - (r - 1.) / 1.6);
                    if k > 0.1 {
                        self.cells[i] = tone(SKY, SLATE, k, self.grain[i]);
                    }
                }
            }
        }
    }

    /// The cells of the sky around a place, and where each is for a disc of this size.
    fn disc(&self, cx: f32, cy: f32, size: f32, reach: f32) -> Vec<(usize, usize, f32, f32)> {
        let (wide, high) = ((size * reach) as i32, (size * reach * 0.5) as i32);
        (-high..=high)
            .flat_map(|dy| (-wide..=wide).map(move |dx| (dx, dy)))
            .filter_map(|(dx, dy)| {
                let (col, row) = (cx as i32 + dx, cy as i32 + dy);
                let (x, y) = (dx as f32 / size, dy as f32 * 2. / size);
                (col >= 0 && col < self.cols as i32 && row >= 0 && row < self.level as i32 && x.hypot(y) < reach).then_some((col as usize, row as usize, x, y))
            })
            .collect()
    }

    /// Small clouds high up that are made of a word.
    fn thoughts(&mut self, hour: &Hour) {
        for n in 0..3i64 {
            // Each drifts over the display, and then comes back with another word.
            let (wide, pace) = (self.cols as f32 + 60., 1.1 + 0.35 * n as f32);
            let way = self.clock * f64::from(pace) + f64::from(wide) * (0.3 * n as f64 + 0.1);
            let (round, x) = ((way / f64::from(wide)) as i64, (way % f64::from(wide)) as f32 - 30.);
            let word = THOUGHTS[((round * 5 + n * 3 + self.first) % 16) as usize].as_bytes();
            let y = self.level as f32 * (0.16 + 0.2 * n as f32 + 0.08 * hash(round, n));
            let long = 9. + 1.6 * word.len() as f32;
            for dy in -3i32..=2 {
                for dx in -(long as i32)..=long as i32 {
                    let (col, row) = (x as i32 + dx, y as i32 + dy);
                    if col < 0 || col >= self.cols as i32 || row < 0 || row >= self.level as i32 {
                        continue;
                    }
                    // A flat bottom, and bumps on top.
                    let bump = 0.55 + 0.45 * ((dx as f32 * 0.33 + n as f32 * 2.).sin() * (dx as f32 * 0.17 + 1.).cos()).abs();
                    let k = 1. - (dx as f32 / long).powi(2) - (dy as f32 / if dy < 0 { 3.6 * bump } else { 2.4 }).powi(2);
                    if k <= 0. {
                        continue;
                    }
                    let at = (dx + 64 * (word.len() as i32 + 1) + dy * 3).rem_euclid(word.len() as i32 + 1) as usize;
                    let char = word.get(at).copied().unwrap_or(b' ');
                    let hue = if hour.sun < 0.3 { SLATE } else if dy > 0 { VIOLET } else { ROSE };
                    let light = (0.35 + 0.65 * smooth(k * 2.)) * if dy < 0 { 1. } else { 0.75 };
                    self.cells[row as usize * self.cols + col as usize] = cell(char, hue + (light * 4.2).clamp(1., 4.) as u16);
                }
            }
        }
    }

    /// Now and then geese, far away.
    fn geese(&mut self, hour: &Hour) {
        let (n, t) = ((self.clock / 97.) as i64, (self.clock % 97.) as f32);
        if t > 46. {
            return;
        }
        let y = self.level as f32 * (0.4 + 0.3 * hash(n, 41)) + 1.5 * (t * 0.2).sin();
        for i in -4..=4i32 {
            let (x, y) = (self.cols as f32 * (1.05 - t / 40.) + i.abs() as f32 * 4. + i as f32 * 0.6, y + i as f32 * 0.9);
            let flap = (t * 7. + i as f32 * 1.7).sin();
            if x >= 1. && x < self.cols as f32 - 1. && y >= 0. && y < self.level as f32 {
                self.cells[y as usize * self.cols + x as usize] = cell(if flap > 0.3 { b'v' } else if flap > -0.4 { b'-' } else { b'^' }, if hour.sun > 0.4 { ROSE + 5 } else { SLATE + 3 });
            }
        }
    }

    /// How high the puffs are at a place of the tile.
    fn puff(&self, x: f32, z: f32) -> f32 {
        let (x, z) = (x + 65536., z + 65536.);
        let (i, j) = (x as usize, z as usize);
        let (f, g) = (x - i as f32, z - j as f32);
        let at = |a: usize, b: usize| self.tile[((j + b) & (TILE - 1)) * TILE + ((i + a) & (TILE - 1))];
        (at(0, 0) * (1. - f) + at(1, 0) * f) * (1. - g) + (at(0, 1) * (1. - f) + at(1, 1) * f) * g
    }

    /// How high the clouds are, `z` ahead of us and with `fly` behind us.
    fn height(&self, x: f32, z: f32, fly: f32) -> f32 {
        let (u, v) = (x / GAP, (z + fly) / GAP);
        let small = if z < 300. { 0.3 * self.puff(u * 4., v * 4.) * (1. - z / 300.) } else { 0. };
        let h = small + 0.72 * self.puff(u, v) + 0.85 * self.puff(u / 4. + 31., v / 4.) - 9.5;
        if h <= 0. {
            return h;
        }
        // The far ones are higher, and none comes into our way.
        let (h, most) = (h * (1. + 0.9 * smooth((z - 130.) / 400.)), most(z));
        most * (1. - (-h / most).exp())
    }

    /// The next mountains: their numbers, and where their tops are.
    fn peaks(&self, fly: f32) -> [(i64, V); 4] {
        std::array::from_fn(|ahead| {
            let i = (fly / PART).floor() + ahead as f32;
            let n = (i as i64).rem_euclid(PEAKS);
            let side = if n % 2 == 0 { -1. } else { 1. };
            (n, [side * (78. + 70. * hash(n, 11)), 36. + 20. * hash(n, 12), (i + 0.5) * PART - fly])
        })
    }

    /// The sea of clouds and the mountains in it.
    fn clouds(&mut self, hour: &Hour) {
        let fly = (self.clock * SPEED % ROUND) as f32;
        let flash = self.flash(hour);
        let lamp = self.flare() * (0.25 + 0.75 * hour.moon);
        let peaks = self.peaks(fly);
        // For each row, how far the last column looked there, and its light.
        let mut before = vec![(0f32, (0f32, 0f32)); self.rows];
        let all = self.sea.is_empty();
        self.sea.resize(self.cells.len(), (0, f32::MAX));
        for col in (0..self.cols).filter(|col| all || (*col as i64 / 2 + self.tick) % 2 == 0) {
            let side = self.ray(col, 0)[0];
            let (mut top, mut last) = (self.rows, self.steps[0]);
            for s in 0..self.steps.len() {
                let z = self.steps[s];
                let x = side * z;
                // What has to be reached to be seen over all before it.
                let need = EYE + (self.level as f32 - top as f32) * 2. / self.focal * z;
                let soft = if need < most(z) { self.height(x, z, fly).max(0.) } else { 0. };
                let hard = rock(&peaks, x, z);
                let y = soft.max(hard);
                let row = self.seen([x, y, z]).1.ceil().max(0.) as usize;
                if row < top {
                    for r in row..top {
                        // Between this step and the one before it.
                        let k = if top - row > 1 { (r - row) as f32 / (top - row) as f32 } else { 0. };
                        let z = z + (last - z) * k;
                        let p = [side * z, EYE + self.ray(col, r)[1] * z, z];
                        let i = r * self.cols + col;
                        let cell = if hard > soft { self.stone(p, &peaks, hour, self.grain[i]) } else {
                            // Two columns share their light if they look at the same cloud.
                            let b = &mut before[r];
                            if col % 2 == 0 || (b.0 - z).abs() > 0.04 * z {
                                *b = (z, self.lit(p, fly, hour));
                            }
                            self.vapour(p, soft, b.1, fly, hour, lamp, flash, self.grain[i])
                        };
                        self.sea[i] = (cell, z);
                    }
                    top = row;
                }
                last = z;
            }
            for row in 0..top {
                self.sea[row * self.cols + col].1 = f32::MAX;
            }
        }
        for (i, &(cell, z)) in self.sea.iter().enumerate() {
            self.far[i] = z;
            if z < f32::MAX {
                self.cells[i] = cell;
            }
        }
        // A light on some of the mountains, for whoever flies there.
        for (n, top) in peaks {
            let (x, y) = self.seen([top[0], top[1] + 1., top[2]]);
            if n % 2 == 0 && top[2] > 60. && x >= 0. && y >= 1. && x < self.cols as f32 && y < self.rows as f32 {
                let i = y as usize * self.cols + x as usize;
                if self.far[i] > top[2] - 20. {
                    self.cells[i] = if self.clock % 4. < 0.7 { cell(b'@', CLAY + 6) } else { cell(b'i', CLAY + 2) };
                }
            }
        }
    }

    /// How much the way from a place to the light is free.
    fn free(&self, p: V, fly: f32, hour: &Hour) -> f32 {
        let (dx, dz) = (hour.way[0], hour.way[2]);
        let long = dx.hypot(dz);
        [9f32, 30.].iter().fold(1f32, |k, s| {
            let over = self.height(p[0] + dx / long * s, p[2] + dz / long * s, fly) - p[1] - s * hour.rise;
            k.min(1. - over / (1.5 + s * 0.12))
        }).clamp(0., 1.)
    }

    /// The light of the sun or the moon on a cloud, and that of the sky.
    fn lit(&self, p: V, fly: f32, hour: &Hour) -> (f32, f32) {
        let (side, e) = (p[0] / p[2], 1.1 + p[2] * 0.012);
        let here = self.height(p[0], p[2], fly);
        let n = unit([here - self.height(p[0] + e, p[2], fly), e, here - self.height(p[0], p[2] + e, fly)]);
        let sees = dot(n, hour.way);
        let near = (-(side - hour.side).abs() * 2.2).exp();
        // Light goes through thin edges if it comes from behind them.
        let edge = (1. - (dot(n, unit([-side, (EYE - p[1]) / p[2], -1.]))).abs()).powi(3);
        let strong = 0.95 * hour.sun * (0.55 + 0.45 * near) + 0.56 * hour.moon;
        let lit = if sees > -0.25 { strong * ((sees + 0.25) / 1.1 + 0.3 * edge) * (0.12 + 0.88 * self.free(p, fly, hour)) } else { 0. };
        let sky = (0.09 + 0.13 * n[1]) * (0.55 + 0.6 * hour.sun);
        (lit, sky)
    }

    #[expect(clippy::too_many_arguments)]
    fn vapour(&self, p: V, high: f32, light: (f32, f32), fly: f32, hour: &Hour, lamp: f32, flash: (V, f32), own: f32) -> u16 {
        let side = p[0] / p[2];
        if high <= 0. {
            // A hole: the ground far below, with the lights of a town.
            let (a, b) = ((p[0] / 0.8).floor() as i64, ((p[2] + fly) / 1.9).floor() as i64);
            let town = smooth((noise(p[0] / 40., (p[2] + fly) / 40.) - 0.35) * 4.) * hour.moon;
            return if hash(a, b) < 0.2 * town { cell(if own < 0.5 { b'.' } else { b':' }, GOLD + 3 + u16::from(own > 0.8)) } else { tone(CLOUD, VIOLET, 0.1, own) };
        }
        let (lit, sky) = (light.0, light.1 * (0.45 + 0.55 * smooth(high / 14.)));
        // The balloon glows, and so does a storm far away.
        let to = [BALLOON[0] - p[0], BALLOON[1] + 6. - p[1], BALLOON[2] - p[2]];
        let fire = 0.32 * lamp * (-dot(to, to) / 700.).exp();
        let storm = flash.1 * (-((p[0] - flash.0[0]).powi(2) + (p[2] - flash.0[2]).powi(2)) / 5000.).exp();
        let haze = 1. - (-(p[2] - 60.).max(0.) / 330.).exp();
        let (air, glow) = self.air(hour, side, 0.02, own);
        let k = (lit + sky + fire + storm) * (1. - haze) + glow * 0.62 * haze;
        let warm = lit / (lit + sky + 0.01) + (own - 0.5) * 0.25;
        let hue = if storm > 0.25 { VIOLET } else if fire > lit.max(0.1) { CLAY } else if haze > 0.45 + own * 0.5 { air } else if hour.sun > 0.25 {
            match warm {
                w if w > 0.72 => if hour.high > 0.1 || (side - hour.side).abs() < 0.16 { GOLD } else { CLAY },
                w if w > 0.52 => CLAY,
                w if w > 0.3 => ROSE,
                _ => VIOLET,
            }
        } else if warm > 0.45 { SLATE } else { VIOLET };
        tone(CLOUD, hue, k, own)
    }

    fn stone(&self, p: V, peaks: &[(i64, V)], hour: &Hour, own: f32) -> u16 {
        let e = 1.2 + p[2] * 0.006;
        let n = unit([rock(peaks, p[0] - e, p[2]) - rock(peaks, p[0] + e, p[2]), 2. * e, rock(peaks, p[0], p[2] - e) - rock(peaks, p[0], p[2] + e)]);
        let snow = smooth((n[1] - 0.42) * 5. + (p[1] - 22.) / 30.);
        let light = 0.16 + (0.9 * hour.sun + 0.5 * hour.moon) * (dot(n, hour.way) + 0.15).max(0.);
        let haze = 1. - (-(p[2] - 60.).max(0.) / 800.).exp();
        let (air, glow) = self.air(hour, p[0] / p[2], 0.05, own);
        let k = light * (0.3 + 0.75 * snow) * (1. - haze) + glow * 0.7 * haze;
        tone(SOLID, if haze > 0.3 + own * 0.6 { air } else if snow < 0.4 { ROCK } else if light > 0.4 && hour.sun > 0.4 { ROSE } else { SLATE }, k, own)
    }

    /// Lightning inside a cloud far away: where, and how bright.
    fn flash(&self, hour: &Hour) -> (V, f32) {
        let (n, t) = ((self.clock / 19.) as i64, (self.clock % 19.) as f32);
        let k = if t < 1.3 && hash(n, 51) < 0.6 { (t * 17.).sin().abs() * (1.3 - t) * 0.75 } else { 0. };
        ([-260. + 440. * hash(n, 52), 0., 430. + 350. * hash(n, 53)], k * smooth((hour.moon - 0.5) * 3.))
    }

    /// How strong the fire of the balloon is.
    fn flare(&self) -> f32 {
        let t = (self.clock % 13.) as f32;
        0.35 + 0.65 * smooth(t * 2.5) * smooth((3.4 - t) * 1.6) + 0.05 * (t * 21.).sin()
    }

    /// The whale: where it is, and how much it looks up.
    fn swims(&self) -> Option<(V, f32)> {
        let t = self.turn().1 - WHALE.0;
        if !(0. ..WHALE.1).contains(&t) {
            return None;
        }
        // It comes up, swims along at the surface, and goes down again.
        let k = t / WHALE.1;
        let up = smooth(k * 5.) * smooth((1. - k) * 4.5);
        let pitch = 0.42 * (1. - smooth(k * 4.5)) - 0.5 * smooth(k * 4.5 - 3.3) + 0.05 * self.phase(0.5).sin();
        Some(([-92. + 104. * k, -16. + 38. * up + 1.2 * self.phase(0.5).cos(), 165.], pitch))
    }

    fn whale(&mut self, hour: &Hour) {
        const SIZE: f32 = 2.1;
        let Some((at, pitch)) = self.swims() else { return };
        let ((sin, cos), yaw) = (pitch.sin_cos(), 0.3f32);
        // Its own x is ahead. It swims to the right and a little towards us.
        let own = |d: V| {
            let d = turn(d, -yaw);
            [(d[0] * cos + d[1] * sin) / SIZE, (d[1] * cos - d[0] * sin) / SIZE, d[2] / SIZE]
        };
        let o = own([-at[0], EYE - at[1], -at[2]]);
        let beat = self.phase(1.1);
        let [left, right, high, low] = self.frame(at, 38., 24., 24.);
        for row in high..low {
            for col in left..right {
                let i = row * self.cols + col;
                let d = self.ray(col, row);
                if self.far[i] < at[2] - 34. {
                    continue;
                }
                let d = own(d);
                let Some((from, _)) = art::enter(Shape::Box, &[-18., 14.5, -7., 8., -9., 9.], o, d) else { continue };
                let Some((t, n)) = house::strike(o, d, (from, (at[2] + 34.).min(self.far[i])), beat) else { continue };
                let p = along(o, d, t);
                let (belly, eye, n) = (p[1] < -1.3 && p[0] > -7., (p[0] - 8.6).hypot(p[1] - 0.2), turn([n[0] * cos - n[1] * sin, n[0] * sin + n[1] * cos, n[2]], yaw));
                let k = 0.3 + 0.16 * n[1].max(0.) + 0.1 * (-n[2]).max(0.) + (0.7 * hour.sun + 0.45 * hour.moon) * (dot(n, hour.way) + 0.2).max(0.) + if belly { 0.3 } else { 0. };
                self.far[i] = t;
                self.cells[i] = if eye < 0.6 { cell(b' ', 0) } else { tone(SOLID, BLUE, if eye < 1.1 { 0.85 } else { k.min(0.78) }, self.grain[i]) };
            }
        }
        // Mist where it comes through, and its breath.
        let t = self.turn().1 - WHALE.0;
        for j in 0..70i64 {
            let (a, b, c) = (hash(j, 61), hash(j, 62), hash(j, 63));
            let life = (t * (0.16 + 0.1 * c) + b).fract();
            let p = [at[0] - 30. + 58. * a, 11. + 3.5 * b + 7. * life, at[2] - 14. - 6. * c];
            let (x, y) = self.seen(p);
            if life < 0.8 && t > 2. && t < WHALE.1 - 3. {
                self.dot(if life < 0.4 { b'o' } else { b'.' }, x, y, if hour.sun > 0.3 { ROSE } else { SLATE } + if life < 0.4 { 3 } else { 2 }, p[2]);
            }
        }
        let t = (t - 11.).rem_euclid(17.);
        if t < 2.8 && at[1] > 14. {
            for j in 0..44i64 {
                let (a, b) = (hash(j, 1) - 0.5, hash(j, 2));
                let up = (t * 13. - 3. * t * t) * (0.35 + 0.65 * b);
                let (x, y) = self.seen([at[0] + 16. + a * (2. + up * 0.8) - t * 1.5, at[1] + 10. + up, at[2] - 1.]);
                self.dot(if up > 8. { b'.' } else { b':' }, x, y, SLATE + if t > 2. { 4 } else { 6 }, at[2]);
            }
        }
    }

    /// Writes one character, if it's on the display and nothing closer is there.
    fn dot(&mut self, char: u8, x: f32, y: f32, color: u16, far: f32) {
        if x >= 0. && y >= 0. && x < self.cols as f32 && y < self.rows as f32 {
            let i = y as usize * self.cols + x as usize;
            if self.far[i] >= far {
                self.cells[i] = cell(char, color);
            }
        }
    }

    /// Draws solid things around a place, lit by the sun or the moon.
    fn things(&mut self, parts: &[Thing], at: V, yaw: f32, size: f32, reach: [f32; 3], hour: &Hour, more: f32) {
        let [left, right, high, low] = self.frame(at, reach[0] * size, reach[1] * size, reach[2] * size);
        let o = turn([-at[0] / size, (EYE - at[1]) / size, -at[2] / size], -yaw);
        for row in high..low {
            for col in left..right {
                let d = self.ray(col, row);
                let Some((t, n, part)) = meet(parts.iter(), o, turn(d.map(|c| c / size), -yaw)) else { continue };
                let i = row * self.cols + col;
                if self.far[i] < t {
                    continue;
                }
                self.far[i] = t;
                let n = turn(n, yaw);
                let k = 0.34 + 0.2 * n[1].max(0.) + 0.22 * (-n[2]).max(0.) + (0.5 * hour.sun + 0.25 * hour.moon) * dot(n, hour.way).max(0.) + more * (0.4 + 0.6 * n[1].max(0.));
                let p = along(o, turn(d.map(|c| c / size), -yaw), t);
                // Willow, woven.
                let weave = if part.4 == 1 { 0.62 + 0.38 * f32::from((((p[0] + p[2]) * 1.9).floor() as i32 + (p[1] * 2.1).floor() as i32) & 1 == 0) } else { 1. };
                self.cells[i] = if part.2 == 0 { cell(b' ', 0) } else { tone(SOLID, part.2, (k * part.3 * weave).max(0.24), self.grain[i]) };
            }
        }
    }

    /// A small plane that pulls a banner.
    fn plane(&mut self, hour: &Hour) {
        let (n, t) = self.turn();
        let t = (t - BANNER.0) / BANNER.1;
        if !(0. ..1.).contains(&t) {
            return;
        }
        let text = BANNERS[((n * 7 + self.first) % BANNERS.len() as i64) as usize].as_bytes();
        // It comes from the right, and is gone when the end of the banner is.
        let (far, half) = (120., self.cols as f32 * 0.5 / self.focal * 120.);
        let long = (text.len() as f32 + 22.) / self.focal * far;
        let at = [half + 6. - (2. * half + long + 12.) * t, 37. + 1.3 * (t * 19.).sin(), far];
        let prop = self.tick as f32 * 1.3;
        let parts = [
            (Shape::Ball, [-5., 5., -1.1, 1.1, -1.1, 1.1], CLAY, 1.1, 0),
            (Shape::Box, [-2.2, 0.2, 0.5, 0.9, -7., 7.], GOLD, 1.1, 0),
            (Shape::Box, [3.6, 5.2, 0., 2.6, -0.2, 0.2], GOLD, 1., 0),
            (Shape::Box, [3.8, 5., 0.1, 0.4, -2.2, 2.2], GOLD, 1., 0),
            (Shape::Box, [-5.5, -5.2, -1.9 * prop.sin().abs(), 1.9 * prop.sin().abs(), -0.3, 0.3], SLATE, 1.2, 0),
            (Shape::Ball, [-0.6, 1.2, 0.6, 2.2, -0.7, 0.7], CLAY, 1.3, 0),
        ];
        self.things(&parts, at, 0.25, 0.9, [8., 5., 5.], hour, 0.12);
        let (x, y) = self.seen([at[0] + 4.6, at[1], far]);
        for i in 0..text.len() as i32 + 12 {
            let (col, row) = (x as i32 + i, y as i32);
            if i < 7 {
                put(&mut self.cells, self.cols, b"-", col, row, SLATE + 3);
                continue;
            }
            let char = match i - 8 {
                -1 => b'[',
                0 | 1 => b' ',
                j if (j - 2) < text.len() as i32 => text[(j - 2) as usize],
                j if (j - 2) < text.len() as i32 + 1 => b' ',
                _ => b']',
            };
            // put() leaves out spaces, but the cloth is not to be seen through.
            if col >= 0 && col < self.cols as i32 {
                for dy in -1..=1 {
                    if let Some(c) = self.cells.get_mut(((row + dy) * self.cols as i32 + col) as usize) {
                        *c = cell(if dy == 0 { char } else { b' ' }, if char == b'[' || char == b']' { CLAY + 4 } else { GOLD + 6 });
                    }
                }
            }
        }
    }

    /// Where the balloon is. It hangs in the wind and turns slowly.
    fn hangs(&self) -> V {
        [BALLOON[0] + 1.1 * self.phase(0.11).sin(), BALLOON[1] + 0.9 * self.phase(0.17).sin() + 0.3 * self.phase(0.43).sin(), BALLOON[2]]
    }

    fn balloon(&mut self, hour: &Hour) {
        let at = self.hangs();
        let (flare, spin) = (self.flare(), self.phase(0.045));
        // How wide the envelope is at a height.
        let wide = |y: f32| {
            let v = y - MIDDLE;
            if v > 0. { WIDE * (1. - (v / WIDE).min(1.).powi(2)).sqrt() } else { WIDE - (WIDE - 1.9) * (v / (MOUTH - MIDDLE)).powf(1.9) }
        };
        let [left, right, high, low] = self.frame([at[0], at[1] + MIDDLE, at[2]], WIDE + 1., WIDE + 1., MIDDLE - MOUTH + 1.);
        for row in high..low {
            for col in left..right {
                let i = row * self.cols + col;
                let (o, d) = ([-at[0], EYE - at[1], -at[2]], self.ray(col, row));
                // It's as wide as at the height where we meet it, which a second look finds.
                let (a, b) = (d[0] * d[0] + 1., o[0] * d[0] + o[2]);
                let mut t = at[2] - WIDE * 0.7;
                let mut hit = None;
                for _ in 0..3 {
                    let y = o[1] + d[1] * t;
                    let r = if (MOUTH..MIDDLE + WIDE).contains(&y) { wide(y) } else { 0. };
                    let root = b * b - a * (o[0] * o[0] + o[2] * o[2] - r * r);
                    hit = (root > 0. && r > 0.).then(|| (-b - root.max(0.).sqrt()) / a);
                    t = hit.unwrap_or(at[2]);
                }
                let hit = hit.map(|t| along(o, d, t)).filter(|p| (MOUTH..MIDDLE + WIDE).contains(&p[1]));
                let Some(p) = hit else { continue };
                if self.far[i] < t {
                    continue;
                }
                self.far[i] = t;
                let round = p[0].atan2(-p[2]);
                let slope = (wide(p[1] - 0.2) - wide(p[1] + 0.2)) / 0.4;
                let n = unit([round.sin(), slope, -round.cos()]);
                // Twelve strips, each a little round, and the spark on two sides.
                let strip = ((round + spin) / TAU * 12.).rem_euclid(1.);
                let seam = (strip - 0.5).abs() * 2.;
                let front = (round + spin + PI / 2.).rem_euclid(PI) - PI / 2.;
                let painted = spark(front * wide(p[1]) / 6., (MIDDLE + 0.6 - p[1]) / 6., 0.2, 1.).0 < 0.03;
                let up = (p[1] - MOUTH) / (MIDDLE + WIDE - MOUTH);
                let hue = if painted || up > 0.94 { GOLD } else { CLAY };
                let light = 0.27 + 0.16 * n[1].max(0.) + 0.16 * (-n[2]).max(0.) + (0.75 * hour.sun + 0.3 * hour.moon) * (dot(n, hour.way) * 0.8 + 0.2).max(0.);
                // The fire shines through the cloth.
                let through = flare * (0.2 + 0.55 * (-up * 2.6).exp()) * (0.5 + 0.5 * hour.moon) * (0.6 + 0.4 * (-n[2]).max(0.));
                let k = (light + through) * (1. - 0.38 * seam.powi(6)) * if painted { 1.35 } else if up < 0.07 { 0.6 } else { 0.92 };
                self.cells[i] = tone(SOLID, hue, k.min(0.98), self.grain[i]);
            }
        }
        // The ropes.
        for (a, b) in [(-3., -1.7), (3., 1.7), (-1.9, -0.9), (1.9, 0.9)] {
            let (from, to) = (self.seen([at[0] + a, at[1] + 3., at[2] - 2.]), self.seen([at[0] + b, at[1] + MOUTH, at[2] - 1.5]));
            for row in to.1 as i32..=from.1 as i32 {
                let k = (row as f32 - to.1) / (from.1 - to.1);
                self.dot(if a < -2. { b'/' } else if a > 2. { b'\\' } else { b'|' }, to.0 + (from.0 - to.0) * k, row as f32, GOLD + 3, at[2] - 3.);
            }
        }
        // The fire under the envelope.
        let (x, y) = self.seen([at[0], at[1] + MOUTH - 0.2, at[2]]);
        for (dx, dy, k) in [(0, 0, 0.3), (-1, 0, 0.5), (1, 0, 0.5), (0, -1, 0.5), (0, -2, 0.75), (-1, -1, 0.85), (1, -1, 0.85)] {
            if flare + 0.25 * hash(self.tick, i64::from(dx + 5 * dy)) > k {
                self.dot(if dy == 0 { b'W' } else { b'A' }, x + dx as f32, y + dy as f32, if k < 0.6 { GOLD + 6 } else { CLAY + 5 }, 0.);
            }
        }
        self.rider(at, hour, flare);
    }

    /// Clawd in its basket.
    fn rider(&mut self, at: V, hour: &Hour, flare: f32) {
        // It looks at the whale or at the plane if there is one, and else around.
        let (n, t) = self.turn();
        let look = |n: i64, t: f32| if (WHALE.0 + 4. ..WHALE.0 + WHALE.1).contains(&t) { 0.75 } else if (BANNER.0 + 6. ..BANNER.0 + BANNER.1).contains(&t) { 0.95 - 1.6 * ((BANNER.0 + 18. - t) / 12.).clamp(0., 1.) } else { [0.3, -0.55, 0.65, -0.1, 0.9][(hash(n * 31 + (t / 9.) as i64, 9) * 5.) as usize] };
        let (mut yaw, mut sum) = (0., 0.);
        for back in 0..8 {
            let t = t - back as f32 * 0.16;
            yaw += if t < 0. { look(n - 1, t + TURN as f32) } else { look(n, t) };
            sum += 1.;
        }
        let talks = self.says().is_some_and(|s| !s.0);
        let wave = if talks { 0.5 + 0.5 * self.phase(7.).sin() } else { 0. };
        let mut parts = art::crab(CLAY, (0.2, 0.2 + wave), None, self.clock % 5.1 < 0.2);
        parts.push((Shape::Box, [-3.7, 3.7, 1.6, 2.6, -2.15, 2.15], BLUE, 1.15, 0));
        parts.push((Shape::Box, [3.5, 5.6 + 0.5 * self.phase(2.3).sin(), 1.6, 2.5, 0.6, 1.], BLUE, 1., 0));
        self.things(&parts, [at[0], at[1] + 1.9, at[2]], yaw / sum, 0.74, [7., 9., 2.], hour, 0.3 * flare);
        let swing = 0.25 * self.phase(0.43).cos();
        let basket = [
            (Shape::Box, [-3.4, 3.4, 0., 2.5, -2.4, -2.1], GOLD, 0.95, 1),
            (Shape::Box, [-3.4, -3.1, 0., 2.5, -2.4, 2.4], GOLD, 0.95, 1),
            (Shape::Box, [3.1, 3.4, 0., 2.5, -2.4, 2.4], GOLD, 0.95, 1),
            (Shape::Box, [-3.7, 3.7, 2.5, 3., -2.7, -2.1], GOLD, 1.35, 0),
            (Shape::Box, [-3.5, 3.5, 0., 0.3, -2.4, 2.4], GOLD, 0.7, 0),
            // Bags with sand, and a lantern.
            (Shape::Ball, [-3. + swing, -1.6 + swing, 0.5, 2.1, -3.4, -2.3], ROCK, 1.25, 0),
            (Shape::Ball, [1.5 + swing, 2.9 + swing, 0.7, 2.3, -3.4, -2.3], ROCK, 1.25, 0),
        ];
        self.things(&basket, at, 0.12 * self.phase(0.09).sin(), 1., [5., 4., 2.], hour, 0.2 * flare);
        let (x, y) = self.seen([at[0] - 4.1 + swing, at[1] + 1.2, at[2] - 2.]);
        for dy in -3..=3i32 {
            for dx in -7..=7i32 {
                let near = glow((dx * dx + 4 * dy * dy) as f32, 5.);
                if dy == 0 && dx.abs() < 2 || dy == -1 && dx == 0 {
                    self.dot(if dx == 0 { b'@' } else if dx < 0 { b'(' } else { b')' }, x + dx as f32, y + dy as f32, if dy == 0 && dx == 0 { GOLD + 6 } else { CLAY + 5 }, 0.);
                } else if hash(i64::from(dx), i64::from(dy) + 70) < 0.7 * near * (0.3 + 0.7 * hour.moon) {
                    self.dot(b'.', x + dx as f32, y + dy as f32, CLAY + 4, at[2] + 4.);
                }
            }
        }
    }

    /// If it's the whale who talks, what is said, and for how long already.
    fn says(&self) -> Option<(bool, &'static str, f32)> {
        let (n, t) = self.turn();
        let alone = |k: i64| LINES_ALONE[((2 * n + k) * 5 + self.first).rem_euclid(LINES_ALONE.len() as i64) as usize];
        let talk = t - WHALE.0 - 13.;
        if (5. ..5. + LINE).contains(&t) {
            return Some((false, alone(0), t - 5.));
        }
        if (128. ..128. + LINE).contains(&t) {
            return Some((false, alone(1), t - 128.));
        }
        let i = (talk / (LINE + 0.6)).floor();
        let text = TALKS[((n * 4 + self.first) % TALKS.len() as i64) as usize].get(i as usize).filter(|_| talk >= 0.)?;
        let t = talk - i * (LINE + 0.6);
        (t < LINE).then_some((i != 1., text, t))
    }

    fn talk(&mut self) {
        let Some((whale, text, t)) = self.says() else { return };
        let n = ((t * 22.) as usize).min(text.len());
        if n == 0 {
            return;
        }
        let (x, y, color) = if whale {
            let Some((at, _)) = self.swims() else { return };
            let (x, y) = self.seen([at[0] + 6., at[1] + 16., at[2]]);
            (x as i32 - text.len() as i32 / 2, y as i32, BLUE + 5)
        } else {
            let at = self.hangs();
            let (x, y) = self.seen([at[0] - 5.2, at[1] + 4.4, at[2]]);
            (x as i32 - text.len() as i32 - 1, y as i32, GOLD + 6)
        };
        say(&mut self.cells, self.cols, text, n, x, y, color);
    }
}

/// No cloud is higher than this.
fn most(z: f32) -> f32 {
    15. + (z - 34.) * 0.14
}

/// How high the mountains are at a place.
fn rock(peaks: &[(i64, V)], x: f32, z: f32) -> f32 {
    let Some((_, top)) = peaks.iter().find(|(_, top)| (x - top[0]).powi(2) + (z - top[2]).powi(2) < 74. * 74.) else { return -9. };
    let (dx, dz) = (x - top[0], z - top[2]);
    let d = dx.hypot(dz) / 74.;
    let ridge = 1. - (2. * noise(dx / 17. + top[0], dz / 17.) - 1.).abs();
    top[1] * (1. - d).powf(1.25) * (1. - 0.45 * smooth(d * 5.) * ridge) + 2.5 * noise(dx / 4., dz / 4.) * d
}

/// The character and colour for so much light.
fn tone(chars: &[u8; 10], hue: u16, k: f32, own: f32) -> u16 {
    let level = k * 9.4 + (own - 0.5) * 0.8;
    if level < 1. {
        return cell(b' ', 0);
    }
    cell(chars[level.min(9.) as usize], hue + (k * 6.9 + (own - 0.5) * 0.4).clamp(0., 6.) as u16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_flight_stays_in_range() {
        for (w, h) in [(1920, 1080), (1366, 768), (100, 100), (3840, 2160)] {
            let mut art = Art::new(w, h, 48, 42);
            let (mut day, mut night, mut whale, mut words) = (false, false, false, std::collections::HashSet::new());
            for i in 0..if w == 1366 { 2_600 } else { 260 } {
                art.step(0.25);
                assert!(art.cells.iter().all(|&c| (32..127).contains(&(c & 127)) && usize::from(c >> 7) < COLORS.len()), "{i}");
                let hour = art.hour();
                (day, night, whale) = (day || hour.sun > 0.99, night || hour.moon > 0.99, whale || art.swims().is_some());
                words.extend(art.says().map(|s| s.1));
            }
            assert!(w != 1366 || day && night && whale && words.len() > 15, "{day} {night} {whale} {}", words.len());
        }
    }

    #[test]
    fn lines_are_short() {
        assert!(LINES_ALONE.iter().chain(TALKS.iter().flatten()).chain(&BANNERS).all(|t| t.is_ascii() && t.len() <= 50));
    }
}
