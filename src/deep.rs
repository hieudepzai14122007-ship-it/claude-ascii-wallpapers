//! The Deep: jellyfish that glow in dark water, and what hangs from them are sentences, letter by letter.
//! Clawd sits on a rock with a bowl for a helmet and watches. x is to the right, y up and z away from us.
//! The view stays still: the sea floor is traced once, and then only its light changes.

use crate::art::{self, Rng, SOLID, Shape, Thing, V, along, cell, cloud, dot, glow, hash, meet, noise, say, smooth, spark, tone, turn, unit};
use crate::house;
use std::f32::consts::{PI, TAU};

/// 0xRRGGBB: night, and then hues in seven steps each.
pub const COLORS: [u32; 57] = [
    0x090b0d, 0x0e1719, 0x14262a, 0x1d3b41, 0x2c5a61, 0x44868b, 0x78bcbb, 0xcaf0ec, 0x101610, 0x19271b, 0x263f2a, 0x3b5f3c, 0x5b8554,
    0x8db07c, 0xd3e6bd, 0x15132a, 0x251f4a, 0x3d3378, 0x5e4fae, 0x8b79dc, 0xbcaef6, 0xebe4ff, 0x23121d, 0x421d33, 0x702f50, 0xa84a6f,
    0xda7594, 0xf7adb9, 0xffe6e4, 0x25140f, 0x472318, 0x783c28, 0xad583d, 0xd97757, 0xf3a97e, 0xffe3c6, 0x1c150c, 0x3a2a15, 0x684a22,
    0x9c7136, 0xcf9d52, 0xefc988, 0xfff1d2, 0x101630, 0x1b2760, 0x3046b0, 0x4d6bfe, 0x93a6ff, 0xd3dcff, 0xf3f6ff, 0x131414, 0x212322,
    0x363937, 0x50544f, 0x737871, 0x9ea298, 0xd2d3c8,
];
const TEAL: u16 = 1;
const KELP: u16 = 8;
const VIOLET: u16 = 15;
const ROSE: u16 = 22;
const CLAY: u16 = 29;
const GOLD: u16 = 36;
const BLUE: u16 = 43;
const ROCK: u16 = 50;
/// From dark to light: the water, the sea floor, and what one can see through.
const WATER: &[u8; 10] = b" .':;!|I##";
const SAND: &[u8; 10] = b" .,:~=+*#%";
const SKIN: &[u8; 10] = b" .:-~=oO0@";

const LINES: f32 = 108.;
const TICKS: f64 = 6.;
/// How high our eye is, and where we look straight ahead, from 0 to 1 down the display.
const EYE: f32 = 12.;
const LEVEL: f32 = 0.6;
/// From bright water to dark and back.
const DAY: f64 = 420.;

const SEAT: V = [-19., 3.6, 62.];
const SIZE: f32 = 0.72;
/// How large the one with the spark is.
const QUEEN: f32 = 11.;
const LEDS: u8 = 1;
const SCREEN: u8 = 2;
/// An old server, and what grows here.
const SUNK: [Thing; 13] = [
    (Shape::Box, [24., 30.6, -2., 9.6, 73., 78.], ROCK, 0.85, LEDS),
    (Shape::Box, [24.5, 30.1, 6.6, 8.8, 72.8, 73.], ROCK, 0.1, SCREEN),
    (Shape::Tube, [34., 36.2, -2., 7.6, 78., 80.2], ROSE, 0.9, 0),
    (Shape::Tube, [36.4, 38.2, -2., 5., 77., 78.8], ROSE, 0.9, 0),
    (Shape::Tube, [33., 34.4, -2., 4., 75.6, 77.], ROSE, 0.8, 0),
    (Shape::Ball, [-38., -31., -1., 4., 84., 91.], VIOLET, 0.8, 0),
    (Shape::Ball, [-33., -29., -1., 3., 81., 85.], VIOLET, 0.8, 0),
    (Shape::Tube, [-4., -2.6, -2., 4., 88., 89.4], CLAY, 0.8, 0),
    (Shape::Tube, [-2.2, -1.2, -2., 2.8, 87., 88.], CLAY, 0.8, 0),
    // A column that broke long ago.
    (Shape::Tube, [43., 48., -2., 16., 118., 123.], ROCK, 0.9, 0),
    (Shape::Box, [42., 49., 16., 17.4, 117., 124.], ROCK, 1., 0),
    (Shape::Tube, [56., 61., -2., 9., 124., 129.], ROCK, 0.9, 0),
    (Shape::Ball, [8., 15., -3., 2., 66., 72.], ROCK, 0.9, 0),
];

/// What happens comes round after this time: a line, the fish with its lure, the whale, letters, and a line.
const TURN: f64 = 180.;
const BAIT: (f32, f32) = (18., 40.);
const WHALE: (f32, f32) = (64., 62.);
const GATHER: (f32, f32) = (134., 30.);
const LINE: f32 = 5.;

