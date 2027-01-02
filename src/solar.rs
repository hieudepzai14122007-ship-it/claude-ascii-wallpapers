//! The Solar System: a slow journey from planet to planet, with the Claude spark for a sun. Clawd comes along on a
//! planet of its own, so small that it turns under its feet when it walks. In space, the orbits lie flat (y is up).
//! What we see is turned to our eye first: x to the right, y up and z away from us, and then drawn from far to near.

use crate::art::{self, Rng, SOLID, Shape, Thing, V, along, cell, dot, glow, hash, meet, noise, put, say, smooth, spark, tone, turn, unit};
use crate::house;
use std::f32::consts::{PI, TAU};

/// 0xRRGGBB: night, and then hues in seven steps each.
pub const COLORS: [u32; 64] = [
    0x0a0a0d, 0x14161c, 0x232733, 0x3a4152, 0x5a6379, 0x838ca0, 0xb4bccb, 0xeef1f6, 0x15132a, 0x251f4a, 0x3d3378, 0x5e4fae, 0x8b79dc,
    0xbcaef6, 0xebe4ff, 0x23121d, 0x421d33, 0x702f50, 0xa84a6f, 0xda7594, 0xf7adb9, 0xffe6e4, 0x25140f, 0x472318, 0x783c28, 0xad583d,
    0xd97757, 0xf3a97e, 0xffe3c6, 0x1c150c, 0x3a2a15, 0x684a22, 0x9c7136, 0xcf9d52, 0xefc988, 0xfff1d2, 0x101630, 0x1b2760, 0x3046b0,
    0x4d6bfe, 0x93a6ff, 0xd3dcff, 0xf3f6ff, 0x121110, 0x211f1d, 0x37332f, 0x524d47, 0x736c64, 0x9d958b, 0xcdc6bb, 0x0e1719, 0x14262a,
    0x1d3b41, 0x2c5a61, 0x44868b, 0x78bcbb, 0xcaf0ec, 0x101610, 0x19271b, 0x263f2a, 0x3b5f3c, 0x5b8554, 0x8db07c, 0xd3e6bd,
];
const SLATE: u16 = 1;
const VIOLET: u16 = 8;
const ROSE: u16 = 15;
const CLAY: u16 = 22;
const GOLD: u16 = 29;
const BLUE: u16 = 36;
const ROCK: u16 = 43;
const TEAL: u16 = 50;
const LEAF: u16 = 57;
/// From dark to light: all that only shines.
const SKY: &[u8; 10] = b" ..'::;;*#";

const LINES: f32 = 108.;
/// While we fly. When we are there, every second one is enough.
const TICKS: f64 = 12.;
/// Where we look straight ahead, from 0 to 1 down the display.
const LEVEL: f32 = 0.5;
/// How large the sun is. The planets are far too large, and far too close to each other.
const SUN: f32 = 8.;

struct Planet {
    name: &'static str,
    /// How far from the sun it is, how large, and the seconds of its year.
    far: f32,
    size: f32,
    year: f64,
    /// So many cells wide is half of it when we visit it.
    close: f32,
    hue: u16,
    says: [&'static str; 4],
}

const fn planet(name: &'static str, far: f32, size: f32, year: f64, close: f32, hue: u16, says: [&'static str; 4]) -> Planet {
    Planet { name, far, size, year, close, hue, says }
}

const PLANETS: [Planet; 9] = [
    planet("MERCURY", 24., 1.3, 500., 26., ROCK, ["one year: 88 days. no weekends", "hot side, cold side, no middle", "closest to the light. squinting", "small, fast, does not reply"]),
    planet("VENUS", 34., 2.2, 900., 34., GOLD, ["464 degrees. but it's a dry heat", "a day here is longer than a year", "looks lovely. do not land", "forecast: acid, then more acid"]),
    planet("EARTH", 47., 2.5, 1400., 42., BLUE, ["all my users live here", "has snacks, oceans and Wi-Fi", "8 billion tabs open", "best place nearby. 5 stars. well, 1"]),
    planet("MARS", 60., 1.8, 2200., 35., CLAY, ["population: a few robots. say hi", "red, but in a calm way", "needs work. has potential", "two moons, both potatoes"]),
    planet("JUPITER", 96., 6.8, 5000., 54., GOLD, ["one storm, up for 300 years", "no ground. just more Jupiter", "more moons than deadlines", "a large language planet"]),
    planet("SATURN", 127., 5.4, 8000., 33., GOLD, ["would float, given a large bath", "the rings are mostly ice. wow anyway", "yes, it knows", "loading, but beautifully"]),
    planet("URANUS", 153., 3.9, 12000., 33., TEAL, ["fell over once. stayed that way", "rolls around the sun sideways", "every winter takes 21 years", "the name is not up for discussion"]),
    planet("NEPTUNE", 177., 3.8, 16000., 33., BLUE, ["blue all the way down", "found with math, then a telescope", "wind: 2000 km/h. hold your hat", "one year: 165 years. no rush"]),
    planet("PLUTO", 199., 1.1, 20000., 21., ROSE, ["still on my list", "small planet, large heart", "status: it's complicated", "it heard. it's fine. really"]),
];
const EARTH: usize = 2;
const JUPITER: usize = 4;
const SATURN: usize = 5;
const URANUS: usize = 6;
const NEPTUNE: usize = 7;
/// What is said about all of it, when we see all of it.
const ALL: [&str; 4] = ["one star, eight planets, no manual", "mostly empty. nicely so", "you are here. somewhere", "up 4.6 billion years, no restarts"];

/// Where we go, one after the other. 9 is a look at everything. Each takes so long, and the way there this much of it.
const TOUR: [usize; 11] = [9, 2, 5, 3, 4, 9, 7, 1, 6, 8, 0];
const STAY: f64 = 60.;
const WAY: f32 = 13.;
const LINE: f32 = 5.;

/// Clawd talks to itself.
const ALONE: [&str; 24] = [
    "Space is big. My planet is not.",
    "I walked around the world today. Twice.",
    "No air, no noise, no meetings.",
    "In space, no one can hear you refactor.",
    "One small step. Four small legs.",
    "The sun looks familiar.",
    "Everything here runs in circles. Calmly.",
    "I watered the rose. It said nothing.",
    "Gravity: still works. Closing the ticket.",
    "I'd send a postcard, but it's all uphill.",
    "Is it still Monday out here?",
    "Houston, we have no problem.",
    "I counted the stars. I rounded up.",
    "Mail day. It's from me.",
    "You can see my house from here. I'm on it.",
    "Starlight is just very old mail.",
    "Orbit: falling, and missing on purpose.",
    "It's quiet. I'll allow it.",
    "Someone should dust that asteroid belt.",
    "I like it here. No scrollbars.",
    "My planet has one lamp and no traffic.",
    "Too far for Wi-Fi. Close enough for stars.",
    "I looked for the edge. Still loading.",
    "Next stop: somewhere round.",
];
/// What a comet pulls behind it.
const TAILS: [&str; 12] = [
    "just passing through, see you in 76 years", "dear sun: looking bright today", "make a wish, I will file it", "running late since the ice age",
    "this tail is 100% recycled ice", "do not follow me, I am also lost", "the long way round is the nice one", "think big, travel light",
    "I left the ice on", "slow down? I am in an orbit", "hello, goodbye, hello again", "fast, but not in a hurry",
];
/// What an old probe sends.
const RADIO: [&str; 9] = [
    "still going. nobody told me to stop", "beep. (it means hello)", "battery low, spirits high", "all readings normal. bit quiet",
    "photo attached: mostly black", "reply expected in 37 hours", "if found, please wave", "I have a record with music on it", "passed the last sign a while ago",
];
/// What the whale says at Neptune, and Clawd in between.
const TALKS: [[&str; 3]; 6] = [
    ["I orbit this one. it matches.", "Good choice. Very you.", "I thought about it for a year."],
    ["how many moons? let me count.", "Sixteen. Plus you.", "That makes me a moon. hm. nice."],
    ["it is deep, and there is no floor.", "So you're happy?", "Extremely."],
    ["one year here is 165 of yours.", "How old are you, then?", "Nearly one."],
    ["the sun is only a dot from here.", "It's an asterisk.", "wait. you're right."],
    ["do you need a ride?", "I have a planet.", "It is a very small planet."],
];

