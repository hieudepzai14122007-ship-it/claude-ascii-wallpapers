//! The Merge Line: a railway at night whose tracks are a git graph. `main` runs into the distance, a branch
//! leaves it by one switch and comes back by another, and a pull request is a train that waits there at a
//! signal: open is green, merged is purple, closed is red. Forks come over the bridge from the next town.
//! Clawd is the signalman, with Claude Code on the balcony. The view stands still, so what each cell sees is
//! worked out once; only the light on it changes. x is to the right, y up, z ahead along the line.

use crate::art::{self, BODY, Rng, cell, clawd, put, spark};

/// 0xRRGGBB: night, stone in five, lamplight in four, then green, purple, red and gold in three each, and light.
pub const COLORS: [u32; 25] = [
    0x0e0d0c, 0x1d1b1a, 0x2d2a28, 0x46423e, 0x6b655e, 0xa39a8d, 0x35261c, 0x60402d, 0x986446, 0xcf9266, 0x193321, 0x2f7d46,
    0x56d978, 0x2d2145, 0x7350b8, 0xb088ff, 0x401a18, 0xa03832, 0xff6157, 0x3b301d, 0x7c6436, 0xcba75f, 0xd97757, 0xf3b67e, 0xfff1dd,
];
const STONE: u16 = 1;
const WARM: u16 = 6;
const GREEN: u16 = 10;
const PURPLE: u16 = 13;
const RED: u16 = 16;
const GOLD: u16 = 19;
const CLAY: u16 = 22;
const PEACH: u16 = 23;
const CREAM: u16 = 24;

/// Our eyes, how far we look to the left and down (radians), and how much we see.
const EYE: V = [8.2, 5.4, 0.];
const LEFT: f32 = 0.68;
const DOWN: f32 = 0.25;
const ZOOM: f32 = 1.15;
/// From main to the branch, where they meet, and where a train waits.
const GAP: f32 = 2.8;
const JOINT: f32 = 5.5;
const STOP: f32 = 12.;
const SIGNAL: V = [-4.4, 0., 10.8];
/// The lamps along main, each with a commit. The first one is the newest.
const LAMPS: [f32; 4] = [8.6, 13., 18.6, 27.];
const TICKS: f64 = 8.;

#[derive(Clone, Copy, PartialEq, Debug)]
enum End {
    Merged,
    Closed,
    /// Merged, but another train was on the line.
    Conflict,
}
use End::*;