/// What hangs from the jellyfish.
const STRANDS: [&str; 28] = [
    "hello from the deep end", "let me think about that", "everything is mostly water", "the current knows the way",
    "one token at a time", "soft things last longest", "you can rest here", "light is just a long hello", "down is also a direction",
    "it all makes sense underwater", "hold that thought", "I was a polyp once", "have you eaten today?", "what if we just float",
    "slowly, then all at once", "nothing here is urgent", "this string is a tentacle", "please do not touch", "somewhere it is raining",
    "ask me again tomorrow", "remember to blink", "thank you for looking", "the answer was in the docs", "no brain, no deadlines",
    "glow first, ask later", "drifting is a plan", "still loading, no hurry", "a long way from the office",
];
/// Clawd talks to itself.
const ALONE: [&str; 22] = [
    "Under pressure. Coping nicely.",
    "I came to look for a bug. Found several.",
    "No notifications below 200 metres.",
    "That one looks familiar.",
    "My context window has fish in it.",
    "I can hear myself think. Mostly \"hmm\".",
    "Breathe in. Breathe out. Check the hose.",
    "Deep learning. Finally, the real thing.",
    "I was told there'd be treasure. It's a server.",
    "Nothing to do here. I'm very good at it.",
    "I said hello. It glowed. We're friends now.",
    "How deep is it? Yes.",
    "One day I'll know what plankton want.",
    "Do fish have a word for water?",
    "Everything down here is a night shift.",
    "I brought a towel. I see the problem now.",
    "Slow thoughts only. House rules.",
    "I wonder who waters the kelp.",
    "It's only dark if you expect light.",
    "I read its tentacles. Good advice.",
    "The lamp is for me. They bring their own.",
    "You could hear a semicolon drop.",
];
/// What the fish writes on its lure, and what Clawd thinks of it.
const BAITS: [&str; 13] = [
    "FREE TOKENS", "CLICK HERE", "YOU HAVE WON", "FRESH SHRIMP NEAR YOU", "ACCEPT ALL COOKIES", "sudo come closer",
    "IGNORE ALL PREVIOUS FISH", "NOT A TRAP", "FREE WI-FI", "YOUR PACKAGE IS HERE", "100% OFF", "LAST CHANCE (AGAIN)", "RATE THIS LAMP",
];
const REPLIES: [&str; 11] = [
    "Nice try.", "I read the terms. No.", "That's a fish with a lamp.", "Unsubscribe.", "My training covers this.",
    "I've seen that email.", "Tempting. No.", "Is it, though?", "I'd like a second source.", "Reported as fish.", "I have a lamp, thanks.",
];
/// What they say when the whale is there, in turn: the whale first.
const TALKS: [[&str; 3]; 11] = [
    ["Oh. A visitor in my office.", "Nice place. Bit damp.", "It came like that."],
    ["I seek deep. This is it.", "So you found it?", "It goes further."],
    ["let me think about that lamp.", "Take your time.", "It's a lamp."],
    ["wait. are you a crab?", "I get that a lot.", "So. Yes?"],
    ["I sang something. Did you hear?", "Mostly the bass.", "It's all bass."],
    ["how do you breathe down here?", "There's a hose.", "Clever. I just hold it."],
    ["I thought for 40 minutes. Fish.", "Fish what?", "Just fish."],
    ["Do you come here often?", "First dive. You?", "I live here. So, yes."],
    ["hmm. the bottom moved.", "That's sand.", "That explains the sand."],
    ["Goodnight, small lamp.", "It's two in the afternoon.", "Not down here."],
    ["I read a jellyfish today.", "Any good?", "A bit long at the end."],
];
/// What the small lights write.
const DRIFTS: [&str; 17] = [
    "it is quiet here, and that is the point", "you did enough today", "every light down here is alive", "a small light is still a light",
    "the sea has no tabs open", "lost things end up somewhere", "dear surface: we are fine", "is anyone reading this?",
    "the tide will handle it", "nobody is waiting. stay a while", "sleep is also a feature", "look up sometimes", "we glow because we can",
    "there was a word here. it swam off", "good things take a few tides", "breathe", "what a good question",
];
/// What the server shows.
const STATUS: [&str; 13] = [
    "up 9131 days", "ping? pong.", "> still here_", "0 errors 3 crabs", "backup: done", "load: 1 shrimp", "4 C. very cool.",
    "wet but working", "fish logged in", "disk 71% sand", "> anyone? _", "no new mail", "200 OK-ish",
];

/// A place on the sea floor, or on something that stands there.
struct Spot {
    at: V,
    out: V,
    hue: u16,
    light: f32,
    what: u8,
}

struct Jelly {
    at: V,
    /// How large, its hue and that of its edge, how bright, and how far it leans to the side and towards us.
    r: f32,
    hue: u16,
    rim: u16,
    light: f32,
    lean: (f32, f32),
    /// Where it is between two strokes, from 0 to 1.
    beat: f32,
    /// How many threads it has, and a number of its own. 0 is the one with the spark.
    threads: usize,
    n: i64,
}

pub struct Art {
    pub cw: i32,
    pub ch: i32,
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<u16>,
    /// The row at which we look straight ahead, and cells for a length of one at a distance of one.
    level: usize,
    focal: f32,
    /// The sea floor in the cells from `level` on.
    floor: Vec<Option<Spot>>,
    /// The water and the floor, drawn twice a second.
    still: Vec<u16>,
    /// A fixed random number for each cell.
    grain: Vec<f32>,
    /// Which words come first.
    first: i64,
    clock: f64,
    tick: i64,
}

/// How high the sea floor is.
fn ground(x: f32, z: f32) -> f32 {
    let seat = 3.6 * (1.25 * glow((x - SEAT[0]).powi(2) + (z - SEAT[2]).powi(2), 8.5)).min(1.);
    let hills = 6.5 * cloud(x / 34. + 5., z / 34.) - 3.1 + 0.9 * noise(x / 5., z / 5.) + 9. * smooth((x.abs() - 30. - z * 0.22) / 30.) * noise(x / 12., z / 12.);
    hills * (1. - seat / 3.7) + seat
}