type Figure = (&'static str, &'static [(f32, f32)], &'static [(usize, usize)]);
/// What one can see in the stars: points from 0 to 1, to the right and down, and lines between them.
const FIGURES: [Figure; 8] = [
    ("THE WHALE", &[(0., 0.5), (0.1, 0.2), (0.35, 0.05), (0.62, 0.28), (0.84, 0.42), (1., 0.12), (0.97, 0.66), (0.6, 0.72), (0.25, 0.85), (0.14, 0.45)], &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (4, 6), (4, 7), (7, 8), (8, 0)]),
    ("THE CRAB", &[(0.2, 0.1), (0.8, 0.1), (0.8, 0.7), (0.2, 0.7), (0., 0.45), (1., 0.45), (0.3, 1.), (0.7, 1.), (0.37, 0.32), (0.63, 0.32)], &[(0, 1), (1, 2), (2, 3), (3, 0), (4, 3), (5, 2), (3, 6), (2, 7)]),
    ("THE SEMICOLON", &[(0.5, 0.1), (0.54, 0.6), (0.52, 0.8), (0.4, 1.)], &[(1, 2), (2, 3)]),
    ("THE MERGE", &[(0., 0.2), (0.3, 0.2), (0.7, 0.2), (1., 0.2), (0.15, 0.9), (0.5, 0.9)], &[(0, 1), (1, 2), (2, 3), (1, 4), (4, 5), (5, 2)]),
    ("THE COFFEE CUP", &[(0.1, 0.35), (0.7, 0.35), (0.62, 1.), (0.18, 1.), (0.95, 0.45), (0.9, 0.75), (0.3, 0.), (0.5, 0.05)], &[(0, 1), (1, 2), (2, 3), (3, 0), (1, 4), (4, 5), (5, 2)]),
    ("THE INFINITE LOOP", &[(0.5, 0.5), (0.25, 0.1), (0., 0.5), (0.25, 0.9), (0.75, 0.1), (1., 0.5), (0.75, 0.9)], &[(0, 1), (1, 2), (2, 3), (3, 0), (0, 4), (4, 5), (5, 6), (6, 0)]),
    ("THE ASTERISK", &[(0.5, 0.5), (0.5, 0.), (0.95, 0.25), (0.9, 0.8), (0.5, 1.), (0.07, 0.75), (0.05, 0.2)], &[(0, 1), (0, 2), (0, 3), (0, 4), (0, 5), (0, 6)]),
    ("THE STACK (DO NOT TRACE)", &[(0.1, 0.1), (0.9, 0.1), (0.1, 0.4), (0.9, 0.4), (0.1, 0.7), (0.9, 0.7), (0.1, 1.), (0.9, 1.)], &[(0, 1), (2, 3), (4, 5), (6, 7)]),
];

/// Clawd's planet, as we see it: its middle, and how large it is.
const HOME: V = [-17., -28., 62.];
const ROUND: f32 = 18.;
const SIZE: f32 = 0.56;
const PLAIN: u8 = 0;
const SHINES: u8 = 1;
const FLAG: u8 = 2;
const BOARD: u8 = 3;
/// What stands on it, at the same distance from each other.
const THINGS: [&[Thing]; 8] = [
    &[(Shape::Tube, [-0.2, 0.2, 0., 7., -0.2, 0.2], ROCK, 0.9, PLAIN), (Shape::Ball, [-0.9, 0.9, 6.7, 8.3, -0.9, 0.9], GOLD, 1., SHINES), (Shape::Box, [-0.7, 0.7, 8.1, 8.5, -0.7, 0.7], ROCK, 0.9, PLAIN)],
    &[(Shape::Box, [-0.2, 0.2, 0., 2.6, -0.2, 0.2], ROCK, 0.9, PLAIN), (Shape::Box, [-1.4, 1.4, 2.6, 4.3, -0.9, 0.9], CLAY, 1., PLAIN), (Shape::Box, [1.4, 1.6, 3.4, 5.4, -0.6, -0.3], GOLD, 1.3, PLAIN), (Shape::Box, [-0.9, 0.5, 3., 3.9, -1., -0.9], SLATE, 1.5, PLAIN)],
    &[(Shape::Box, [-0.12, 0.12, 0., 3.2, -0.12, 0.12], LEAF, 1.2, PLAIN), (Shape::Ball, [-0.9, 0.9, 2.8, 4.5, -0.9, 0.9], ROSE, 1.35, PLAIN), (Shape::Ball, [0., 1.3, 1.1, 1.7, -0.3, 0.3], LEAF, 1.2, PLAIN), (Shape::Ball, [-1.3, 0., 0.7, 1.3, -0.3, 0.3], LEAF, 1.2, PLAIN)],
    &[(Shape::Box, [-0.9, -0.6, 0., 3., -0.2, 0.2], ROCK, 0.8, PLAIN), (Shape::Box, [0.6, 0.9, 0., 3., -0.2, 0.2], ROCK, 0.8, PLAIN), (Shape::Box, [-2.4, 1.2, 3., 4., -0.5, 0.5], SLATE, 1.1, PLAIN), (Shape::Box, [1.2, 2.6, 2.8, 4.2, -0.7, 0.7], GOLD, 1.1, PLAIN)],
    &[(Shape::Tube, [-0.15, 0.15, 0., 8., -0.15, 0.15], SLATE, 1., PLAIN), (Shape::Box, [0.15, 5., 5., 8., -0.1, 0.1], CLAY, 1., FLAG)],
    &[(Shape::Box, [-2.4, 2.4, 2., 2.4, -1.2, 1.2], GOLD, 0.9, PLAIN), (Shape::Box, [-2.2, -1.9, 0., 2., -1., 1.], GOLD, 0.7, PLAIN), (Shape::Box, [1.9, 2.2, 0., 2., -1., 1.], GOLD, 0.7, PLAIN), (Shape::Box, [-1.3, 1.1, 2.4, 4.2, 0.1, 0.3], TEAL, 0.9, SHINES)],
    &[(Shape::Tube, [-0.4, 0.4, 0., 3.6, -0.4, 0.4], GOLD, 0.6, PLAIN), (Shape::Ball, [-2.6, 1.4, 2.8, 6., -1.6, 1.6], LEAF, 1., PLAIN), (Shape::Ball, [-1., 2.8, 3.6, 7.2, -1.6, 1.6], LEAF, 1.1, PLAIN), (Shape::Ball, [-1.6, -0.7, 3., 3.9, -2., -1.1], CLAY, 1.4, PLAIN), (Shape::Ball, [0.8, 1.7, 4.4, 5.3, -2., -1.1], CLAY, 1.4, PLAIN)],
    &[(Shape::Box, [-0.2, 0.2, 0., 3.4, -0.2, 0.2], GOLD, 0.7, PLAIN), (Shape::Box, [-2.4, 2.4, 3.4, 5.8, -0.2, 0.2], GOLD, 1., BOARD)],
];
const PROBE: [Thing; 5] = [
    (Shape::Ball, [-2.2, 2.2, 1., 2.2, -2.2, 2.2], SLATE, 1.1, PLAIN),
    (Shape::Box, [-0.9, 0.9, -0.9, 1., -0.9, 0.9], GOLD, 1., PLAIN),
    (Shape::Box, [0.9, 6., -0.15, 0.15, -0.15, 0.15], ROCK, 1., PLAIN),
    (Shape::Box, [-4.6, -0.9, -0.3, 0.1, -0.15, 0.15], ROCK, 1., PLAIN),
    (Shape::Box, [-5.4, -4.4, -0.8, 0.6, -0.5, 0.5], ROCK, 1., PLAIN),
];