struct Task {
    prompt: &'static str,
    branch: &'static str,
    commits: [&'static str; 2],
    title: &'static str,
    review: &'static str,
    end: End,
    fork: bool,
    line: &'static str,
}

#[allow(clippy::too_many_arguments)]
const fn task(
    prompt: &'static str, branch: &'static str, commits: [&'static str; 2], title: &'static str, review: &'static str, end: End,
    fork: bool, line: &'static str,
) -> Task {
    Task { prompt, branch, commits, title, review, end, fork, line }
}

const TASKS: [Task; 14] = [
    task("the login button does nothing", "login", ["add button", "wire it up"], "Make the button work", "LGTM", Merged, false, "It does something now."),
    task("rewrite it all this weekend", "rewrite", ["wip", "wip again"], "Rewrite everything", "maybe smaller?", Closed, false, "It was a good weekend, though."),
    task("fix that bug in their parser", "empty", ["add test", "make it pass"], "Handle empty files", "nice catch", Merged, true, "Nobody had tried nothing."),
    task("fix the typo in the readme", "typo", ["fix typo", "fix the fix"], "Fix a typo", "LGTM", Merged, false, "One letter. Two commits."),
    task("merge my branch, quickly", "line-7", ["edit line 7", "edit it back"], "Change line 7", "so did we", Conflict, false, "After you. No, after you."),
    task("finish that old branch", "final", ["final", "final final"], "The final version", "is this the last one?", Merged, false, "It was not the last one."),
    task("send them our fix too", "same-bug", ["fix it", "explain it"], "Fix the same bug", "fixed this morning!", Closed, true, "Late by an hour. Still good news."),
    task("it works on my machine", "machine", ["pin versions", "ship it"], "Works on my machine", "mine too, now", Merged, false, "So we shipped the machine."),
    task("clean up the history", "tidy", ["oops", "undo oops"], "Tidy the history", "LGTM", Merged, false, "Forced, but with a lease. I'm polite."),
    task("add a clock to the clock", "clock", ["add clock", "sync clocks"], "Add a second clock", "do we need this?", Closed, false, "We did not. I liked it anyway."),
    task("add a dark mode to their app", "dark", ["make it dark", "darker"], "Add a dark mode", "yes please", Merged, true, "It came a long way. In the dark."),
    task("delete the dead code", "spring", ["cut 900", "cut 200 more"], "Remove 1,100 lines", "LGTM!!", Merged, false, "The lightest train we ever ran."),
    task("get the release out", "release", ["version 2.0", "changelog"], "Release 2.0", "main moved again", Conflict, false, "Main moved. So did we."),
    task("update one dependency", "bump", ["bump one", "bump the rest"], "Bump 1 dependency", "why 40 files?", Merged, false, "One came with 39 friends."),
];
const LOG: [&str; 4] = ["fix typo", "tests, finally", "remove old tests", "first commit"];
const VERBS: [&str; 8] = ["Shunting", "Coupling", "Signalling", "Steaming", "Pondering", "Whistling", "Rolling", "Switching"];

/// When, in seconds after the prompt: it's sent, the train leaves, the commits, it's pushed, the pull request
/// opens, the train is there, what becomes of it, and the next one.
const SENT: f32 = 3.;
const LEAVE: f32 = 5.;
const COMMITS: [f32; 2] = [8., 12.];
const PUSH: f32 = 15.5;
const OPEN: f32 = 18.;
const ARRIVE: f32 = 25.;
const REVIEW: f32 = 32.;
const DECIDE: f32 = 37.;
/// With a conflict: they meet, one backs up, and then it's decided.
const MEET: f32 = 38.;
const YIELD: f32 = 45.;
const LATER: f32 = 53.;
const NIGHTLY: f32 = 60.;
const NEXT: f32 = 86.;

type V = [f32; 3];

fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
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

fn smooth(k: f32) -> f32 {
    let k = k.clamp(0., 1.);
    k * k * (3. - 2. * k)
}

/// Where the tracks are across, for a place along them.
fn main_x(z: f32) -> f32 {
    -0.012 * (z - 24.).max(0.).powi(2)
}

fn branch_x(z: f32) -> f32 {
    main_x(z) - GAP * smooth((z - JOINT) / 6.) * (1. - smooth((z - 38.) / 9.))
}

fn siding_x(z: f32) -> f32 {
    branch_x(z) - 5. * smooth((z - 22.5) / 8.)
}

fn fork_at(k: f32) -> [f32; 2] {
    let (a, b, c, d) = ([-56., 27.], [-27., 26.], [-GAP, 24.], [-GAP, 13.5]);
    let n = 1. - k;
    std::array::from_fn(|i| n * n * n * a[i] + 3. * n * n * k * b[i] + 3. * n * k * k * c[i] + k * k * k * d[i])
}

fn river(z: f32) -> f32 {
    -25. + 1.5 * (z * 0.12).sin() - 0.12 * (z - 24.)
}

/// A way for trains, as points that are `STEP` apart, in the direction they go.
struct Route(Vec<[f32; 2]>);
const STEP: f32 = 0.2;

impl Route {
    fn new(points: impl Iterator<Item = [f32; 2]>) -> Self {
        let mut out: Vec<[f32; 2]> = Vec::new();
        for p in points {
            while let Some(&q) = out.last() {
                let d = (p[0] - q[0]).hypot(p[1] - q[1]);
                if d < STEP {
                    break;
                }
                out.push([q[0] + (p[0] - q[0]) * STEP / d, q[1] + (p[1] - q[1]) * STEP / d]);
            }
            if out.is_empty() {
                out.push(p);
            }
        }
        Self(out)
    }

    fn long(&self) -> f32 {
        (self.0.len() - 2) as f32 * STEP
    }

    /// The place at a distance from the start, and which way the track goes there.
    fn at(&self, d: f32) -> ([f32; 2], [f32; 2]) {
        let k = (d / STEP).clamp(0., (self.0.len() - 2) as f32 - 0.01);
        let (i, f) = (k as usize, k.fract());
        let (a, b) = (self.0[i], self.0[i + 1]);
        ([a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f], [(b[0] - a[0]) / STEP, (b[1] - a[1]) / STEP])
    }
}

/// From the world to the cells and back.
#[derive(Clone, Copy)]
struct View {
    cols: i32,
    rows: i32,
    /// Cells to one length at a distance of one, across and down.
    wide: f32,
    high: f32,
    right: V,
    up: V,
    ahead: V,
}

impl View {
    /// The cell where a point is seen, with its fraction, and how far away it is.
    fn seen(&self, p: V) -> (f32, f32, f32) {
        let d = sub(p, EYE);
        let far = dot(d, self.ahead).max(0.1);
        (self.cols as f32 * 0.5 + dot(d, self.right) / far * self.wide, self.rows as f32 * 0.5 - dot(d, self.up) / far * self.high, far)
    }

    fn ray(&self, col: i32, row: i32) -> V {
        let (x, y) = ((col as f32 + 0.5 - self.cols as f32 * 0.5) / self.wide, (self.rows as f32 * 0.5 - row as f32 - 0.5) / self.high);
        std::array::from_fn(|k| self.ahead[k] + self.right[k] * x + self.up[k] * y)
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && x < self.cols && y < self.rows).then(|| (y * self.cols + x) as usize)
    }

    /// Calls `draw` with each cell on the way from a to b: its index, a stroke that fits, and the place.
    fn line(&self, a: V, b: V, mut draw: impl FnMut(usize, u8, f32, V)) {
        let (p, q) = (self.seen(a), self.seen(b));
        let (dx, dy) = (q.0 - p.0, q.1 - p.1);
        let n = (dx.abs().max(dy.abs()) * 1.5).clamp(1., 900.) as i32;
        for i in 0..=n {
            let k = i as f32 / n as f32;
            let at: V = std::array::from_fn(|j| a[j] + (b[j] - a[j]) * k);
            let (x, y, far) = self.seen(at);
            let char = if dy.abs() > dx.abs() * 1.6 {
                b'|'
            } else if dy.abs() > dx.abs() * 0.36 {
                if dx * dy > 0. { b'\\' } else { b'/' }
            } else {
                b"\"-_"[((y - y.floor()) * 3.) as usize % 3]
            };
            if let Some(i) = self.index(x.floor() as i32, y.floor() as i32) {
                draw(i, char, far, at);
            }
        }
    }

    /// Calls `draw` with each cell that sees a block.
    fn block(&self, b: &Block, mut draw: impl FnMut(usize, Hit)) {
        let side = [-b.way[1], b.way[0]];
        let (mut left, mut right, mut top, mut low) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for k in 0..8 {
            let (a, s) = (if k & 1 == 0 { b.long } else { -b.long }, if k & 2 == 0 { b.half } else { -b.half });
            let y = if k & 4 == 0 { b.at[1] } else { b.at[1] + b.high };
            let (x, y, _) = self.seen([b.at[0] + b.way[0] * a + side[0] * s, y, b.at[2] + b.way[1] * a + side[1] * s]);
            (left, right, top, low) = (left.min(x), right.max(x), top.min(y), low.max(y));
        }
        let from = [EYE[0] - b.at[0], EYE[1] - b.at[1], EYE[2] - b.at[2]];
        let flat = |v: V| [v[0] * b.way[0] + v[2] * b.way[1], v[1], v[0] * side[0] + v[2] * side[1]];
        let eye = flat(from);
        for row in (top as i32).max(0)..=(low as i32).min(self.rows - 1) {
            for col in (left as i32).max(0)..=(right as i32).min(self.cols - 1) {
                let ray = self.ray(col, row);
                let d = flat(ray);
                let cut = |k: usize, low: f32, high: f32| {
                    let d = if d[k].abs() < 1e-5 { 1e-5 } else { d[k] };
                    let (a, b) = ((low - eye[k]) / d, (high - eye[k]) / d);
                    (a.min(b), a.max(b))
                };
                let (a, y, s) = (cut(0, -b.long, b.long), cut(1, 0., b.high), cut(2, -b.half, b.half));
                let (t, out) = (a.0.max(y.0).max(s.0), a.1.min(y.1).min(s.1));
                if t < 0.2 || t > out {
                    continue;
                }
                let p: V = std::array::from_fn(|k| eye[k] + d[k] * t);
                let (face, normal) = if t == s.0 {
                    let n = p[2].signum();
                    (Face::Side, [side[0] * n, 0., side[1] * n])
                } else if t == a.0 {
                    let n = p[0].signum();
                    (if n > 0. { Face::Front } else { Face::Back }, [b.way[0] * n, 0., b.way[1] * n])
                } else {
                    (Face::Top, [0., 1., 0.])
                };
                let at = std::array::from_fn(|k| EYE[k] + ray[k] * t);
                // Lines along the edges, one cell thick.
                let (e, tall) = (t / self.wide * 1.1, t / self.high * 1.05);
                let edge = match face {
                    Face::Side => p[1] > b.high - tall || b.long - p[0].abs() < e * 0.9,
                    Face::Top => false,
                    _ => p[1] > b.high - tall || b.half - p[2].abs() < e * 0.9,
                };
                draw((row * self.cols + col) as usize, Hit { far: t, face, at, normal, along: p[0], up: p[1], across: p[2], edge });
            }
        }
    }
}

/// A box on the ground that looks along `way`; the sizes along and across are halves.
struct Block {
    at: V,
    way: [f32; 2],
    long: f32,
    half: f32,
    high: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Face {
    Front,
    Back,
    Side,
    Top,
}

struct Hit {
    far: f32,
    face: Face,
    at: V,
    normal: V,
    along: f32,
    up: f32,
    across: f32,
    edge: bool,
}

/// What one cell sees when nothing moves in front of it.
#[derive(Clone, Copy)]
struct Spot {
    at: V,
    normal: V,
    far: f32,
    /// How bright it is at night, how much of a lamp's light it throws back, and what the still lamps do.
    dim: f32,
    shine: f32,
    lamp: f32,
    /// 0 is ground: the more light, the more of it is seen.
    char: u8,
    /// A colour of its own, if it isn't 0.
    own: u16,
}

/// What a train's light does, and where it is.
#[derive(Clone, Copy)]
struct Beam {
    at: V,
    way: [f32; 2],
}

#[derive(Clone, Copy, PartialEq)]
enum Way {
    Main,
    Branch,
    Siding,
    Fork,
    /// Main, the wrong way round.
    Wrong,
}

#[derive(Clone, Copy)]
struct Train {
    way: Way,
    /// How far its nose is along the route.
    nose: f32,
    /// What is written on the wagons.
    signs: [&'static str; 2],
    color: u16,
}

pub struct Art {
    pub cw: i32,
    pub ch: i32,
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<u16>,
    far: Vec<f32>,
    view: View,
    spots: Vec<Spot>,
    routes: [Route; 5],
    /// From the signal to the end of every route.
    rest: f32,
    task: usize,
    number: u32,
    /// The commits on main and the pull requests before this one, newest first.
    log: [(u32, String); 4],
    done: [(u32, usize); 3],
    logged: bool,
    verb: &'static str,
    /// Seconds since the prompt.
    at: f32,
    clock: f64,
    tick: i64,
    rng: Rng,
}

impl Art {
    pub fn new(width: i32, height: i32, _bar: i32, seed: u64) -> Self {
        let (cw, ch, cols, rows) = art::grid(width, height);
        let mut rng = Rng(seed | 1);
        let ((a, b), (c, d)) = (LEFT.sin_cos(), DOWN.sin_cos());
        let high = ZOOM * rows as f32;
        let view = View {
            cols: cols as i32,
            rows: rows as i32,
            wide: high * ch as f32 / cw as f32,
            high,
            right: [b, 0., a],
            up: [-a * c, d, b * c],
            ahead: [-a * d, -c, b * d],
        };
        let along = |from: f32, x: fn(f32) -> f32| Route::new((0..).map(move |i| from - i as f32 * 0.1).take_while(|&z| z > -14.).map(move |z| [x(z), z]));
        let fork = (0..400).map(|i| fork_at(i as f32 / 400.)).chain((0..275).map(|i| 13.5 - i as f32 * 0.1).map(|z| [branch_x(z), z]));
        let wrong = (0..900).map(|i| -14. + i as f32 * 0.1).map(|z| [main_x(z), z]);
        let routes = [along(95., main_x), along(74., branch_x), along(46., siding_x), Route::new(fork), Route::new(wrong)];
        let rest = routes[1].0.iter().rev().take_while(|p| p[1] < STOP).count() as f32 * STEP;
        let mut art = Self {
            cw,
            ch,
            cols,
            rows,
            cells: vec![0; cols * rows],
            far: vec![0.; cols * rows],
            view,
            spots: Vec::with_capacity(cols * rows),
            routes,
            rest,
            task: 0,
            number: 42,
            log: std::array::from_fn(|i| (i as u32 * 7 + 3, LOG[i].into())),
            done: [(0, 0); 3],
            logged: true,
            verb: VERBS[0],
            at: NEXT - 3.,
            clock: 0.,
            tick: -1,
            rng: Rng(1),
        };
        art.task = (rng.next() * TASKS.len() as f32) as usize;
        art.done = std::array::from_fn(|i| (41 - i as u32, (art.task + 12 - 2 * i) % TASKS.len()));
        art.rng = rng;
        for row in 0..rows as i32 {
            for col in 0..cols as i32 {
                let spot = art.land(col, row);
                art.spots.push(spot);
            }
        }
        art.build();
        for spot in &mut art.spots {
            spot.lamp = lamps(spot.at, spot.normal);
        }
        art
    }