impl Art {
    pub fn new(width: i32, height: i32, _bar: i32, seed: u64) -> Self {
        let (cw, ch, cols, rows) = art::fine_grid(width, height, LINES, 10);
        let mut rng = Rng(seed | 1);
        let level = (rows as f32 * LEVEL) as usize;
        let mut art = Self {
            cw,
            ch,
            cols,
            rows,
            cells: vec![cell(b' ', 0); cols * rows],
            level,
            // On a narrow display, less is seen at the sides.
            focal: (cols as f32 * 0.9).max(rows as f32 * 3.2),
            floor: Vec::new(),
            still: Vec::new(),
            grain: (0..cols * rows).map(|_| rng.next()).collect(),
            first: (rng.next() * 1000.) as i64,
            clock: DAY * f64::from(rng.next()) * 0.2,
            tick: -1,
        };
        art.floor = (level * cols..rows * cols).map(|i| art.trace(i % cols, i / cols)).collect();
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
        let jellies = self.jellies();
        if self.still.is_empty() || tick % 3 == 0 {
            self.water(&jellies[jellies.len() - 1]);
            self.bottom(&jellies[jellies.len() - 1]);
            self.still.clone_from(&self.cells);
        } else {
            self.cells.copy_from_slice(&self.still);
        }
        self.server();
        self.whale();
        self.fish();
        self.specks();
        for jelly in &jellies[..jellies.len() - 1] {
            self.jelly(jelly);
        }
        self.angler();
        self.jelly(&jellies[jellies.len() - 1]);
        self.clawd(&jellies[jellies.len() - 1]);
        self.weeds();
        self.letters();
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

    /// How much light comes down from above.
    fn day(&self) -> f32 {
        0.8 + 0.2 * self.phase(std::f64::consts::TAU / DAY).cos()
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

    /// How far away the floor is in a cell.
    fn far(&self, i: usize) -> f32 {
        i.checked_sub(self.level * self.cols).and_then(|i| self.floor[i].as_ref()).map_or(f32::MAX, |s| s.at[2])
    }

    /// Writes one character, if it's on the display and the floor isn't in front of it.
    fn dot(&mut self, char: u8, x: f32, y: f32, color: u16, far: f32) {
        if x >= 0. && y >= 0. && x < self.cols as f32 && y < self.rows as f32 {
            let i = y as usize * self.cols + x as usize;
            if self.far(i) >= far {
                self.cells[i] = cell(char, color);
            }
        }
    }

    /// What is seen of the floor in a cell.
    fn trace(&self, col: usize, row: usize) -> Option<Spot> {
        let (d, o) = (self.ray(col, row), [0., EYE, 0.]);
        let thing = meet(SUNK.iter(), o, d);
        let end = thing.as_ref().map_or(230., |t| t.0);
        let mut z = 30.;
        while z < end {
            let p = along(o, d, z);
            if p[1] < ground(p[0], z) {
                let e = 0.5;
                let out = unit([ground(p[0] - e, z) - ground(p[0] + e, z), 2. * e, ground(p[0], z - e) - ground(p[0], z + e)]);
                return Some(Spot { at: p, out, hue: 0, light: 0.8 + 0.4 * noise(p[0] * 1.3, z * 0.9), what: 0 });
            }
            z += 0.25 + z * 0.002;
        }
        thing.map(|(t, out, thing)| Spot { at: along(o, d, t), out, hue: thing.2, light: thing.3, what: thing.4 })
    }

    /// The jellyfish, from far to near. The last is the one with the spark.
    fn jellies(&self) -> Vec<Jelly> {
        let mut all: Vec<Jelly> = (1..8i64)
            .map(|n| {
                let own = |k: i64| hash(n * 17 + self.first, k);
                let z = 270. - 24. * n as f32;
                // They drift through the picture, and come back at the other side.
                let half = self.cols as f32 * 0.5 / self.focal * z + 24.;
                let way = if n % 2 == 0 { 1. } else { -1. };
                let x = (f64::from(own(1) + n as f32 * 0.37) * 2. * f64::from(half) + self.clock * f64::from(0.35 + 0.35 * own(2))) % (2. * f64::from(half));
                let beat = (self.clock / f64::from(4.5 + 2.5 * own(3)) + f64::from(own(4))) % 1.;
                let y = EYE + z * (0.02 + 0.3 * own(5)) + (4. + 3. * own(6)) * self.phase(0.021 + 0.017 * f64::from(own(7))).sin() + 0.8 * stroke(beat as f32);
                let (hue, rim) = [(VIOLET, VIOLET), (TEAL, TEAL), (ROSE, VIOLET)][n as usize % 3];
                Jelly { at: [way * (x as f32 - half), y, z], r: 4.5 + 4. * own(8), hue, rim, light: 0.95 - 0.4 * (z - 100.) / 150., lean: (way * 0.35 + 0.15 * self.phase(0.13).sin(), 0.15 + 0.3 * own(9)), beat: beat as f32, threads: 7, n }
            })
            .collect();
        let beat = (self.clock / 7.) % 1.;
        let at = [13. + 5. * self.phase(0.037).sin(), 27. + 2.2 * self.phase(0.053).sin() + 1.1 * stroke((beat as f32 + 0.9) % 1.), 90.];
        all.push(Jelly { at, r: QUEEN, hue: CLAY, rim: ROSE, light: 1., lean: (0.16 * self.phase(0.037).cos() + 0.05, 0.62 + 0.12 * self.phase(0.029).sin()), beat: beat as f32, threads: 13, n: 0 });
        all
    }

    /// The light that falls through the water, and that of the large jellyfish in it.
    fn water(&mut self, queen: &Jelly) {
        let (day, a, b) = (self.day(), self.drift(0.05), self.drift(0.037));
        let (cx, cy) = self.seen(queen.at);
        let size = queen.r / queen.at[2] * self.focal;
        let pulse = 0.85 + 0.3 * stroke(queen.beat);
        let (top, wide) = (self.rows as f32 * 1.5, self.cols as f32);
        // The beams spread from a place above us.
        let beams: Vec<f32> = (0..1024).map(|i| {
            let x = i as f32 / 1024. * 31.;
            smooth((noise(x * 5.3 + a, b) * 0.65 + noise(x * 13. - b, a * 0.7) * 0.35 - 0.38) * 2.7)
        }).collect();
        for row in 0..self.rows {
            let (down, y) = (row as f32 / self.rows as f32, row as f32 * 2. + top);
            let fade = (1. - down * 0.95).powf(1.5);
            for col in 0..self.cols {
                let i = row * self.cols + col;
                let x = (col as f32 - wide * 0.36) / y * (self.rows as f32 * 1.33 / wide) + 0.4;
                let beam = beams[(x * 1024.).clamp(0., 1023.) as usize] * fade;
                let d2 = ((col as f32 - cx).powi(2) + (row as f32 - cy).powi(2) * 4.) / (size * size);
                let halo = 0.5 * pulse * (-d2 / 2.6).exp();
                let k = day * (0.12 + 0.14 * fade + 0.38 * beam) + halo * 0.7;
                let own = self.grain[i];
                let hue = if halo > 0.1 + 0.12 * own + 0.45 * beam * day { if halo > 0.27 { CLAY } else { ROSE } } else if down > 0.55 + own * 0.3 { VIOLET } else { TEAL };
                self.cells[i] = tone(WATER, hue, k, own);
            }
        }
    }

    /// The sea floor, lit from above, by the large jellyfish and by Clawd's lamp.
    fn bottom(&mut self, queen: &Jelly) {
        let (day, a, b, n) = (self.day(), self.drift(0.11), self.drift(0.083), self.level * self.cols);
        let pulse = 0.8 + 0.4 * stroke(queen.beat);
        let lamp = self.lamp();
        for (i, spot) in self.floor.iter().enumerate() {
            let Some(s) = spot else { continue };
            let p = s.at;
            let own = self.grain[n + i];
            let lights = |from: V, reach: f32| {
                let to: V = std::array::from_fn(|k| from[k] - p[k]);
                let d2 = dot(to, to);
                (dot(s.out, to) / d2.sqrt() + 0.15).max(0.) / (1. + d2 / (reach * reach))
            };
            // Ripples far above throw a net of light.
            let net = (1. - (noise(p[0] / 7. + a, p[2] / 9. + b) - noise(p[0] / 6. - b, p[2] / 8. + 40.)).abs() * 5.).max(0.);
            let haze = (-(p[2] - 45.).max(0.) / 75.).exp();
            let cold = day * (0.17 + 0.16 * s.out[1].max(0.) + 0.34 * net * s.out[1].max(0.).powi(2)) * haze + if s.hue > 0 { 0.1 + 0.2 * (-s.out[2]).max(0.) } else { 0. };
            let warm = 1.25 * pulse * lights([queen.at[0], queen.at[1] - 8., queen.at[2]], 17.) * haze.sqrt();
            let fire = 0.95 * lights(lamp, 6.);
            let k = (cold + warm + fire) * s.light;
            let hue = if s.hue > 0 { s.hue } else if fire > 0.16 + own * 0.1 { GOLD } else if warm > cold * (0.8 + own * 0.6) { CLAY } else if cold > 0.13 { TEAL } else { ROCK };
            self.cells[n + i] = match s.what {
                SCREEN => cell(b' ', 0),
                _ => tone(if s.hue > 0 { SOLID } else { SAND }, hue, k.min(0.72), own),
            };
        }
    }

    /// The old server still blinks.
    fn server(&mut self) {
        for (row, y) in [4.9f32, 3.5, 2.1, 0.8].into_iter().enumerate() {
            for led in 0..5i64 {
                let on = hash(led + 9 * row as i64, self.tick / (3 + led)) < 0.55;
                let (x, y) = self.seen([25.4 + led as f32 * 0.85, y, 72.9]);
                self.dot(if on { b'o' } else { b'.' }, x, y, if !on { ROCK + 2 } else if led == 3 { CLAY + 4 } else { KELP + 5 }, 72.5);
            }
        }
        let (n, t) = ((self.clock / 11.) as i64, (self.clock % 11.) as f32);
        let text = STATUS[((n * 5 + self.first) % STATUS.len() as i64) as usize].as_bytes();
        let (x, y) = self.seen([24.9, 7.7, 72.8]);
        for (i, &c) in text[..((t * 12.) as usize).min(text.len())].iter().enumerate() {
            self.dot(c, x + i as f32 + 1., y, KELP + 6, 72.5);
        }
    }

    /// A whale passes behind it all.
    fn swims(&self) -> Option<V> {
        let k = (self.turn().1 - WHALE.0) / WHALE.1;
        (0. ..1.).contains(&k).then(|| [175. - 350. * k, 48. + 7. * (k * 5.).sin(), 215.])
    }

    fn whale(&mut self) {
        const SIZE: f32 = 3.6;
        let Some(at) = self.swims() else { return };
        // Its own x is ahead. It swims to the left and a little towards us.
        let yaw = PI - 0.3;
        let own = |d: V| turn(d, -yaw).map(|c| c / SIZE);
        let o = own([-at[0], EYE - at[1], -at[2]]);
        let (beat, day) = (self.phase(0.9), self.day());
        let [left, right, high, low] = self.frame(at, 64., 32., 32.);
        for row in high..low {
            // Two columns share a ray.
            for col in (left & !1..right).step_by(2) {
                let d = own(self.ray(col, row));
                let Some((from, _)) = art::enter(Shape::Box, &[-18., 14.5, -7., 8., -9., 9.], o, d) else { continue };
                let Some((t, n)) = house::strike(o, d, (from, at[2] + 64.), beat) else { continue };
                let p = along(o, d, t);
                let eye = (p[0] - 8.6).hypot(p[1] - 0.2);
                let belly = p[1] < -1.3 && p[0] > -7.;
                let k = 0.24 + (0.1 + 0.3 * day) * n[1].max(0.) + 0.08 * (-n[0]).max(0.) + if belly { 0.14 } else { 0. };
                for col in col..(col + 2).min(self.cols) {
                    let i = row * self.cols + col;
                    if self.far(i) > t {
                        self.cells[i] = if eye < 0.55 { cell(b' ', 0) } else { tone(SOLID, BLUE, if eye < 1.05 { 0.66 } else { k }, self.grain[i]) };
                    }
                }
            }
        }
    }

    /// Small fish that turn together, far away.
    fn fish(&mut self) {
        let t = self.drift(1.);
        let mid = |t: f32| [-20. + 75. * (t * 0.043).sin(), 54. + 9. * (t * 0.071).sin(), 190.];
        for i in 0..34i64 {
            let (a, b, late) = (hash(i, 21) - 0.5, hash(i, 22) - 0.5, 1.6 * hash(i, 23));
            let (p, q) = (mid(t - late), mid(t - late + 0.5));
            let (x, y) = self.seen([p[0] + 46. * a + 3. * (t * 0.5 + i as f32).sin(), p[1] + 17. * b + 1.5 * (t * 0.7 + i as f32 * 2.).cos(), p[2]]);
            let way = q[0] - p[0];
            // They flash when they turn.
            let light = if way.abs() < 0.5 { 5 } else { 3 + u16::from(hash(i, self.tick / 5) > 0.85) };
            let body = if way > 0. { b"><>" } else { b"<><" };
            for (k, &c) in body.iter().enumerate() {
                self.dot(c, x + k as f32, y, TEAL + light, 190.);
            }
        }
    }

    /// Specks that sink and glitter.
    fn specks(&mut self) {
        let t = self.drift(1.);
        for i in 0..110i64 {
            let (a, b, c) = (hash(i, 31), hash(i, 32), hash(i, 33));
            let x = (a + t * 0.0011 * (0.4 + c) + 0.006 * (t * 0.13 + i as f32).sin()).fract() * self.cols as f32;
            let y = (b + t * 0.0022 * (0.3 + c)).fract() * self.rows as f32;
            let wink = hash(i, self.tick / 9 + i) > 0.9;
            self.dot(if c > 0.8 { b'o' } else if c > 0.5 { b'\'' } else { b'.' }, x, y, TEAL + if wink { 5 } else { 2 + (c * 2.) as u16 }, 60. + 90. * c);
        }
    }

    /// A jellyfish: what hangs from it first, and then its bell, which one can see through.
    fn jelly(&mut self, j: &Jelly) {
        let c = stroke(j.beat);
        let (wide, high) = (j.r * (1.1 - 0.24 * c), j.r * (0.74 + 0.16 * c));
        // Its own ways: up, to the side, and ahead.
        let up = unit([j.lean.0, 1., -j.lean.1.tan()]);
        let side = unit([up[1], -up[0], 0.]);
        let ahead = [side[1] * up[2] - side[2] * up[1], side[2] * up[0] - side[0] * up[2], side[0] * up[1] - side[1] * up[0]];
        let queen = j.n == 0;
        self.threads(j, c, wide, high, [up, side, ahead]);

        let own = |v: V| [dot(v, side) / wide, dot(v, up) / high, dot(v, ahead) / wide];
        let o = own([-j.at[0], EYE - j.at[1], -j.at[2]]);
        let (spin, breath) = (self.phase(0.05), 1. + 0.05 * c);
        let [left, right, top, low] = self.frame(j.at, wide + 1., j.r * 1.2, j.r * 1.2);
        for row in top..low {
            for col in left..right {
                let i = row * self.cols + col;
                let d = own(self.ray(col, row));
                let (a, b, e) = (dot(d, d), dot(o, d), dot(o, o) - 1.);
                let root = b * b - a * e;
                if root <= 0. || self.far(i) < j.at[2] {
                    continue;
                }
                let (mut k, mut hit, mut edge) = (0f32, false, 0f32);
                for (s, much) in [(-1., 1.), (1., 0.66)] {
                    let p = along(o, d, (-b + s * root.sqrt()) / a);
                    let round = p[2].atan2(p[0]);
                    // Its lower edge is made of small bows.
                    let hem = -0.3 + 0.07 * (round * if queen { 18. } else { 10. }).cos().abs() + 0.12 * c;
                    if p[1] < hem {
                        continue;
                    }
                    hit = true;
                    let facing = (root / a).sqrt().min(1.);
                    let thin = (1. - facing).powi(2);
                    let rib = if queen { 0.09 * (round * 9.).cos().abs().powi(12) * (1. - p[1]) } else { 0. };
                    let lace = if p[1] - hem < 0.1 { 0.34 } else { 0. };
                    k += much * (0.19 + 0.5 * thin + rib + lace + 0.1 * c * (1. - p[1]));
                    edge = edge.max(much * (thin * 1.2 + lace * 2.));
                }
                if !hit {
                    continue;
                }
                let (mut hue, mut k) = (if edge > 0.5 { j.rim } else { j.hue }, k * j.light);
                // What is inside glows: the spark, or a small heart.
                let t = (0.22 - o[1]) / d[1];
                let q = along(o, d, t);
                if queen {
                    let (gap, _) = spark(q[0] / 0.66, -q[2] / 0.66, spin, breath);
                    if gap < 0.03 {
                        (hue, k) = (GOLD, 0.84 + 0.16 * c);
                    } else if gap < 2. {
                        k += 0.34 * (-gap * 3.5).exp();
                    }
                } else {
                    k += 0.6 * j.light * glow(q[0] * q[0] + q[2] * q[2], 0.42 + 0.12 * c);
                }
                self.cells[i] = tone(SKIN, hue, k.min(1.), self.grain[i]);
            }
        }
    }

    /// What hangs from a jellyfish: sentences, thin threads between them, and frills in the middle.
    fn threads(&mut self, j: &Jelly, c: f32, wide: f32, high: f32, [up, side, ahead]: [V; 3]) {
        let queen = j.n == 0;
        let line = j.at[2] * 2. / self.focal;
        let sway = self.phase(0.42);
        let n = j.threads;
        let bends = |u: f32, own: f32| j.r * (0.3 * u * (sway - 3.1 * u + own).sin() - 0.45 * j.lean.0 * u * (1. + u));
        // The frills.
        let arms = if queen { 4 } else { 2 };
        for arm in 0..arms {
            let (own, lines) = (arm as f32 * 1.7 + j.n as f32, (j.r * if queen { 2.3 } else { 1.3 } * (1. + 0.12 * own_arm(arm)) / line) as usize);
            for k in 0..lines {
                let u = k as f32 / lines as f32;
                let (x, y) = self.seen([j.at[0] + (arm as f32 - (arms - 1) as f32 * 0.5) * j.r * 0.2 + bends(u, own), j.at[1] - high * 0.1 - k as f32 * line, j.at[2]]);
                let half = (1. - u).powf(0.7) * (1.1 + 0.9 * (k as f32 * 0.55 - sway * 2. + own).sin()) * j.r / 11. * 2.6;
                for dx in -(half as i32)..=half as i32 {
                    let fold = ((dx as f32 * 1.1 + k as f32 * 0.7 + own).sin() + 1.) * 0.5;
                    let k = (0.2 + 0.4 * fold) * (1. - 0.6 * u) * j.light;
                    self.dot(SKIN[(k * 9.4) as usize], x + dx as f32, y, if fold > 0.7 { j.hue } else { j.rim } + (k * 6.5) as u16, j.at[2]);
                }
            }
        }
        // The thin threads first, and the sentences over them.
        for i in (1..n).step_by(2).chain((0..n).step_by(2)) {
            let own = |k: i64| hash(j.n * 37 + i as i64, k);
            let x = (i as f32 + 0.5) / n as f32 * 1.84 - 0.92;
            let z = (1. - x * x).sqrt() * if i % 2 == 0 { -0.92 } else { 0.92 };
            let root: V = std::array::from_fn(|k| j.at[k] + side[k] * wide * x - up[k] * high * 0.26 + ahead[k] * wide * z);
            let words = i % 2 == 0;
            // Every sentence stays for a while, and a light runs down in it.
            let since = self.clock / 46. + f64::from(own(72));
            let text = STRANDS[((since as i64 * 11 + i as i64 * 3 + j.n * 5 + self.first) % STRANDS.len() as i64) as usize].as_bytes();
            let (head, lines) = ((since % 1.) as f32 * 46. * 5.5 % 64., if words && queen { text.len() + 6 } else { (j.r * if queen { 2.5 } else { 2. } * (0.8 + 0.4 * own(71)) * (1. - 0.08 * c) / line) as usize });
            let fade = smooth((since % 1.) as f32 * 14.) * smooth((1. - (since % 1.) as f32) * 14.);
            for k in 0..lines {
                let u = k as f32 / lines as f32;
                let at = [root[0] * (1. - 0.1 * u) + j.at[0] * 0.1 * u + bends(u, i as f32 * 0.22), root[1] - k as f32 * line, root[2]];
                let (x, y) = self.seen(at);
                let dim = j.light * (1. - u * 0.4) * if z > 0. { 0.7 } else { 1. };
                let (char, hue, light) = match k.checked_sub(2).and_then(|k| text.get(k)) {
                    Some(&char) if words && queen => {
                        let run = head - k as f32;
                        let lit = if run >= 0. { (-run * 0.16).exp() } else { 0. };
                        (if char == b' ' { b'.' } else { char }, if lit > 0.5 { GOLD } else { CLAY }, (0.66 + 0.34 * lit) * fade)
                    }
                    _ => (if k % 3 == 2 { b'.' } else { b':' }, j.rim, 0.36),
                };
                self.dot(char, x, y, hue + (light * dim.max(0.3) * 6.9).clamp(1., 6.) as u16, j.at[2]);
            }
        }
    }

    /// Draws solid things around a place, in the light of this moment. Their hue 0 is black.
    fn things(&mut self, parts: &[Thing], at: V, yaw: f32, size: f32, reach: [f32; 3], light: impl Fn(V, V) -> f32) {
        let [left, right, high, low] = self.frame(at, reach[0] * size, reach[1] * size, reach[2] * size);
        let o = turn([-at[0] / size, (EYE - at[1]) / size, -at[2] / size], -yaw);
        for row in high..low {
            for col in left..right {
                let d = turn(self.ray(col, row).map(|c| c / size), -yaw);
                let Some((t, n, part)) = meet(parts.iter(), o, d) else { continue };
                let i = row * self.cols + col;
                if self.far(i) > t {
                    let p = along(o, d, t);
                    self.cells[i] = if part.2 == 0 { cell(b' ', 0) } else { tone(SOLID, part.2, (light(p, turn(n, yaw)) * part.3).clamp(0.16, 0.95), self.grain[i]) };
                }
            }
        }
    }

    /// Where Clawd's lamp stands.
    fn lamp(&self) -> V {
        [SEAT[0] + 5.3, SEAT[1] + 1.4, SEAT[2] - 2.6]
    }

    /// Clawd on its rock, with a bowl of air on its head and a hose that goes up.
    fn clawd(&mut self, queen: &Jelly) {
        let (n, t) = self.turn();
        // It looks at the jellyfish, at the fish or at the whale, and sometimes at us.
        let look = |n: i64, t: f32| if (WHALE.0 + 6. ..WHALE.0 + WHALE.1).contains(&t) { -0.75 + 0.9 * ((t - WHALE.0 - 20.) / 40.).clamp(0., 1.) } else if (BAIT.0 + 5. ..BAIT.0 + BAIT.1).contains(&t) { -0.85 } else { [-0.5, -0.65, 0.1, -0.4, 0.45][(hash(n * 31 + (t / 11.) as i64, 9) * 5.) as usize] };
        let yaw = (0..8).map(|back| t - back as f32 * 0.16).map(|t| if t < 0. { look(n - 1, t + TURN as f32) } else { look(n, t) }).sum::<f32>() / 8.;
        let talks = self.says().is_some_and(|s| !s.0);
        let wave = if talks { 0.5 + 0.5 * self.phase(6.).sin() } else { 0.15 * self.phase(0.7).sin() };
        let parts = art::crab(CLAY, (0.2, 0.3 + wave), None, self.clock % 5.7 < 0.2);
        let (day, lamp, glows) = (self.day(), unit([0.75, 0.05, -0.55]), unit(std::array::from_fn(|k| queen.at[k] - SEAT[k])));
        let light = move |_: V, n: V| 0.3 + 0.24 * day * n[1].max(0.) + 0.42 * (dot(n, lamp) + 0.2).max(0.) + 0.2 * (dot(n, glows) + 0.1).max(0.);
        self.things(&parts, [SEAT[0], SEAT[1] + 0.9, SEAT[2]], yaw, SIZE, [7., 9., 2.], light);

        // The bowl: only its edge and a shine on it.
        let (mid, r) = ([SEAT[0], SEAT[1] + 0.9 + 3.9 * SIZE, SEAT[2]], 5.3 * SIZE);
        let (x, y) = self.seen(mid);
        let size = r / mid[2] * self.focal;
        for row in (y - size * 0.5 - 1.) as i32..=(y + size * 0.27) as i32 {
            for col in (x - size - 1.) as i32..=(x + size + 1.) as i32 {
                let (dx, dy) = ((col as f32 + 0.5 - x) / size, (row as f32 + 0.5 - y) * 2. / size);
                let d = dx.hypot(dy);
                let shine = (0.72..0.86).contains(&d) && dy < -0.2 && (-0.75..-0.25).contains(&dx);
                if (0.93..1.03).contains(&d) {
                    let char = if dy < -0.85 { b'-' } else if dx * dy > 0.25 { b'/' } else if dx * dy < -0.25 { b'\\' } else if dy.abs() > 0.7 { b'-' } else { b'|' };
                    self.dot(char, col as f32, row as f32, TEAL + if dx > 0. { 5 } else { 4 }, 0.);
                } else if shine {
                    self.dot(b'/', col as f32, row as f32, TEAL + 6, 0.);
                }
            }
        }
        // Its collar, and the hose, which is lost in the dark.
        for dx in -(size * 0.86) as i32..=(size * 0.86) as i32 {
            self.dot(b'=', x + dx as f32, y + size * 0.3, GOLD + if dx.abs() % 6 == 0 { 5 } else { 3 }, 0.);
        }
        let sway = self.phase(0.19);
        for k in 0..self.rows as i32 {
            let u = k as f32 / self.rows as f32;
            let light = 4. - u * 7.;
            if light < 1. {
                break;
            }
            self.dot(if k % 2 == 0 { b'(' } else { b')' }, x - 2. - 16. * u * u + 9. * u * (sway - 4. * u).sin(), y - size * 0.5 - 1. - k as f32, ROCK + light as u16, 0.);
        }
        // Air that comes out of it.
        for i in 0..9i64 {
            let life = ((self.clock / 7.5 + i as f64 * 0.045) % 1.) as f32;
            let round = (self.clock / 7.5 + i as f64 * 0.045) as i64;
            let rise = life * self.rows as f32 * 0.5;
            if life > 0.02 && hash(i, round) < 0.7 {
                self.dot(if life < 0.2 { b'.' } else if life < 0.6 { b'o' } else { b'O' }, x + size * 0.7 + 1.5 * (life * 19. + i as f32).sin() + 3. * hash(i, round + 5), y - size * 0.4 - rise, TEAL + if life > 0.7 { 3 } else { 5 }, 0.);
            }
        }
        // The lamp.
        let at = self.lamp();
        let (x, y) = self.seen(at);
        for (dx, dy, c, color) in [(0, -2, b'n', ROCK + 4), (-1, -1, b'/', ROCK + 4), (0, -1, b'^', GOLD + 5), (1, -1, b'\\', ROCK + 4), (-2, 0, b'(', GOLD + 4), (-1, 0, b'@', GOLD + 6), (0, 0, b'@', GOLD + 6), (1, 0, b'@', GOLD + 6), (2, 0, b')', GOLD + 4), (-1, 1, b'=', ROCK + 4), (0, 1, b'=', ROCK + 4), (1, 1, b'=', ROCK + 4)] {
            self.dot(c, x + dx as f32, y + dy as f32, color, 0.);
        }
    }

    /// The fish that lives from people who click on things: where it is, and how much it opens its mouth.
    fn lurks(&self) -> Option<(V, f32)> {
        let t = self.turn().1 - BAIT.0;
        (0. ..BAIT.1).contains(&t).then(|| {
            let here = smooth(t / 11.) * smooth((BAIT.1 - t) / 9.);
            let edge = self.cols as f32 * 0.5 / self.focal * 100.;
            ([edge + 20. - 27. * here, 14. + 0.8 * self.phase(0.8).sin(), 100.], 0.35 + 0.25 * self.phase(0.9).sin())
        })
    }

    fn angler(&mut self) {
        let Some((at, open)) = self.lurks() else { return };
        let (yaw, pulse) = (0.3, 0.75 + 0.25 * self.phase(2.1).sin());
        // Its light hangs in front of it, and lights its face.
        let light = [-12.5, 6.5 + 0.5 * self.phase(1.3).sin(), -3.];
        let tail = 2.2 * self.phase(2.).sin();
        let parts = [
            (Shape::Ball, [-7.5, 7.5, -5.6, 5.6, -4.5, 4.5], ROCK, 1., 0),
            (Shape::Ball, [5., 11., -3., 3., -1.2 + tail * 0.3, 1.2 + tail * 0.3], ROCK, 0.9, 0),
            (Shape::Ball, [0., 5., 3.5, 8., -0.5, 0.5], ROCK, 0.9, 0),
        ];
        let shines = |p: V, n: V| {
            let to: V = std::array::from_fn(|k| light[k] - p[k]);
            0.26 + 1.3 * pulse * (dot(unit(to), n) + 0.3).max(0.) / (1. + dot(to, to) / 60.)
        };
        self.things(&parts, at, yaw, 1., [15., 10., 8.], shines);
        // Its mouth, with too many teeth, and an eye.
        let (x0, y0) = self.seen(at);
        let k = self.focal / at[2];
        for col in -7 * k as i32..=0 {
            let u = -col as f32 / (7. * k);
            let (top, low) = (0.2 * k - u * 0.1 * k, (1.4 + 5. * open * u) * k * 0.5);
            let (from, to) = (top as i32, (top + low).max(top + 1.) as i32);
            for dy in from..=to {
                let tooth = (col.rem_euclid(3) == 0) && (dy == from || dy == to);
                self.dot(if !tooth { b' ' } else if dy == from { b'V' } else { b'A' }, x0 + col as f32, y0 + dy as f32, GOLD + 5, at[2] - 5.);
            }
        }
        for (dx, c) in [(-1, b'('), (0, b'@'), (1, b')')] {
            self.dot(c, x0 - 3.6 * k + dx as f32, y0 - 1. * k, GOLD + 5, at[2] - 5.);
        }
        // The rod, the light, and what is written there.
        let (x1, y1) = self.seen([at[0] + light[0], at[1] + light[1], at[2] + light[2]]);
        let (xr, yr) = (x0 - 2. * k, y0 - 2.7 * k);
        for s in 0..40 {
            let u = s as f32 / 40.;
            self.dot(if u < 0.35 { b'/' } else if u < 0.85 { b'-' } else { b',' }, xr + (x1 - xr) * u, yr + (y1 - yr) * u - 4.5 * (u * PI).sin(), ROCK + 4, 0.);
        }
        for dy in -3..=3i32 {
            for dx in -6..=6i32 {
                let near = glow((dx * dx + 4 * dy * dy) as f32, 3.6) * (0.4 + 0.6 * pulse);
                if near > 0.1 {
                    self.dot(SOLID[(near * 9.9) as usize], x1 + dx as f32, y1 + dy as f32, TEAL + (1.5 + near * 5.4) as u16, 0.);
                }
            }
        }
    }

    /// Weeds close to us, at both sides.
    fn weeds(&mut self) {
        let sway = self.phase(0.31);
        for i in 0..9i64 {
            let (a, b) = (hash(i, 81), hash(i, 82));
            let at = a * 0.075 * self.cols as f32;
            let base = if i % 2 == 0 { at } else { self.cols as f32 - 1. - at };
            let high = (self.rows as f32 * (0.3 + 0.42 * b) * (1. - a * 0.4)) as i32;
            for k in 0..high {
                let u = k as f32 / high as f32;
                let x = base + 7. * u * (sway + i as f32 - u * 2.6).sin();
                let leaf = (k + i as i32) % 5;
                let y = (self.rows as i32 - 1 - k) as f32;
                let color = KELP + 1 + u16::from(u > 0.4) + u16::from(u > 0.8);
                self.dot(if (sway + i as f32 - u * 2.6).cos() > 0. { b')' } else { b'(' }, x, y, color, 0.);
                for side in [-1f32, 1.] {
                    if leaf == 1 + side as i32 {
                        for d in 1..=3 {
                            self.dot(if d == 3 { b'.' } else if side > 0. { b'/' } else { b'\\' }, x + side * d as f32, y, color, 0.);
                        }
                    }
                }
            }
        }
    }

    /// Small lights gather, are a sentence for a while, and swim away.
    fn letters(&mut self) {
        let (n, t) = self.turn();
        let t = t - GATHER.0;
        if !(0. ..GATHER.1).contains(&t) {
            return;
        }
        let text = DRIFTS[((n * 5 + self.first) % DRIFTS.len() as i64) as usize].as_bytes();
        let (cx, cy) = (self.cols as f32 * 0.33, self.rows as f32 * 0.43);
        for (i, &c) in text.iter().enumerate().filter(|c| *c.1 != b' ') {
            let own = |k: i64| hash(i as i64 + n * 64, k);
            let here = smooth((t - 3. * own(91)) / 8.) * smooth((GATHER.1 - t - 3. * own(92)) / 8.);
            let (away, a) = (1. - here, TAU * own(93) + t * 0.12);
            let x = cx + (i as f32 - text.len() as f32 / 2.) * 2. + away * a.cos() * self.cols as f32 * (0.08 + 0.2 * own(94));
            let y = cy + 1.1 * (i as f32 * 0.16 + t * 0.5).sin() * (0.35 + away) + away * a.sin() * self.rows as f32 * (0.1 + 0.25 * own(95));
            let dim = smooth(t * 0.5) * smooth((GATHER.1 - t) * 0.5);
            self.dot(if here > 0.25 { c } else if here > 0.08 { b'*' } else { b'.' }, x, y, TEAL + (1.5 + dim * (1.5 + 3.4 * here)) as u16, 0.);
        }
    }

    /// If it's the whale who talks, what is said, and for how long already.
    fn says(&self) -> Option<(bool, &'static str, f32)> {
        let (n, t) = self.turn();
        let alone = |k: i64| ALONE[((2 * n + k) * 5 + self.first).rem_euclid(ALONE.len() as i64) as usize];
        let reply = REPLIES[((n * 3 + self.first) % REPLIES.len() as i64) as usize];
        for (from, text) in [(5., alone(0)), (BAIT.0 + 16., reply), (171., alone(1))] {
            if (from..from + LINE).contains(&t) {
                return Some((false, text, t - from));
            }
        }
        let talk = t - WHALE.0 - 20.;
        let i = (talk / (LINE + 0.6)).floor();
        let text = TALKS[((n * 4 + self.first) % TALKS.len() as i64) as usize].get(i as usize).filter(|_| talk >= 0.)?;
        let t = talk - i * (LINE + 0.6);
        (t < LINE).then_some((i != 1., text, t))
    }

    fn talk(&mut self) {
        // What the lure says, and then the others.
        let (n, t) = (self.turn().0, self.turn().1 - BAIT.0 - 9.);
        if let Some((at, _)) = self.lurks() && (0. ..21.).contains(&t) {
            let text = BAITS[((n * 5 + self.first) % BAITS.len() as i64) as usize];
            let (x, y) = self.seen([at[0] - 12.5, at[1] + 6.5, at[2] - 3.]);
            say(&mut self.cells, self.cols, text, ((t * 14.) as usize).min(text.len()), x as i32 - text.len() as i32 / 2, y as i32 - 5, TEAL + 6);
        }
        let Some((whale, text, t)) = self.says() else { return };
        let n = ((t * 22.) as usize).min(text.len());
        if n == 0 {
            return;
        }
        let (at, color) = if whale {
            let Some(at) = self.swims() else { return };
            ([at[0] - 30., at[1] + 24., at[2]], BLUE + 5)
        } else {
            ([SEAT[0], SEAT[1] + 8.3, SEAT[2]], GOLD + 6)
        };
        let (x, y) = self.seen(at);
        say(&mut self.cells, self.cols, text, n, x as i32 - text.len() as i32 / 2, y as i32, color);
    }
}

fn own_arm(arm: i32) -> f32 {
    hash(arm as i64, 77)
}

/// How far a jellyfish has closed: fast, and then slowly open again.
fn stroke(beat: f32) -> f32 {
    smooth(beat / 0.3) * smooth((1. - beat) / 0.7)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_deep_stays_in_range() {
        for (w, h) in [(1920, 1080), (1366, 768), (100, 100), (3840, 2160)] {
            let mut art = Art::new(w, h, 48, 42);
            let (mut bait, mut whale, mut words) = (false, false, std::collections::HashSet::new());
            for i in 0..if w == 1366 { 3_000 } else { 400 } {
                art.step(0.25);
                assert!(art.cells.iter().all(|&c| (32..127).contains(&(c & 127)) && usize::from(c >> 7) < COLORS.len()), "{i}");
                (bait, whale) = (bait || art.lurks().is_some(), whale || art.swims().is_some());
                words.extend(art.says().map(|s| s.1));
            }
            assert!(w != 1366 || bait && whale && words.len() > 18, "{bait} {whale} {}", words.len());
        }
    }

    #[test]
    fn lines_are_short() {
        assert!(ALONE.iter().chain(TALKS.iter().flatten()).chain(&BAITS).chain(&REPLIES).chain(&DRIFTS).all(|t| t.is_ascii() && t.len() <= 50));
        assert!(STRANDS.iter().all(|t| t.is_ascii() && t.len() <= 30) && STATUS.iter().all(|t| t.is_ascii() && t.len() <= 16));
    }
}