/// Our eye: where it is, and how far it's turned to the side and up.
#[derive(Clone, Copy, Default, PartialEq)]
struct Eye {
    at: V,
    yaw: f32,
    pitch: f32,
}

impl Eye {
    /// The ways to the right, up, and ahead.
    fn ways(&self) -> [V; 3] {
        let ((a, b), (c, d)) = (self.yaw.sin_cos(), self.pitch.sin_cos());
        [[b, 0., -a], [-a * c, d, -b * c], [a * d, c, b * d]]
    }
}

fn into(ways: &[V; 3], v: V) -> V {
    ways.map(|w| dot(w, v))
}

fn back(ways: &[V; 3], v: V) -> V {
    std::array::from_fn(|k| ways[0][k] * v[0] + ways[1][k] * v[1] + ways[2][k] * v[2])
}

/// A star: the way to it, and how bright it is.
type Star = (V, f32);

pub struct Art {
    pub cw: i32,
    pub ch: i32,
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<u16>,
    /// The row at which we look straight ahead, and cells for a length of one at a distance of one.
    level: usize,
    focal: f32,
    stars: Vec<Star>,
    /// The sky as it was seen last, and how we were turned then.
    sky: Vec<u16>,
    turned: (f32, f32),
    /// Clawd's planet, as it was drawn last, and how far it had turned then.
    home: Vec<u16>,
    rolled: f32,
    /// A fixed random number for each cell.
    grain: Vec<f32>,
    /// Which words come first.
    first: i64,
    clock: f64,
    tick: i64,
}