    /// Moves everything on by `dt` seconds and fills `cells`.
    pub fn step(&mut self, dt: f32) {
        self.clock += f64::from(dt);
        self.at += dt;
        if self.at >= NEXT {
            self.at = 0.;
            self.done = [(self.number, self.task), self.done[0], self.done[1]];
            self.number = self.number % 9_999 + 1;
            self.task = (self.task + 1 + (self.rng.next() * 3.) as usize) % TASKS.len();
            self.logged = false;
            self.verb = self.rng.pick(&VERBS);
        }
        if !self.logged && self.at > self.decided() + 5. {
            self.logged = true;
            if TASKS[self.task].end != Closed {
                self.log.rotate_right(1);
                self.log[0] = (self.number, format!("Merge #{}", self.number));
            }
        }
        let tick = (self.clock * TICKS) as i64;
        if tick == self.tick {
            return;
        }
        self.tick = tick;
        let trains = self.trains();
        self.night(&trains);
        for train in trains.iter().flatten() {
            self.train(train);
        }
        self.signal();
        self.signs();
        self.board();
        self.talk(&trains);
        self.balcony();
    }

    fn decided(&self) -> f32 {
        if TASKS[self.task].end == Conflict { LATER } else { DECIDE }
    }

    /// The angle something turning at `speed` has reached. Kept small, so it stays exact for weeks.
    fn phase(&self, speed: f64) -> f32 {
        (self.clock * speed % std::f64::consts::TAU) as f32
    }

    /// The ground, the river and the sky, without anything on them.
    fn land(&self, col: i32, row: i32) -> Spot {
        let ray = self.view.ray(col, row);
        let none = Spot { at: [0., 0., 900.], normal: [0., 1., 0.], far: 900., dim: 0., shine: 0., lamp: 0., char: b' ', own: 0 };
        let angle = ray[0].atan2(ray[2]);
        let rise = ray[1] / ray[0].hypot(ray[2]);
        // Hills in two rows.
        let (back, front) = (0.02 + 0.075 * noise(angle * 4. + 40., 1.) + 0.008 * noise(angle * 21., 2.), 0.04 * noise(angle * 8. + 11., 3.) + 0.008 * noise(angle * 60., 4.));
        let t = -EYE[1] / ray[1];
        if ray[1] >= 0. || t > 95. {
            let own = hash(i64::from(col), i64::from(row));
            let row = 1.1 / self.view.high;
            return if rise < front {
                Spot { char: if rise > front - row { b'^' } else { b':' }, own: if rise > front - row { STONE + 1 } else { STONE }, far: 400., ..none }
            } else if rise < back {
                Spot { char: if rise > back - row { b'-' } else { b' ' }, own: STONE, far: 500., ..none }
            } else if own > 0.994 {
                Spot { char: if own > 0.998 { b'+' } else { b'.' }, own: STONE + 2, ..none }
            } else {
                none
            };
        }
        let at = |t: f32| -> V { std::array::from_fn(|k| EYE[k] + ray[k] * t) };
        let mut p = at(t);
        let bank = (p[0] - river(p[2])).abs();
        if bank < 3.7 {
            // The river lies lower.
            let t = (-0.7 - EYE[1]) / ray[1];
            let q = at(t);
            if (q[0] - river(q[2])).abs() < 3.5 {
                let wave = noise(q[0] * 1.2, q[2] * 4.);
                return Spot { at: q, far: t, dim: 0.16 + 0.4 * (wave - 0.6).max(0.), shine: 1.2, char: if wave > 0.62 { b'~' } else { b' ' }, ..none };
            }
            p[1] = -0.5;
            return Spot { at: p, far: t, dim: 0.22, shine: 0.8, char: b':', ..none };
        }
        let grass = noise(p[0] * 0.5, p[2] * 0.5);
        Spot { at: p, far: t, dim: (0.3 * grass + 0.06) * (1. - t / 120.), shine: 0.9, char: 0, ..none }
    }

    /// Puts something still into the picture, if nothing is in front of it.
    fn place(&mut self, i: usize, spot: Spot) {
        if spot.far < self.spots[i].far {
            self.spots[i] = spot;
        }
    }

    fn stroke(&mut self, a: V, b: V, dim: f32, shine: f32, own: u16) {
        let view = self.view;
        view.line(a, b, |i, char, far, at| {
            self.place(i, Spot { at, normal: [0., 1., 0.], far: far * 0.997 - 0.03, dim, shine, lamp: 0., char, own });
        });
    }

    /// Everything that stands still: tracks, bridge, town, shed, station, trees.
    fn build(&mut self) {
        let view = self.view;
        // Sleepers on ballast, where the ground is close to a track.
        let tracks: Vec<[f32; 2]> = self.routes[..4].iter().flat_map(|r| r.0.iter().copied().step_by(2)).collect();
        for spot in &mut self.spots {
            if spot.char != 0 || spot.far > 60. {
                continue;
            }
            let near = tracks.iter().map(|p| (p[0] - spot.at[0]).powi(2) + (p[1] - spot.at[2]).powi(2)).fold(9., f32::min).sqrt();
            if near < 1.05 {
                spot.dim = 0.3 * (1. - spot.far / 90.);
                spot.shine = 1.3;
            }
        }
        for r in 0..4 {
            for i in 0..self.routes[r].0.len() - 1 {
                let (a, b) = (self.routes[r].0[i], self.routes[r].0[i + 1]);
                let (dx, dz) = ((b[0] - a[0]) / STEP, (b[1] - a[1]) / STEP);
                let close = view.seen([a[0], 0., a[1]]).2;
                if i % 4 == 0 && close < 27. {
                    for w in [0., 0.13] {
                        self.stroke([a[0] - dz * 0.8 + dx * w, 0.02, a[1] + dx * 0.8 + dz * w], [a[0] + dz * 0.8 + dx * w, 0.02, a[1] - dx * 0.8 + dz * w], 0.34, 1.1, 0);
                    }
                }
                for s in [-0.5, 0.5] {
                    self.stroke([a[0] - dz * s, 0.12, a[1] + dx * s], [b[0] - dz * s, 0.12, b[1] + dx * s], if r == 0 { 0.82 } else { 0.64 }, 2.2, 0);
                }
            }
        }
        // The bridge of the fork: a girder on piers, and a truss over it.
        let over: Vec<([f32; 2], f32)> = (0..).map(|i| self.routes[3].at(i as f32 * 2.8)).take_while(|p| p.0[0] < -14.).filter(|p| (p.0[0] - river(p.0[1])).abs() < 7.).map(|p| (p.0, p.1[1])).collect();
        for (k, pair) in over.windows(2).enumerate() {
            let (a, b) = (pair[0].0, pair[1].0);
            for side in [-0.9, 0.9] {
                let (a, b) = ([a[0], a[1] + side], [b[0], b[1] + side]);
                let dim = if side < 0. { 0.75 } else { 0.4 };
                self.stroke([a[0], 0., a[1]], [b[0], 0., b[1]], dim, 1.2, 0);
                self.stroke([a[0], 2.8, a[1]], [b[0], 2.8, b[1]], dim, 1.2, 0);
                let (p, q) = if k % 2 == 0 { (0., 2.8) } else { (2.8, 0.) };
                self.stroke([a[0], p, a[1]], [b[0], q, b[1]], dim, 1.2, 0);
            }
            if k > 0 {
                self.house(&Block { at: [a[0], -1.6, a[1]], way: [1., 0.], long: 0.3, half: 0.8, high: 1.6 }, 0.55, 0);
            }
        }
        // The town behind it.
        for i in 0..13 {
            let own = |k: i64| hash(i, k + 40);
            let at = [-44. - 16. * own(0), 0., 27. + i as f32 * (0.5 + 0.5 * own(1))];
            self.house(&Block { at, way: [0., -1.], long: 1.2 + own(2), half: 1.1 + 0.9 * own(3), high: 1.8 + 2.6 * own(4) }, 0.3, i as u16 + 1);
        }
        // The shed for closed ones. Its front is open, so it is only walls and a roof.
        let x = siding_x(32.);
        for side in [-1.5, 1.5] {
            self.house(&Block { at: [x + side, 0., 33.5], way: [0., -1.], long: 3., half: 0.12, high: 2.9 }, 0.5, 0);
        }
        self.house(&Block { at: [x, 2.9, 33.5], way: [0., -1.], long: 3.2, half: 1.9, high: 0.5 }, 0.55, 0);
        self.house(&Block { at: [x, 0., 36.6], way: [0., -1.], long: 0.1, half: 1.5, high: 2.9 }, 0.2, 0);
        // The station, with a board over its windows.
        let view = self.view;
        view.block(&Block { at: [4.9, 0., 23.], way: [0., -1.], long: 1.8, half: 2.8, high: 4. }, |i, h| {
            let pane = (h.across / 0.8).rem_euclid(1.);
            let (char, own) = match h.face {
                Face::Front if h.up > 2. => (b' ', STONE),
                Face::Front if (0.8..1.7).contains(&h.up) && pane > 0.3 => (b'#', GOLD + 1 + u16::from(hash((h.across / 0.8).floor() as i64, 3) > 0.5)),
                _ => (b'#', 0),
            };
            self.place(i, Spot { at: h.at, normal: h.normal, far: h.far, dim: 0.28, shine: 1., lamp: 0., char, own });
        });
        self.house(&Block { at: [4.9, 4., 22.6], way: [0., -1.], long: 2.4, half: 3.2, high: 0.3 }, 0.6, 0);
        self.house(&Block { at: [4.9, 0., 19.8], way: [0., -1.], long: 1.5, half: 3., high: 0.4 }, 0.5, 0);
        // The lamps of main.
        for z in LAMPS {
            let x = main_x(z) + 1.7;
            self.stroke([x, 0., z], [x, 2.2, z], 0.7, 1., 0);
        }
        let [x, _, z] = SIGNAL;
        self.stroke([x, 0., z], [x, 4.8, z], 0.8, 1., 0);
        // Trees: a dark row behind, a few close by.
        for i in 0..70 {
            let own = |k: i64| hash(i, k + 80);
            let (x, z) = if i < 52 { (-27. + 24. * own(0), 37. + 30. * own(1)) } else { (-17. + 11. * own(0), 4. + 13. * own(1)) };
            let clear = tracks.iter().all(|p| (p[0] - x).hypot(p[1] - z) > 2.4) && (x - river(z)).abs() > 4.5;
            if clear {
                self.tree(x, z, 2. + 2. * own(2), i);
            }
        }
    }