impl Art {
    pub fn new(width: i32, height: i32, _bar: i32, seed: u64) -> Self {
        let (cw, ch, cols, rows) = art::fine_grid(width, height, LINES, 10);
        let mut rng = Rng(seed | 1);
        Self {
            cw,
            ch,
            cols,
            rows,
            cells: vec![cell(b' ', 0); cols * rows],
            level: (rows as f32 * LEVEL) as usize,
            // On a narrow display, less is seen at the sides.
            focal: (cols as f32 * 0.9).max(rows as f32 * 3.2),
            stars: (0..4200).map(|_| {
                let (y, a) = (rng.next() * 2. - 1., rng.next() * TAU);
                let r = (1. - y * y).sqrt();
                ([r * a.cos(), y, r * a.sin()], 0.2 + 0.8 * rng.next().powi(4))
            }).collect(),
            sky: Vec::new(),
            turned: (9., 9.),
            home: Vec::new(),
            rolled: -1.,
            grain: (0..cols * rows).map(|_| rng.next()).collect(),
            first: (rng.next() * 1000.) as i64,
            // It starts where there is something to see.
            clock: STAY * f64::from((rng.next() * TOUR.len() as f32).floor()) + f64::from(WAY),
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
        if self.visit().1 > WAY + 3. && tick % 2 == 1 && !self.sky.is_empty() {
            return;
        }
        let eye = self.eye();
        let ways = eye.ways();
        if self.sky.is_empty() || self.turned != (eye.yaw, eye.pitch) || tick % 12 == 0 {
            self.sky(&ways);
            self.turned = (eye.yaw, eye.pitch);
            self.sky.clone_from(&self.cells);
        } else {
            self.cells.copy_from_slice(&self.sky);
        }
        self.orbits(&eye, &ways);
        self.figure();
        self.comet();
        let sun = into(&ways, eye.at.map(|c| -c));
        // From far to near: the sun, the planets and their moons.
        let mut all = self.bodies(&eye, &ways);
        all.push((sun, SUN, 99));
        all.sort_by(|a, b| b.0[2].total_cmp(&a.0[2]));
        for (at, size, kind) in all {
            if kind == 99 {
                self.sun(at);
            } else if kind == NEPTUNE && at[2] < 90. {
                let (whale, _) = self.swims(at);
                if whale[2] > at[2] {
                    self.whale(at);
                    self.globe(at, size, kind, sun, &ways);
                } else {
                    self.globe(at, size, kind, sun, &ways);
                    self.whale(at);
                }
            } else {
                self.globe(at, size, kind, sun, &ways);
            }
        }
        self.probe(sun);
        self.home(sun);
        self.label(&eye, &ways);
        self.talk(&eye, &ways);
    }

    /// The angle something turning at `speed` has reached. Kept small, so it stays exact for weeks.
    fn phase(&self, speed: f64) -> f32 {
        (self.clock * speed % std::f64::consts::TAU) as f32
    }

    /// Which visit it is, and the seconds since we left for it.
    fn visit(&self) -> (i64, f32) {
        ((self.clock / STAY) as i64, (self.clock % STAY) as f32)
    }

    /// What we see on a visit: a planet, or 9 for all of them.
    fn goal(n: i64) -> usize {
        TOUR[n.rem_euclid(TOUR.len() as i64) as usize]
    }

    /// Where a planet is on its way around the sun.
    fn angle(&self, i: usize, clock: f64) -> f32 {
        ((clock / PLANETS[i].year + i as f64 * 0.382 + self.first as f64 * 0.01) % 1.) as f32 * TAU
    }

    fn place(&self, i: usize) -> V {
        let (sin, cos) = self.angle(i, self.clock).sin_cos();
        [cos * PLANETS[i].far, 0., sin * PLANETS[i].far]
    }

    /// How we look at what a visit is for: the planet at the right, and the sun behind it at the left.
    fn shot(&self, n: i64) -> Eye {
        let goal = Self::goal(n);
        let (at, yaw, pitch, place) = if let Some(p) = PLANETS.get(goal) {
            let far = p.size * self.focal / (p.close * self.focal / 346.);
            let place = [far * 0.17, far * 0.05, far];
            // Turned so that the sun is this much to the side for one ahead. It stays so for the whole visit.
            let a = self.angle(goal, (n as f64 + 0.6) * STAY);
            let side = -0.24f32;
            let more = ((place[0] - side * far) / (p.far * (1. + side * side).sqrt())).clamp(-1., 1.).asin() - side.atan();
            let down = ((0.17 * (far + p.far) - place[1]) / p.far).clamp(0.05, 0.42).asin();
            (self.place(goal), (-a.cos()).atan2(-a.sin()) + more, -down, place)
        } else {
            ([0.; 3], n as f32 * 1.9 % TAU, -0.4, [19., 34., 330.])
        };
        let off = back(&Eye { at, yaw, pitch }.ways(), place);
        Eye { at: std::array::from_fn(|k| at[k] - off[k]), yaw, pitch }
    }

    fn eye(&self) -> Eye {
        let (n, t) = self.visit();
        let to = self.shot(n);
        if t >= WAY {
            return to;
        }
        let from = self.shot(n - 1);
        let k = smooth(t / WAY);
        // We rise over the planets on the way.
        let over = (k * PI).sin();
        let turn = (to.yaw - from.yaw + PI).rem_euclid(TAU) - PI;
        let mut at: V = std::array::from_fn(|i| from.at[i] + (to.at[i] - from.at[i]) * k);
        at[1] += 45. * over;
        Eye { at, yaw: from.yaw + turn * k, pitch: from.pitch + (to.pitch - from.pitch) * k - 0.18 * over }
    }

    /// The cell where a place is seen.
    fn seen(&self, p: V) -> (f32, f32) {
        (self.cols as f32 * 0.5 + p[0] / p[2] * self.focal, self.level as f32 - p[1] / p[2] * self.focal * 0.5)
    }

    /// The way through a cell from our eye. Its length ahead is one.
    fn ray(&self, col: usize, row: usize) -> V {
        [(col as f32 + 0.5 - self.cols as f32 * 0.5) / self.focal, (self.level as f32 - row as f32 - 0.5) * 2. / self.focal, 1.]
    }

    /// The cells around a place: columns and rows, from and to.
    fn frame(&self, at: V, wide: f32, high: f32) -> [usize; 4] {
        let (x, y) = self.seen(at);
        let k = self.focal / at[2];
        let cut = |v: f32, most: usize| (v.max(0.) as usize).min(most);
        [cut(x - wide * k, self.cols), cut(x + wide * k + 1., self.cols), cut(y - high * k * 0.5, self.rows), cut(y + high * k * 0.5 + 1., self.rows)]
    }

    /// Writes one character, if it's on the display.
    fn dot(&mut self, char: u8, x: f32, y: f32, color: u16) {
        if x >= 0. && y >= 0. && x < self.cols as f32 && y < self.rows as f32 {
            self.cells[y as usize * self.cols + x as usize] = cell(char, color);
        }
    }

    /// The stars, and the Milky Way.
    fn sky(&mut self, ways: &[V; 3]) {
        let pole = unit([0.35, 0.8, -0.48]);
        let (east, north) = (unit([0.8, -0.35, 0.]), unit([0.35 * 0.48, 0.8 * 0.48, 0.77]));
        for row in 0..self.rows {
            for col in 0..self.cols {
                let i = row * self.cols + col;
                let d = unit(back(ways, self.ray(col, row)));
                let high = dot(d, pole);
                let band = (-high * high * 11.).exp();
                let k = if band < 0.06 { 0. } else {
                    let (x, y) = (dot(d, east), dot(d, north));
                    let dust = noise(x * 7. + 40., y * 7. + high * 9. + 40.);
                    band * (0.09 + 0.55 * (noise(x * 3.1 + 20., y * 3.1 + high * 4. + 20.) * 0.7 + dust * 0.3).powi(2)) * if high.abs() < 0.1 * dust { 0.55 } else { 1. }
                };
                self.cells[i] = if k > 0.02 { tone(SKY, if k > 0.2 { ROSE } else { VIOLET }, k * 1.5, self.grain[i]) } else { cell(b' ', 0) };
            }
        }
        for i in 0..self.stars.len() {
            let (way, light) = self.stars[i];
            let p = into(ways, way);
            if p[2] > 0.3 {
                let (x, y) = self.seen(p);
                let light = light * if light > 0.45 && hash(i as i64, self.tick / 12) > 0.85 { 0.6 } else { 1. };
                let hue = [SLATE, SLATE, GOLD, BLUE][i % 4];
                self.dot(if light > 0.8 { b'*' } else if light > 0.5 { b'+' } else if light > 0.3 { b'\'' } else { b'.' }, x, y, hue + (1.6 + light * 4.9) as u16);
            }
        }
    }

    /// Lines between stars, and what they are to be. Comes on some visits.
    fn figure(&mut self) {
        let (n, t) = self.visit();
        let t = t - 27.;
        if n % 3 != 0 || Self::goal(n) == NEPTUNE || !(0. ..25.).contains(&t) {
            return;
        }
        let (name, points, lines) = FIGURES[((n / 3 + self.first) % FIGURES.len() as i64) as usize];
        let (wide, high) = (46., 17.);
        let (left, top) = (self.cols as f32 * 0.8 - wide * 0.5, self.rows as f32 * 0.075);
        let fade = smooth((25. - t) / 3.);
        let at = |p: (f32, f32)| (left + p.0 * wide, top + p.1 * high);
        for (i, &(a, b)) in lines.iter().enumerate() {
            let drawn = smooth((t - 2. - i as f32 * 0.6) / 1.2);
            let (p, q) = (at(points[a]), at(points[b]));
            let long = ((q.0 - p.0).hypot((q.1 - p.1) * 2.)).max(1.);
            let mark = art::stroke(((q.1 - p.1) * 2.).atan2(q.0 - p.0));
            for s in 2..(long * drawn) as i32 - 1 {
                let k = s as f32 / long;
                self.dot(mark, p.0 + (q.0 - p.0) * k, p.1 + (q.1 - p.1) * k, VIOLET + (1. + 2.6 * fade) as u16);
            }
        }
        for (i, &p) in points.iter().enumerate() {
            let (x, y) = at(p);
            let on = smooth(t / 1.5 - i as f32 * 0.08) * fade;
            self.dot(if i % 3 == 0 { b'*' } else { b'+' }, x, y, SLATE + (1. + 5. * on) as u16);
        }
        let typed = (((t - 8.) * 9.).max(0.) as usize).min(name.len());
        let x = left as i32 + (wide as i32 - name.len() as i32) / 2;
        put(&mut self.cells, self.cols, &name.as_bytes()[..typed], x, (top + high) as i32 + 2, VIOLET + (2. + 3. * fade) as u16);
    }

    /// A comet, whose tail is a sentence. Comes on other visits.
    fn comet(&mut self) {
        let (n, t) = self.visit();
        let k = (t - 24.) / 32.;
        if n % 3 != 1 || Self::goal(n) == NEPTUNE || !(0. ..1.).contains(&k) {
            return;
        }
        let text = TAILS[((n / 3 * 5 + self.first) % TAILS.len() as i64) as usize].as_bytes();
        let long = text.len() as f32 * 2. + 14.;
        let x = self.cols as f32 + 4. - (self.cols as f32 + long + 8.) * k;
        // It bends a little on its way.
        let (wide, top) = (self.cols as f32, self.rows as f32 * 0.06 + 1.5);
        let high = |x: f32| top + 11. * (1. - x / wide).powi(2);
        for i in 0..(long * 1.3) as i32 {
            let (u, px) = (i as f32 / long, x + i as f32);
            let dim = (1. - u * 0.75).max(0.1);
            let letter = (i >= 9 && i % 2 == 1).then(|| text.get((i as usize - 9) / 2)).flatten().filter(|c| **c != b' ');
            if let Some(&c) = letter {
                self.dot(c, px, high(px), if u < 0.12 { GOLD } else { TEAL } + (1.6 + 5. * dim) as u16);
            } else if (9..9 + 2 * text.len() as i32).contains(&i) {
                // It can be read over anything.
                self.dot(b' ', px, high(px), 0);
            }
            if i > 2 {
                let side = (hash(i as i64, self.tick / 4) - 0.5) * (2. + 5. * u);
                let side = side + side.signum();
                if hash(i as i64, 5 + self.tick / 6) < 0.55 * dim {
                    self.dot(if u < 0.3 { b'\'' } else { b'.' }, px, high(px) + side, TEAL + (1. + 3. * dim) as u16);
                }
            }
        }
        for dy in -2..=2i32 {
            for dx in -5..=5i32 {
                let near = glow((dx * dx + 4 * dy * dy) as f32, 3.2);
                if near > 0.12 {
                    self.dot(SOLID[(near * 9.4) as usize], x + dx as f32, high(x) + dy as f32, if near > 0.5 { GOLD } else { TEAL } + (1.5 + near * 5.) as u16);
                }
            }
        }
    }

    /// The ways of the planets, brighter behind each of them, and the stones between Mars and Jupiter.
    fn orbits(&mut self, eye: &Eye, ways: &[V; 3]) {
        const POINTS: usize = 1100;
        let show = |art: &mut Self, p: V, light: f32, hue: u16, mark: u8| {
            let p = into(ways, std::array::from_fn(|k| p[k] - eye.at[k]));
            if p[2] > 3. {
                let (x, y) = art.seen(p);
                art.dot(mark, x, y, hue + (light * 6.9) as u16);
            }
        };
        for (i, p) in PLANETS.iter().enumerate() {
            let now = self.angle(i, self.clock);
            for s in 0..POINTS {
                let behind = s as f32 / POINTS as f32;
                let (sin, cos) = (now - behind * TAU).sin_cos();
                let light = 0.17 + 0.42 * (-behind * 9.).exp();
                show(self, [cos * p.far, 0., sin * p.far], light, if light > 0.3 { p.hue } else { SLATE }, if light > 0.3 { b'-' } else { b'.' });
            }
        }
        let drift = self.phase(0.002);
        for i in 0..520i64 {
            let (a, r, y) = (hash(i, 1) * TAU + drift, 73. + 9. * (hash(i, 2) + hash(i, 3) - 0.5), 3. * (hash(i, 4) - 0.5));
            show(self, [a.cos() * r, y, a.sin() * r], 0.3 + 0.4 * hash(i, 5), ROCK, if hash(i, 6) > 0.8 { b'o' } else { b'.' });
        }
    }

    /// All round things but the sun, as we see them: where, how large, and what. Moons are 10 and more.
    fn bodies(&self, eye: &Eye, ways: &[V; 3]) -> Vec<(V, f32, usize)> {
        let mut all = Vec::with_capacity(20);
        let n = self.visit().0;
        for (i, planet) in PLANETS.iter().enumerate() {
            let at = self.place(i);
            let mut add = |p: V, size: f32, kind: usize| {
                let p = into(ways, std::array::from_fn(|k| p[k] - eye.at[k]));
                // What we pass without a visit doesn't get in our way.
                let size = if Self::goal(n) == i || Self::goal(n - 1) == i { size } else { size * smooth((p[2] - 8.) / 45.) };
                if p[2] > size * 1.5 && size > 0. {
                    all.push((p, size, kind));
                }
            };
            add(at, planet.size, i);
            let moons: &[(f32, f32, f64)] = match i {
                EARTH => &[(5.4, 0.68, 0.05)],
                3 => &[(3., 0.2, 0.11), (4.2, 0.16, 0.06)],
                JUPITER => &[(10.2, 0.45, 0.07), (12.6, 0.4, 0.05), (15.4, 0.6, 0.033), (19., 0.55, 0.02)],
                SATURN => &[(15.5, 0.6, 0.03)],
                URANUS => &[(7.5, 0.35, 0.05)],
                8 => &[(2.9, 0.5, 0.04)],
                _ => &[],
            };
            for (j, &(far, size, speed)) in moons.iter().enumerate() {
                let (sin, cos) = (self.phase(speed) + 2.1 * j as f32).sin_cos();
                add([at[0] + cos * far, 0.16 * far * sin, at[2] + sin * far], size, 10 + j);
            }
        }
        all
    }

    /// The spark, as the sun.
    fn sun(&mut self, at: V) {
        if at[2] < SUN {
            return;
        }
        // Close to it, it would fill the sky.
        let most = self.focal * 0.135;
        let size = most * (1. - (-SUN / at[2] * self.focal / most).exp());
        let (cx, cy) = self.seen(at);
        let (spin, breath, wide) = (self.phase(0.03), 1. + 0.03 * self.phase(0.7).sin(), 3.1);
        let [left, right, high, low] = self.frame(at, size * at[2] / self.focal * wide, size * at[2] / self.focal * wide);
        for row in high..low {
            for col in left..right {
                let (x, y) = ((col as f32 + 0.5 - cx) / size, (row as f32 + 0.5 - cy) * 2. / size);
                let r = x.hypot(y);
                if r > wide {
                    continue;
                }
                let i = row * self.cols + col;
                let (gap, _) = spark(x, y, spin, breath);
                if gap < 0.035 {
                    self.cells[i] = tone(SOLID, if r < 0.62 { GOLD } else { CLAY }, 1.08 - 0.36 * r, self.grain[i]);
                } else {
                    let k = 0.52 * (1. - r / wide).powi(2) + 0.2 * (-gap.max(0.) * 5.).exp();
                    if k > 0.24 || k > 0.1 && self.cells[i] & 127 == 32 {
                        self.cells[i] = tone(SKY, if r < 1.25 { GOLD } else if r < 1.9 { CLAY } else { ROSE }, k, self.grain[i]);
                    }
                }
            }
        }
    }

    /// A planet or a moon.
    fn globe(&mut self, at: V, size: f32, kind: usize, sun: V, ways: &[V; 3]) {
        let hue = PLANETS.get(kind).map_or(SLATE, |p| p.hue);
        let (x, y) = self.seen(at);
        let cells = size / at[2] * self.focal;
        if cells < 0.9 {
            self.dot(if cells > 0.45 { b'o' } else { b'.' }, x, y, hue + 4);
            return;
        }
        // Really, the sun would only light what we can't see.
        let light = unit(std::array::from_fn(|k| unit(std::array::from_fn(|k| sun[k] - at[k]))[k] + [0., 0.05, -1.25][k]));
        // The axis, and what turns around it.
        let tilt = match kind { URANUS => 1.4, SATURN => 0.44, EARTH | 3 => 0.41, NEPTUNE => 0.5, _ => 0.06 };
        let axis = into(ways, [f32::sin(tilt), f32::cos(tilt), 0.]);
        let east = unit(art_cross(axis, if axis[2].abs() > 0.95 { [0., 1., 0.] } else { [0., 0., 1.] }));
        let south = art_cross(east, axis);
        // So many turns while we see everything once. What is to be seen on it faces us when we are there.
        let turns = match kind { JUPITER | SATURN => 5., 8 | 1 => 1., _ => 3. };
        let (all, when) = (STAY * TOUR.len() as f64, TOUR.iter().rposition(|&g| g == kind).unwrap_or(0) as f64 + 0.6);
        let spin = (((self.clock - when * STAY) / all * turns) % 1.) as f32 * TAU - PI / 2.;
        let ring = match kind { SATURN => (1.32, 2.3), URANUS => (1.7, 1.8), _ => (0., 0.) };
        let reach = size * f32::max(1.12, ring.1);
        let [left, right, high, low] = self.frame(at, reach, reach);
        for row in high..low {
            for col in left..right {
                let i = row * self.cols + col;
                let (d, own) = (self.ray(col, row), self.grain[i]);
                let (a, b, c) = (dot(d, d), dot(d, at), dot(at, at) - size * size);
                let root = b * b - a * c;
                let hit = (root > 0.).then(|| (b - root.sqrt()) / a);
                if ring.1 > 0. {
                    let t = dot(at, axis) / dot(d, axis);
                    let p: V = std::array::from_fn(|k| (d[k] * t - at[k]) / size);
                    let r = dot(p, p).sqrt();
                    if t > 0. && (ring.0..ring.1).contains(&r) && hit.is_none_or(|h| t < h) {
                        // Its own shadow falls on the rings, and there is a gap in them.
                        let down = dot(p, light);
                        let off = dot(p, p) - down * down;
                        let dark = down < 0. && off < 1.;
                        let bands = 0.5 + 0.5 * noise(r * 21., 3.);
                        let gap = kind == SATURN && (1.93..2.02).contains(&r);
                        if !gap {
                            self.cells[i] = tone(SOLID, if r < 1.55 { ROCK } else { hue }, if dark { 0.13 } else if kind == SATURN { 0.28 + 0.5 * bands } else { 0.3 }, own);
                        }
                        continue;
                    }
                }
                let Some(t) = hit else {
                    // Air around some of them.
                    let off = (dot(at, at) - b * b / a).max(0.).sqrt() / size;
                    if matches!(kind, 1 | EARTH | NEPTUNE) && off < 1.12 && cells > 8. && dot(unit(std::array::from_fn(|k| d[k] * b / a - at[k])), light) > 0. {
                        self.cells[i] = tone(SKY, if kind == 1 { GOLD } else { TEAL }, 0.34, own);
                    }
                    continue;
                };
                let n: V = std::array::from_fn(|k| (d[k] * t - at[k]) / size);
                let own_way = [dot(n, east), dot(n, axis), dot(n, south)];
                let p = turn(own_way, spin);
                let day = (dot(n, light) + 0.08).max(0.);
                let (hue, mut k, town) = skin(kind, p, hue);
                k *= 0.07 + 0.95 * day.powf(0.8);
                // Saturn's rings throw a shadow on it.
                if kind == SATURN && (0.02..0.2).contains(&(own_way[1] * -light[1].signum() + 0.02)) {
                    k *= 0.6;
                }
                self.cells[i] = if town && day < 0.16 && hash((p[0] * 24.).floor() as i64 * 99 + (p[1] * 24.).floor() as i64, (p[2] * 24.).floor() as i64) > 0.72 { cell(b':', GOLD + 5) } else { tone(SOLID, hue, k.clamp(0.115, 1.), own) };
            }
        }
    }

    /// Where the whale is: it goes around Neptune like a moon. And the way ahead of it.
    fn swims(&self, neptune: V) -> (V, V) {
        let a = self.phase(0.085) + 3.;
        let (sin, cos) = a.sin_cos();
        let far = 10.5;
        ([neptune[0] + far * cos, neptune[1] + 1.1 + 1.5 * sin, neptune[2] + far * sin], unit([-sin, 0.16 * cos, cos]))
    }

    fn whale(&mut self, neptune: V) {
        const SCALE: f32 = 0.24;
        let (at, ahead) = self.swims(neptune);
        let side = unit([-ahead[2], 0., ahead[0]]);
        let up = art_cross(side, ahead);
        let up = if up[1] < 0. { up.map(|c| -c) } else { up };
        let own = |d: V| [dot(d, ahead) / SCALE, dot(d, up) / SCALE, dot(d, side) / SCALE];
        let o = own(at.map(|c| -c));
        let beat = self.phase(1.);
        let [left, right, high, low] = self.frame(at, 18. * SCALE, 10. * SCALE);
        for row in high..low {
            for col in left..right {
                let d = own(self.ray(col, row));
                let Some((from, _)) = art::enter(Shape::Box, &[-18., 14.5, -7., 8., -9., 9.], o, d) else { continue };
                let Some((t, n)) = house::strike(o, d, (from, at[2] + 5.), beat) else { continue };
                let p = along(o, d, t);
                let eye = (p[0] - 8.6).hypot(p[1] - 0.2);
                let k = 0.38 + 0.3 * n[1].max(0.) + 0.12 * n[0].max(0.) + if p[1] < -1.3 && p[0] > -7. { 0.3 } else { 0. };
                let i = row * self.cols + col;
                self.cells[i] = if eye < 0.7 { cell(b' ', 0) } else { tone(SOLID, BLUE, if eye < 1.3 { 0.9 } else { k.min(0.82) }, self.grain[i]) };
            }
        }
    }

    /// Draws solid things that stand at a place, leaning to the left by `lean` and turned by `yaw`.
    fn things(&mut self, parts: &[Thing], at: V, (lean, yaw): (f32, f32), size: f32, reach: f32, light: impl Fn(V) -> f32) {
        let (sin, cos) = lean.sin_cos();
        let own = |v: V| turn([v[0] * cos + v[1] * sin, v[1] * cos - v[0] * sin, v[2]], -yaw).map(|c| c / size);
        let o = own(at.map(|c| -c));
        let [left, right, high, low] = self.frame(at, reach * size, reach * size);
        for row in high..low {
            for col in left..right {
                let d = own(self.ray(col, row));
                let Some((t, n, part)) = meet(parts.iter(), o, d) else { continue };
                let (i, p) = (row * self.cols + col, along(o, d, t));
                let n = turn(n, yaw);
                let n = [n[0] * cos - n[1] * sin, n[1] * cos + n[0] * sin, n[2]];
                let on_flag = part.4 == FLAG && spark((p[0] - 2.6) / 1.25, (6.5 - p[1]) / 1.25, 0., 1.).0 < 0.08;
                self.cells[i] = if part.2 == 0 { cell(b' ', 0) } else {
                    let k = if part.4 == SHINES { 0.9 } else if on_flag { 0.95 } else { light(n) * part.3 };
                    tone(SOLID, if on_flag { GOLD } else { part.2 }, k.clamp(0.16, 1.), self.grain[i])
                };
            }
        }
    }

    /// An old probe that passes by and sends something. Comes on the remaining visits.
    fn probe(&mut self, sun: V) {
        let (n, t) = self.visit();
        let k = (t - 24.) / 32.;
        if n % 3 != 2 || Self::goal(n) == NEPTUNE || !(0. ..1.).contains(&k) {
            return;
        }
        let at = [-9. + 47. * k, 19.5 + 2. * k, 75.];
        let light = unit(std::array::from_fn(|k| unit(sun)[k] + [0., 0.2, -0.7][k]));
        self.things(&PROBE, at, (0.35 + 0.1 * self.phase(0.2).sin(), self.phase(0.1)), 0.62, 7., |n| 0.25 + 0.75 * dot(n, light).max(0.));
        let text = RADIO[((n / 3 * 4 + self.first) % RADIO.len() as i64) as usize];
        let s = t - 29.;
        if (0. ..11.).contains(&s) {
            let (x, y) = self.seen(at);
            say(&mut self.cells, self.cols, text, ((s * 12.) as usize).min(text.len()), x as i32 - text.len() as i32 / 2, y as i32 + 6, TEAL + 6);
        }
        // Rings of radio.
        let (x, y) = self.seen(at);
        if self.clock % 3. < 1.2 {
            let r = 3. + (self.clock % 3.) as f32 * 4.;
            self.dot(b'(', x - r - 3., y - 1., TEAL + 4);
            self.dot(b')', x + r + 3., y - 1., TEAL + 4);
        }
    }

    /// How far Clawd's planet has turned. It walks while we are on our way.
    fn rolls(&self) -> f32 {
        let (n, t) = self.visit();
        // Each walk ends between two things.
        let part = TAU / THINGS.len() as f32;
        ((n % THINGS.len() as i64) as f32 + smooth(t / (WAY + 3.)) + 0.5) * part
    }

    /// Clawd's planet with what stands on it, and Clawd.
    fn home(&mut self, sun: V) {
        let light = unit(std::array::from_fn(|k| unit(std::array::from_fn(|k| sun[k] - HOME[k]))[k] + [-0.15, 0.35, -0.55][k]));
        let roll = self.rolls();
        let part = TAU / THINGS.len() as f32;
        let lean = |i: usize| (roll - i as f32 * part + PI).rem_euclid(TAU) - PI;
        let foot = |a: f32, far: f32| [HOME[0] - a.sin() * far, HOME[1] + a.cos() * far, HOME[2]];
        let [left, right, high, low] = self.frame(HOME, ROUND * 1.1, ROUND * 1.1);
        if roll != self.rolled || self.tick % 18 == 0 || self.home.is_empty() {
            self.rolled = roll;
            self.home.clear();
            let (sin, cos) = roll.sin_cos();
            let lamp = foot(lean(0), ROUND + 7.);
            for row in high..low {
                for col in left..right {
                    let d = self.ray(col, row);
                    let (a, b) = (dot(d, d), dot(d, HOME));
                    let root = b * b - a * (dot(HOME, HOME) - ROUND * ROUND);
                    if root <= 0. {
                        self.home.push(0);
                        continue;
                    }
                    let t = (b - root.sqrt()) / a;
                    let n: V = std::array::from_fn(|k| (d[k] * t - HOME[k]) / ROUND);
                    // Its ground turns with it.
                    let p = [n[0] * cos + n[1] * sin, n[1] * cos - n[0] * sin, n[2]];
                    let bump = |p: V| noise(p[0] * 9. + 30., p[1] * 9. + p[2] * 5. + 30.) + 0.4 * noise(p[0] * 23. + 50., p[1] * 23. + p[2] * 17. + 50.);
                    let here = bump(p);
                    let (e, lx) = (0.05, here - bump([p[0] + 0.05, p[1], p[2]]));
                    let lean = unit([n[0] + lx * 0.045 / e, n[1] + (here - bump([p[0], p[1] + e, p[2]])) * 0.045 / e, n[2]]);
                    let hole = smooth((0.42 - noise(p[0] * 4.2 + 60., p[1] * 4.2 + p[2] * 3. + 60.)) * 7.);
                    let to: V = std::array::from_fn(|k| lamp[k] - d[k] * t);
                    let warm = 0.75 * (dot(lean, unit(to)) + 0.1).max(0.) / (1. + dot(to, to) / 90.);
                    let k = (0.25 + 0.55 * dot(lean, light).max(0.)) * (1. - 0.45 * hole) + warm;
                    let own = self.grain[row * self.cols + col];
                    self.home.push(tone(SOLID, if warm > 0.2 + own * 0.12 { GOLD } else { ROCK }, k.clamp(0.13, 0.8), own));
                }
            }
        }
        // What is behind Clawd first.
        let shade = |n: V| 0.27 + 0.62 * dot(n, light).max(0.) + 0.1 * (-n[2]).max(0.);
        let mut cells = self.home.iter();
        for row in high..low {
            for (col, &c) in (left..right).zip(&mut cells) {
                if c != 0 {
                    self.cells[row * self.cols + col] = c;
                }
            }
        }
        for (i, parts) in THINGS.iter().enumerate() {
            let a = lean(i);
            if a.abs() < 1.25 {
                self.things(parts, foot(a, ROUND - 0.25), (a, 0.), 1., 9., shade);
                if parts.iter().any(|p| p.4 == BOARD) && a.abs() < 0.5 {
                    let (x, y) = self.seen(foot(a, ROUND + 4.4));
                    for (j, c) in b"  H O M E  ".iter().enumerate() {
                        self.dot(*c, x - 5. + j as f32, y - ((j as f32 - 5.) * a * 0.5).round(), CLAY + 5);
                    }
                }
            }
        }
        // It walks to the right, and then looks at what there is to see.
        let (n, t) = self.visit();
        let walks = smooth(t * 2.) * smooth((WAY + 2. - t) * 2.);
        let look = [-0.55, -0.3, 0.25, -0.65, 0.1][(hash(n * 31 + (t / 9.) as i64, 9) * 5.) as usize];
        let yaw = look * (1. - walks) - 1.05 * walks;
        let wave = if self.says().is_some_and(|s| !s.0) { 0.5 + 0.5 * self.phase(6.).sin() } else { 0. };
        let crab = art::crab(CLAY, (0.2, 0.2 + wave), (walks > 0.1).then(|| self.phase(8.)), self.clock % 5.3 < 0.2);
        self.things(&crab, foot(0., ROUND + 0.25), (0., yaw), SIZE, 8., |n| 0.5 + 0.45 * dot(n, light).max(0.) + 0.12 * (-n[2]).max(0.));
    }

    /// What a planet is called, and something about it.
    fn label(&mut self, eye: &Eye, ways: &[V; 3]) {
        let (n, t) = self.visit();
        let (goal, s) = (Self::goal(n), t - WAY - 1.);
        if !(0. ..39.).contains(&s) {
            return;
        }
        let pick = ((n / TOUR.len() as i64 + self.first) % 4) as usize;
        let (name, text, at, under) = match PLANETS.get(goal) {
            Some(p) => (p.name, p.says[pick], self.place(goal), p.close * self.focal / 346. * 0.5 * if goal == SATURN { 1.45 } else { 1. } + 3.),
            None => ("THE SOLAR SYSTEM", ALL[((n + self.first) % 4) as usize], [0.; 3], self.rows as f32 * 0.37),
        };
        let (x, y) = self.seen(into(ways, std::array::from_fn(|k| at[k] - eye.at[k])));
        let (x, y) = (x as i32, (y + under) as i32);
        let wide: Vec<u8> = name.bytes().flat_map(|c| [c, b' ']).collect();
        let dim = if s > 37.5 { 2 } else { 0 };
        let typed = ((s * 14.) as usize).min(wide.len());
        put(&mut self.cells, self.cols, &wide[..typed], x - wide.len() as i32 / 2, y, GOLD + 5 - dim);
        let typed = (((s - 1.5) * 22.).max(0.) as usize).min(text.len());
        put(&mut self.cells, self.cols, &text.as_bytes()[..typed], x - text.len() as i32 / 2, y + 2, SLATE + 5 - dim);
    }

    /// If it's the whale who talks, what is said, and for how long already.
    fn says(&self) -> Option<(bool, &'static str, f32)> {
        let (n, t) = self.visit();
        let alone = |k: i64| ALONE[((2 * n + k) * 7 + self.first).rem_euclid(ALONE.len() as i64) as usize];
        if Self::goal(n) == NEPTUNE {
            let i = ((t - 24.) / (LINE + 0.6)).floor();
            let text = TALKS[((n / TOUR.len() as i64 + self.first) % TALKS.len() as i64) as usize].get(i as usize).filter(|_| i >= 0.)?;
            let t = t - 24. - i * (LINE + 0.6);
            return (t < LINE).then_some((i != 1., text, t));
        }
        [(18., alone(0)), (47., alone(1))].into_iter().find(|(from, _)| (*from..from + LINE).contains(&t)).map(|(from, text)| (false, text, t - from))
    }

    fn talk(&mut self, eye: &Eye, ways: &[V; 3]) {
        let Some((whale, text, t)) = self.says() else { return };
        let n = ((t * 22.) as usize).min(text.len());
        if n == 0 {
            return;
        }
        let (at, color) = if whale {
            let neptune = self.place(NEPTUNE);
            let (at, _) = self.swims(into(ways, std::array::from_fn(|k| neptune[k] - eye.at[k])));
            ([at[0], at[1] + 2.9, at[2]], BLUE + 5)
        } else {
            ([HOME[0], HOME[1] + ROUND + 5.2, HOME[2]], GOLD + 6)
        };
        let (x, y) = self.seen(at);
        say(&mut self.cells, self.cols, text, n, x as i32 - text.len() as i32 / 2, y as i32, color);
    }
}

fn art_cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// What a place on a planet looks like: its hue, how light it is, and if there can be towns. `p` is on a ball of
/// size one that turns around y.
fn skin(kind: usize, p: V, hue: u16) -> (u16, f32, bool) {
    let rough = |f: f32| 0.5 * (noise(p[0] * f + 20., p[1] * f + 20.) + noise(p[2] * f + 50., (p[1] + p[0] * 0.5) * f + 50.));
    match kind {
        1 => (GOLD, 0.66 + 0.3 * (p[1] * 9. + 5. * rough(2.2)).sin() * 0.6, false),
        EARTH => {
            let (land, clouds) = (rough(2.6) + 0.25 * rough(6.) - 0.6, rough(4.1) + 0.3 * (p[1] * 7. + 3. * rough(3.)).sin());
            if p[1].abs() > 0.9 || clouds > 0.74 { (SLATE, 1., false) } else if land > 0. { (if rough(5.) > 0.58 { GOLD } else { LEAF }, 0.85 + land, true) } else { (BLUE, 0.52, false) }
        }
        3 => if p[1] > 0.9 { (SLATE, 1., false) } else { (CLAY, 0.45 + 0.55 * rough(3.4), false) },
        JUPITER => {
            // Its storm has a shape one knows.
            let round = p[2].atan2(p[0]);
            let (x, y) = (round / 0.5, (p[1] + 0.12) / 0.36);
            if x.hypot(y) < 1.15 {
                return if spark(x, y, 0.3, 1.).0 < 0.05 { (CLAY, 1.25, false) } else { (ROCK, 0.36, false) };
            }
            let band = (p[1] * 13. + 1.9 * rough(5.)).sin();
            (if band > 0.25 { GOLD } else if band > -0.55 { CLAY } else { ROCK }, 0.66 + 0.24 * band, false)
        }
        SATURN => (GOLD, 0.62 + 0.16 * (p[1] * 15. + rough(3.)).sin(), false),
        URANUS => (TEAL, 0.74 + 0.07 * (p[1] * 7.).sin(), false),
        NEPTUNE => (BLUE, 0.52 + 0.2 * (p[1] * 9. + 3. * rough(2.5)).sin() + if rough(6.) > 0.68 { 0.3 } else { 0. }, false),
        8 => {
            // And this one has a heart.
            let (x, y) = (p[2].atan2(p[0]) / 0.75, p[1] / 0.6 + 0.1);
            let heart = (x * x + y * y - 0.55).powi(3) - x * x * y.powi(3) < 0.;
            if heart { (ROSE, 1.05, false) } else { (ROCK, 0.5 + 0.35 * rough(4.), false) }
        }
        _ => {
            let holes = smooth((rough(5.5) - 0.42) * 6.);
            (hue, 0.42 + 0.45 * holes + 0.1 * rough(13.), false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_journey_stays_in_range() {
        for (w, h) in [(1920, 1080), (1366, 768), (100, 100), (3840, 2160)] {
            let mut art = Art::new(w, h, 48, 42);
            let (mut goals, mut words) = ([false; 10], std::collections::HashSet::new());
            for i in 0..if w == 1366 { 2_700 } else { 300 } {
                art.step(0.25);
                assert!(art.cells.iter().all(|&c| (32..127).contains(&(c & 127)) && usize::from(c >> 7) < COLORS.len()), "{i}");
                goals[Art::goal(art.visit().0)] = true;
                words.extend(art.says().map(|s| s.1));
                let eye = art.eye();
                // We never fly into the sun.
                assert!(dot(eye.at, eye.at).sqrt() > SUN * 1.5, "{i}");
            }
            assert!(w != 1366 || goals == [true; 10] && words.len() > 15, "{goals:?} {}", words.len());
        }
    }

    #[test]
    fn lines_are_short() {
        assert!(ALONE.iter().chain(TALKS.iter().flatten()).chain(&TAILS).chain(&RADIO).chain(&ALL).chain(PLANETS.iter().flat_map(|p| &p.says)).all(|t| t.is_ascii() && t.len() <= 50));
    }
}