    fn house(&mut self, b: &Block, dim: f32, windows: u16) {
        let view = self.view;
        view.block(b, |i, h| {
            let dim = dim * match h.face { Face::Front | Face::Back => 0.8, Face::Side => 0.62, Face::Top => 1. } + if h.edge { 0.16 } else { 0. };
            let mut spot = Spot { at: h.at, normal: h.normal, far: h.far, dim, shine: 1., lamp: 0., char: if h.edge { b'=' } else { b'#' }, own: 0 };
            if windows > 0 && h.face != Face::Top && !h.edge {
                let (u, v) = (((h.along + h.across + 9.) / 0.55) as i64, (h.up / 0.8) as i64);
                let own = hash(u * 31 + i64::from(windows), v + 300);
                if own > 0.72 {
                    (spot.char, spot.own) = (b'#', if own > 0.9 { GOLD + 2 } else { GOLD + 1 });
                }
            }
            self.place(i, spot);
        });
    }

    fn tree(&mut self, x: f32, z: f32, high: f32, seed: i64) {
        let (cx, foot, far) = self.view.seen([x, 0., z]);
        let (tall, wide) = (high / far * self.view.high, high * 0.3 / far * self.view.wide);
        for dy in 0..=tall as i32 {
            let down = dy as f32 / tall.max(1.);
            // Its branches come in tiers.
            let half = wide * down * (0.75 + 0.35 * (down * 4.).fract());
            for dx in -(half as i32)..=half as i32 {
                let Some(i) = self.view.index(cx as i32 + dx, (foot - tall) as i32 + dy) else { continue };
                let own = hash(seed * 977 + i64::from(dx), i64::from(dy));
                let side = dx as f32 / half.max(1.);
                let at = [x + side * high * 0.3, high * (1. - down), z];
                let normal = [side * 0.7, 0.3, -0.7];
                self.place(i, Spot { at, normal, far, dim: 0.15 + 0.14 * own, shine: 0.6, lamp: 0., char: if side.abs() > 0.85 { if dx < 0 { b'/' } else { b'\\' } } else if own > 0.5 { b'*' } else { b'^' }, own: 0 });
            }
        }
    }

    /// The trains there are now: this pull request, the one in its way, and the nightly.
    fn trains(&self) -> [Option<Train>; 2] {
        let (task, t) = (&TASKS[self.task], self.at);
        let at = |way: Way| self.routes[way as usize].long() - self.rest;
        let way = if task.fork { Way::Fork } else if task.end == Closed && t > ARRIVE { Way::Siding } else { Way::Branch };
        let (stop, go) = (at(way), t - self.decided() - 2.);
        let k = ((t - LEAVE) / (ARRIVE - LEAVE)).clamp(0., 1.);
        let mut nose = stop * (1. - (1. - k) * (1. - k));
        let mut there = t > LEAVE;
        if task.end == Conflict {
            nose += 3. * smooth((t - DECIDE + 1.) / 4.);
        }
        if go > 0. {
            if task.end == Closed {
                let (far, time) = if task.fork { (stop - 2., 24.) } else { (26., 17.) };
                nose -= far * smooth(go / time);
                there = go < time;
            } else {
                let run = if go < 5. { 0.35 * go * go } else { 8.75 + 3.5 * (go - 5.) };
                nose += run;
                there = run < self.rest + 14.;
            }
        }
        let signs = std::array::from_fn(|i| if t > COMMITS[i] { task.commits[i] } else { "" });
        let first = there.then_some(Train { way, nose, signs, color: CLAY });
        let second = if task.end == Conflict {
            // It comes the wrong way, stops nose to nose, and is the one to back up.
            let near = smooth((t - MEET + 8.) / 8.) - smooth((t - YIELD) / 7.);
            (near > 0.).then_some(Train { way: Way::Wrong, nose: 4. + 15.2 * near, signs: ["line 7", "line 7"], color: GOLD + 2 })
        } else {
            let run = (t - NIGHTLY) * 6.2;
            (run > 0. && run < self.routes[0].long() + 14.).then_some(Train { way: Way::Main, nose: run, signs: ["nightly", "build"], color: GOLD + 1 })
        };
        [first, second]
    }

    /// What is seen at night, with the light of the lamps and the trains on it.
    fn night(&mut self, trains: &[Option<Train>; 2]) {
        let beams = trains.map(|t| t.map(|t| self.beam(&t)));
        let (state, on) = (self.state().1, self.at > OPEN);
        // When it's merged, a light runs along main, both ways from the switch.
        let run = (self.at - self.decided() - 4.) * 9.;
        let pulse = self.merged() && run > 0. && run < 110.;
        let glint = (self.clock * 1.5) as i64;
        for i in 0..self.cells.len() {
            let s = &self.spots[i];
            self.far[i] = s.far;
            self.cells[i] = if s.own != 0 {
                cell(s.char, s.own)
            } else if s.far > 300. {
                cell(b' ', 0)
            } else {
                let mut light = s.lamp;
                for b in beams.iter().flatten() {
                    light += shine(b, s.at, s.normal);
                }
                light *= s.shine;
                let grain = hash(i as i64, 9);
                let d = sub(s.at, [SIGNAL[0], 3.6, SIGNAL[2] - 0.5]);
                let tint = if on { 1.5 * s.shine / (1. + 0.5 * dot(d, d)).powf(0.8) } else { 0. };
                let rail = s.shine > 2. && pulse && (s.at[0] - main_x(s.at[2])).abs() < 0.7 && ((s.at[2] - JOINT).abs() - run).abs() < 5.;
                let char = match s.char {
                    0 => b" .,:;+*"[(((light * 0.9).max(s.dim) * 5. + grain * 2.2 - 0.9).clamp(0., 6.)) as usize],
                    b'~' if hash(i as i64, glint) > 0.8 => b'-',
                    c => c,
                };
                if rail {
                    cell(char, PURPLE + 2)
                } else if tint > light && tint > 0.2 {
                    cell(if char == b' ' { b'.' } else { char }, state + u16::from(tint > 0.55))
                } else if light > s.dim * 0.8 && light > 0.15 {
                    cell(char, WARM + ((light * 4.) as u16).min(3))
                } else {
                    cell(char, STONE + ((s.dim * 5.) as u16).min(4))
                }
            };
        }
        // The way the switch is set.
        let set = if self.merged() && self.at < self.decided() + 22. { (branch_x as fn(f32) -> f32, PURPLE + 1) } else { (main_x as fn(f32) -> f32, STONE + 4) };
        let view = self.view;
        for k in 0..14 {
            let z = JOINT + k as f32 * 0.5;
            for s in [-0.5, 0.5] {
                view.line([set.0(z) + s, 0.13, z], [set.0(z + 0.5) + s, 0.13, z + 0.5], |i, char, far, _| {
                    if self.far[i] > far - 0.1 {
                        self.cells[i] = cell(char, set.1);
                    }
                });
            }
        }
    }

    fn merged(&self) -> bool {
        TASKS[self.task].end != Closed && self.at > self.decided()
    }

    /// The state of the pull request, in a word and a colour.
    fn state(&self) -> (&'static str, u16) {
        let end = TASKS[self.task].end;
        if self.at < OPEN {
            ("", STONE)
        } else if self.at < self.decided() {
            if end == Conflict && self.at > REVIEW { ("conflict", GOLD) } else { ("open", GREEN) }
        } else if end == Closed {
            ("closed", RED)
        } else {
            ("merged", PURPLE)
        }
    }

    fn beam(&self, t: &Train) -> Beam {
        let (p, way) = self.routes[t.way as usize].at(t.nose);
        Beam { at: [p[0], 1.15, p[1]], way }
    }

    /// Draws one character at a distance, behind what is nearer.
    fn dot(&mut self, char: u8, x: i32, y: i32, far: f32, color: u16) {
        if let Some(i) = self.view.index(x, y)
            && self.far[i] > far
        {
            self.cells[i] = cell(char, color);
        }
    }

    fn text(&mut self, text: &str, x: i32, y: i32, far: f32, color: u16) {
        for (x, c) in (x..).zip(text.bytes()) {
            self.dot(c, x, y, far, color);
        }
    }

    fn train(&mut self, t: &Train) {
        let view = self.view;
        let beam = self.beam(t);
        // The engine, two wagons, and a gap between them.
        for k in (0..3).rev() {
            let (middle, long, high) = if k == 0 { (1.4, 1.4, 2.) } else { (3.1 + 3.6 * k as f32 - 1.9, 1.65, 1.75) };
            let back = t.nose - middle;
            if back < 0.5 {
                continue;
            }
            let (p, way) = self.routes[t.way as usize].at(back);
            let body = Block { at: [p[0], 0.08, p[1]], way, long, half: 0.66, high };
            let mut seen = false;
            view.block(&body, |i, h| {
                if h.far > self.far[i] {
                    return;
                }
                seen = true;
                self.far[i] = h.far;
                let light = lamps(h.at, h.normal) * 1.3 + if k > 0 { shine(&beam, h.at, h.normal) } else { 0. };
                let dim = match h.face { Face::Side => 0.3, Face::Top => 0.7, _ => 0.4 };
                let wheel = h.up < 0.34 && h.face != Face::Top;
                let window = k == 0 && h.face == Face::Side && (-1.1..-0.35).contains(&h.along) && (1.15..1.65).contains(&h.up);
                let stripe = k == 0 && (0.75..1.).contains(&h.up) && h.face != Face::Top;
                let (char, color) = if wheel {
                    if (h.along * 1.6).rem_euclid(1.) < 0.45 && h.face == Face::Side { (b'O', STONE + 3) } else { (b'=', STONE + 1) }
                } else if window {
                    (b'#', GOLD + 2)
                } else if stripe {
                    (b'=', t.color)
                } else if h.edge {
                    (if h.face == Face::Side && h.up < high - 0.2 { b'|' } else { b'=' }, if k == 0 { t.color } else { WARM + 2 })
                } else {
                    // Wagons are of warm wood, the engine is of iron.
                    let (ramp, tone) = if k > 0 || light > 0.25 { (WARM, dim * 0.9 + light) } else { (STONE, dim) };
                    (if h.face == Face::Top { b'-' } else { b'#' }, ramp + ((tone * if k > 0 { 3. } else { 4. }) as u16).min(3))
                };
                self.cells[i] = cell(char, color);
            });
            if k > 0 && seen {
                self.letter(&body, t.signs[k - 1]);
            }
        }
        self.lamp(t, &beam);
    }

    /// Writes on the side of a wagon, when there is room for all of it.
    fn letter(&mut self, b: &Block, text: &str) {
        let side = [-b.way[1], b.way[0]];
        let to = (EYE[0] - b.at[0]) * side[0] + (EYE[2] - b.at[2]) * side[1];
        let s = (b.half + 0.02) * to.signum();
        let place = |a: f32| [b.at[0] + b.way[0] * a + side[0] * s, 1.05, b.at[2] + b.way[1] * a + side[1] * s];
        let (p, q, (x, y, far)) = (self.view.seen(place(-b.long)).0, self.view.seen(place(b.long)).0, self.view.seen(place(0.)));
        if text.is_empty() || (p - q).abs() < text.len() as f32 + 1. {
            return;
        }
        let left = ((p + q) / 2.).min(x + 1.) as i32 - text.len() as i32 / 2;
        for (x, c) in (left..).zip(text.bytes()) {
            // Seen unless something else is in front of the wagon.
            if let Some(i) = self.view.index(x, y as i32)
                && self.far[i] > far - b.long - 0.3
            {
                self.cells[i] = cell(c, CREAM);
            }
        }
    }

    /// The Claude spark on the nose of an engine, and its smoke.
    fn lamp(&mut self, t: &Train, beam: &Beam) {
        let p = beam.at;
        let (cx, cy, far) = self.view.seen([p[0] + beam.way[0] * 0.1, p[1], p[2] + beam.way[1] * 0.1]);
        for k in 0..7 {
            let age = ((self.clock * 0.35 + f64::from(k) / 7.) % 1.) as f32;
            let back = self.routes[t.way as usize].at(t.nose - 0.5 - 2.4 * age).0;
            let (x, y, far) = self.view.seen([back[0] - 0.4 * age, 2.3 + 1.7 * age, back[1]]);
            let char = b"oO0o."[((age * 5.) as usize).min(4)];
            self.dot(char, x as i32, y as i32, far, STONE + 3 - (age * 2.5) as u16);
            if age > 0.3 {
                self.dot(b'.', x as i32 + 1, y as i32, far, STONE + 1);
            }
        }
        let to = sub(EYE, p);
        // Not from behind, and not when it's beside us or further back.
        if far < 2. || to[0] * beam.way[0] + to[2] * beam.way[1] < 0. {
            return;
        }
        let radius = (0.95 / far * self.view.high).max(0.8);
        let pulse = self.phase(1.3).sin();
        let spin = self.phase(0.12);
        let reach = (radius * 1.8) as i32;
        for dy in -reach..=reach {
            for dx in -reach * 2..=reach * 2 {
                let (px, py) = (dx as f32 / radius / 2., dy as f32 / radius);
                let (gap, r) = (spark(px, py, spin, 1. + 0.03 * pulse).0, px.hypot(py));
                if gap < 0.03 {
                    let hot = 1.15 - 0.8 * r;
                    let color = if hot > 0.75 { CREAM } else if hot > 0.5 { PEACH } else { CLAY };
                    self.dot(BODY[(hot * 5.).clamp(0., 5.) as usize], cx as i32 + dx, cy as i32 + dy, far - 0.6, color);
                }
            }
        }
    }

    /// The signal where the branch meets main, with the state of the pull request.
    fn signal(&mut self) {
        let (x, y, far) = self.view.seen([SIGNAL[0], 4.8, SIGNAL[2]]);
        let (x, y) = (x as i32, y as i32);
        let (word, color) = self.state();
        for (dy, line) in (-4..).zip([".-------.", "| ooooo |", "| ooooo |", "| ooooo |", "'-------'"]) {
            for (dx, c) in (-4..).zip(line.bytes()) {
                let lamp = c == b'o';
                self.dot(if lamp && !word.is_empty() { b'@' } else { c }, x + dx, y + dy, far, if lamp { color + 2 } else { STONE + 3 });
            }
        }
        if !word.is_empty() {
            let text = format!("{word} #{}", self.number);
            self.text(&text, x - 6 - text.len() as i32, y - 2, far, color + 2);
        }
    }

    /// The commits of main, at its lamps.
    fn signs(&mut self) {
        for (k, z) in LAMPS.into_iter().enumerate() {
            let (x, y, far) = self.view.seen([main_x(z) + 1.7, 2.2, z]);
            let (x, y) = (x as i32, y as i32);
            let pulse = self.merged() && ((self.at - self.decided() - 4.) * 9. - z + JOINT).abs() < 6.;
            self.text("(@)", x - 1, y, far - 0.5, if pulse { PURPLE + 2 } else if k == 0 { CREAM } else { PEACH });
            if k == 3 {
                continue;
            }
            let (id, what) = &self.log[k];
            let id = (hash(i64::from(*id), 77) * 268_435_455.) as u32;
            let (hex, what) = (format!("{id:07x}"), format!("{what} "));
            self.text(&format!(" {hex} "), x + 2, y, far, GOLD + 1);
            if k == 2 {
                continue;
            }
            self.text(&what, x + 11, y, far, if k == 0 { CREAM } else { STONE + 4 });
            if k == 0 {
                self.text("HEAD -> main ", x + 3, y + 1, far, CLAY);
            }
        }
        let (x, y, far) = self.view.seen([siding_x(32.), 3.3, 30.3]);
        self.text("closed", x as i32 - 3, y as i32, far - 1., RED + 1);
        let (x, y, far) = self.view.seen([-45., 6., 30.]);
        let task = &TASKS[self.task];
        let busy = task.fork && (self.at < ARRIVE || task.end == Closed && self.at > DECIDE);
        self.text("fork of night-mail", x as i32 - 9, y as i32, far, if busy { CREAM } else { STONE + 3 });
    }

    /// The board of the station: the last pull requests.
    fn board(&mut self) {
        let (x, y, far) = self.view.seen([2.1, 3.85, 21.2]);
        let (x, y, far) = (x as i32 + 2, y as i32 + 1, far - 6.);
        self.text("GitHub", x, y, far, CREAM);
        self.text("night-mail, pull requests", x + 8, y, far, STONE + 3);
        let now = self.state();
        let rows = (self.at > OPEN).then_some((self.number, self.task, now)).into_iter().chain(self.done.map(|(n, task)| {
            (n, task, if TASKS[task].end == Closed { ("closed", RED) } else { ("merged", PURPLE) })
        }));
        for (y, (number, task, (word, color))) in (y + 2..).zip(rows.take(4)) {
            let first = number == self.number;
            self.text(&format!("#{number}"), x, y, far, if first { CREAM } else { STONE + 4 });
            self.text(word, x + 6, y, far, color + if first { 2 } else { 1 });
            self.text(TASKS[task].title, x + 15, y, far, if first { CREAM } else { STONE + 3 });
        }
    }

    /// What two trains say when they meet.
    fn talk(&mut self, trains: &[Option<Train>; 2]) {
        if TASKS[self.task].end != Conflict {
            return;
        }
        for (i, (from, to, text)) in [(MEET + 0.5, YIELD + 1., "After you."), (MEET + 2.5, YIELD + 1., "No, after you.")].into_iter().enumerate() {
            if let Some(train) = trains[1 - i]
                && (from..to).contains(&self.at)
            {
                let p = self.beam(&train).at;
                let (x, y, _) = self.view.seen([p[0], 2.8, p[2]]);
                self.text(&format!(" {text} "), x as i32 - if i == 0 { 22 } else { 4 }, y as i32, 0.5, CREAM);
            }
        }
    }

    /// What the terminal shows now.
    fn screen(&self) -> Vec<(String, u16)> {
        let (task, t, n) = (&TASKS[self.task], self.at, self.number);
        let (decided, mut out) = (self.decided(), Vec::new());
        if t > NIGHTLY + 6. {
            // Quiet again.
            out.push((format!("> {}", if self.tick % 8 < 4 { "_" } else { " " }), STONE + 4));
            return out;
        }
        let typed = ((t * 16.) as usize).min(task.prompt.len());
        let caret = if t < SENT && self.tick % 4 < 2 { "_" } else { "" };
        out.push((format!("> {}{caret}", &task.prompt[..typed]), CREAM));
        out.push((String::new(), 0));
        if t < SENT {
            return out;
        }
        let mut say = |from: f32, text: String, color: u16| {
            if t > from {
                out.push((text, color));
            }
        };
        let plain = STONE + 4;
        if task.fork {
            say(SENT, "* Bash(gh repo fork night-mail)".into(), plain);
        }
        say(SENT + 1., format!("* Bash(git switch -c {})", task.branch), plain);
        for (at, what) in COMMITS.into_iter().zip(task.commits) {
            say(at, format!("* Bash(git commit -m \"{what}\")"), plain);
        }
        let push = if task.branch == "tidy" { "* Bash(git push --force-with-lease)" } else { "* Bash(git push)" };
        say(PUSH, push.into(), plain);
        say(OPEN - 1., "* Bash(gh pr create)".into(), plain);
        say(OPEN, format!("    #{n} open"), GREEN + 2);
        say(ARRIVE, "* Bash(gh pr checks)".into(), plain);
        let passed = (((t - ARRIVE) / 2.) as usize).clamp(0, 3);
        say(ARRIVE + 0.5, format!("    {passed} of 3 passed"), if passed == 3 { GREEN + 2 } else { GREEN + 1 });
        say(REVIEW, format!("    review: \"{}\"", task.review), GOLD + 2);
        if task.end == Conflict {
            say(MEET, "    conflict: somebody is on the line".into(), GOLD + 2);
            say(YIELD, "* Bash(git rebase main)".into(), plain);
            say(YIELD + 4., "* Bash(git push --force-with-lease)".into(), plain);
        }
        if task.end == Closed {
            say(decided - 1., format!("* Bash(gh pr close {n})"), plain);
            say(decided, format!("    #{n} closed"), RED + 2);
        } else {
            say(decided - 1., format!("* Bash(gh pr merge {n})"), plain);
            say(decided, format!("    #{n} merged"), PURPLE + 2);
        }
        out.push((String::new(), 0));
        let said = t - decided - 4.;
        if said < 0. {
            let star = ["+", "*", "#", "*"][(self.tick / 2 % 4) as usize];
            out.push((format!("{star} {}... ({}s)", self.verb, (t - SENT) as u32), CLAY));
        } else {
            out.push((task.line[..((said * 16.) as usize).min(task.line.len())].into(), CREAM));
        }
        out
    }

    /// The balcony of the signal box close to us, with Clawd, its levers and the terminal.
    fn balcony(&mut self) {
        const WIDE: i32 = 46;
        const HIGH: i32 = 14;
        let (cols, rows) = (self.cols as i32, self.rows as i32);
        let (left, floor) = (cols - WIDE - 6, rows - 5);
        let (top, start) = (floor - HIGH, left - 44);
        let working = (SENT..self.decided() + 4.).contains(&self.at);
        // The boards, and the light of the screen on them.
        for y in floor..rows {
            for x in start - (y - floor) * 2..cols {
                let light = 1. - ((x - left + 6) as f32 / 34.).abs() - (y - floor) as f32 * 0.25;
                let (char, color) = if y == floor {
                    (b'=', if light > 0.3 { WARM + 2 } else { STONE + 2 })
                } else if light > hash(i64::from(x), i64::from(y)) {
                    (b':', WARM)
                } else {
                    (b' ', 0)
                };
                put(&mut self.cells, self.cols, &[char], x, y, color);
            }
        }
        for y in top..floor {
            let edge = y == top || y == floor - 1;
            for x in left..left + WIDE {
                let side = x == left || x == left + WIDE - 1;
                let char = match (edge, side) {
                    (true, true) => if y == top { b'.' } else { b'\'' },
                    (true, false) => b'-',
                    (false, true) => b'|',
                    _ => b' ',
                };
                put(&mut self.cells, self.cols, &[char], x, y, if char == b' ' { 0 } else { WARM + 2 });
            }
        }
        put(&mut self.cells, self.cols, b" * Claude Code ", left + 2, top, CLAY);
        let hint: &[u8] = if working { b" esc to interrupt " } else { b" ? for shortcuts " };
        put(&mut self.cells, self.cols, hint, left + 2, floor - 1, STONE + 3);
        // The last lines, if there are too many.
        let lines = self.screen();
        let from = lines.len().saturating_sub(HIGH as usize - 2);
        for (y, (line, color)) in (top + 1..floor - 1).zip(&lines[from..]) {
            put(&mut self.cells, self.cols, &line.as_bytes()[..line.len().min(WIDE as usize - 4)], left + 2, y, *color);
        }
        // Clawd at the levers: one for each thing that can become of a train.
        let (x, y) = (left - 20, floor - 5);
        for row in y..floor {
            put(&mut self.cells, self.cols, b"              ", x + 2, row, 0);
        }
        let step = working.then_some((self.tick / 3) as usize);
        clawd(&mut self.cells, self.cols, x, y, step, self.clock % 5.1 < 0.17, (CLAY, CREAM));
        let state = self.state().1;
        for (k, color) in (0..).zip([GREEN, PURPLE, RED]) {
            let (x, pulled) = (left - 40 + k * 6, state == color);
            let bright = if pulled { color + 2 } else { STONE + 3 };
            put(&mut self.cells, self.cols, if pulled { b"   O" } else { b"O   " }, x, floor - 4, bright);
            put(&mut self.cells, self.cols, if pulled { b"  / " } else { b" \\  " }, x, floor - 3, bright);
            put(&mut self.cells, self.cols, if pulled { b" /  " } else { b"  \\ " }, x, floor - 2, bright);
            put(&mut self.cells, self.cols, b"[##]", x, floor - 1, STONE + 2);
        }
    }
}

/// What the lamps that stand still do to a place.
fn lamps(p: V, normal: V) -> f32 {
    LAMPS.iter().map(|&z| fall(p, normal, [main_x(z) + 1.7, 2.2, z], 0.95)).sum::<f32>()
        + fall(p, normal, [siding_x(32.), 2.5, 32.5], 1.5)
        + fall(p, normal, [4.5, 3.9, 17.6], 1.3)
}

/// The light of a lamp on a surface: less when it's far, more when it faces it.
fn fall(p: V, normal: V, lamp: V, power: f32) -> f32 {
    let to = sub(lamp, p);
    let d = dot(to, to);
    if d > 60. { 0. } else { power * (dot(to, normal) / d.sqrt().max(0.1)).max(0.) / (1. + 0.35 * d) }
}

/// The light of an engine: a cone ahead, and a little all around.
fn shine(b: &Beam, p: V, normal: V) -> f32 {
    let to = sub(p, b.at);
    let d = dot(to, to);
    if d > 260. {
        return 0.;
    }
    let long = d.sqrt().max(0.1);
    let ahead = ((to[0] * b.way[0] + to[2] * b.way[1]) / long).max(0.);
    let facing = (0.25 - dot(to, normal) / long).clamp(0., 1.);
    facing * (0.5 / (1. + 0.5 * d) + 5. * ahead.powi(10) / (1. + 0.1 * d))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_railway_stays_in_range() {
        for (w, h) in [(1920, 1080), (1366, 768), (100, 100), (3840, 2160)] {
            let (mut art, mut seen) = (Art::new(w, h, 48, 42), Vec::new());
            for i in 0..if w == 1366 { 12_000 } else { 1_400 } {
                art.step(0.25);
                let state = art.state().0;
                if !seen.contains(&state) {
                    seen.push(state);
                }
                assert!(art.cells.iter().all(|&c| (32..127).contains(&(c & 127)) && usize::from(c >> 7) < COLORS.len()), "{i}");
                // The terminal never has to cut a line.
                assert!(art.screen().iter().all(|(line, _)| line.len() <= 42), "{}", TASKS[art.task].prompt);
            }
            assert!(w != 1366 || ["open", "merged", "closed", "conflict"].iter().all(|s| seen.contains(s)), "{w}: {seen:?}");
        }
        // Everything fits on the wagons and on the board of the station.
        for task in &TASKS {
            assert!(task.commits.iter().all(|c| c.len() <= 13) && task.title.len() <= 20, "{}", task.prompt);
        }
        // All pull requests stop at the same place.
        let art = Art::new(1920, 1080, 48, 42);
        for way in [Way::Branch, Way::Siding, Way::Fork] {
            let route = &art.routes[way as usize];
            assert!((route.at(route.long() - art.rest).0[1] - STOP).abs() < 0.5);
        }
    }
}
