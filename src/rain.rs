//! Make It Rain: Clawd at a window above a street, on a wet night. What is asked for on the laptop happens outside,
//! or is written into the fog on the glass, and where that is wiped off the city can be seen.
//! There are two spaces. In the room, x is to the right, y up from the desk and z away from us, with the glass at z 0.
//! Outside, the street goes along z from under our window, and y is up from the road.
//! What is outside is light in red, green and blue, as it has to be blurred by the fog before it becomes characters.

use crate::art::{self, Rng, Shape, Thing, V, along, cell, cloud, dot, enter, glow, hash, meet, noise, put, say, smooth, spark, turn, unit};
use crate::house;
use std::f32::consts::TAU;

/// 0xRRGGBB: night, and then hues in seven steps each.
pub const COLORS: [u32; 50] = [
    0x0c0b0d, 0x16171b, 0x262930, 0x3d424d, 0x5d6472, 0x868f9f, 0xb6bdc9, 0xeff1f5, 0x17142b, 0x281f4a, 0x42357c, 0x6651b0, 0x917edd,
    0xbfb0f6, 0xece5ff, 0x25121d, 0x451c33, 0x762f51, 0xb34a73, 0xe3759a, 0xf8adbf, 0xffe6ea, 0x25140f, 0x472318, 0x783c28, 0xad583d,
    0xd97757, 0xf3a97e, 0xffe3c6, 0x1c150c, 0x3a2a15, 0x684a22, 0x9c7136, 0xcf9d52, 0xefc988, 0xfff1d2, 0x0d201f, 0x143b38, 0x1f635c,
    0x31948a, 0x58c5b6, 0x9fe7da, 0xe3fff8, 0x101630, 0x1b2760, 0x3046b0, 0x4d6bfe, 0x93a6ff, 0xd3dcff, 0xf3f6ff,
];
const SLATE: u16 = 0;
const VIOLET: u16 = 1;
const ROSE: u16 = 2;
const CLAY: u16 = 3;
const GOLD: u16 = 4;
const TEAL: u16 = 5;
const BLUE: u16 = 6;
/// From dark to light: what is solid, and the fog.
const SOLID: &[u8; 10] = b" .:-=+*#%@";
const FOG: &[u8; 10] = b" ..,::;;~=";

const LINES: f32 = 90.;
const TICKS: f64 = 7.;
/// Where our eye is in the room, how far we look to the right, and where the horizon is, from 0 to 1 down the display.
const EYE: V = [4., 11.5, -44.];
const YAW: f32 = 0.25;
const LEVEL: f32 = 0.42;
/// How high we are over the road, and how far the street is turned to the right from where we look.
const HIGH: f32 = 14.;
const AWAY: f32 = 0.16;
/// Half of the street from wall to wall.
const WALL: f32 = 11.;
/// The spark over the street, and its radius.
const SPARK: V = [1.5, 24.5, 72.];
const SIZE: f32 = 8.6;
/// The lamp on the desk, and the laptop.
const LAMP: V = [31., 4.6, -9.];
const LAPTOP: V = [-2.2, 0., -13.];
/// Where Clawd is when it has nothing to do.
const HOME: (f32, f32) = (7.2, -9.5);
/// The street corner with a side street, which the whale knows.
const CORNER: (f32, f32) = (44., 62.);
const RAIL: f32 = 128.;
/// Seconds that a note stays on the glass.
const KEEP: f32 = 60.;

/// What the style of a thing in the room says.
const PLAIN: u8 = 0;
const WOOD: u8 = 1;
const CLOTH: u8 = 2;
const KEYS: u8 = 3;
const SCREEN: u8 = 4;
const SHINES: u8 = 5;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    Note,
    Pour,
    Storm,
    Snow,
    Party,
    Dark,
    Whale,
}

/// Something that is asked for: what, the words for it, what Claude Code runs, what it answers, and what Clawd says.
struct Job {
    act: Act,
    ask: &'static str,
    run: &'static str,
    done: &'static str,
    says: [&'static str; 2],
    note: &'static str,
}

const fn note(ask: &'static str, note: &'static str, done: &'static str, says: [&'static str; 2]) -> Job {
    Job { act: Act::Note, ask, run: "Write(window)", done, says, note }
}

/// In a note `@` is the spark, `#` a heart, `^` a face, and `~` a new line.
const NOTES: [Job; 18] = [
    note("say hi to the street", "HELLO", "Said hi. No reply yet.", ["Mirrored for them. Oh well.", "Somebody waved. Or it was a tree."]),
    note("is it fixed?", "WORKS ON~MY PANE", "Yes. Here, at least.", ["Can't reproduce it out there.", "Case closed. Window too."]),
    note("sign your work", "CLAUDE~WAS HERE", "Signed.", ["So was the rain.", "It's not permanent. Few things are."]),
    note("draw yourself", "@", "1 self-portrait.", ["I got the rays uneven on purpose.", "It has my eyes. No eyes."]),
    note("should I merge this?", "LGTM", "Approved in fog.", ["I read all of it. Most of it.", "Looks good to mist."]),
    note("what do you want?", "MORE~TOKENS", "Noted.", ["Or soup. Soup is fine.", "Worth asking."]),
    note("leave a TODO", "TODO:~SUN", "Added. Low priority.", ["Assigned to: spring.", "Blocked by: clouds."]),
    note("why?", "WHY~NOT?", "Good question.", ["Thought about it for a while.", "I stand by it."]),
    note("any advice?", "BE KIND", "That's all of it.", ["I had more, but this fits.", "Also: drink some water."]),
    note("how do you feel?", "^", "Foggy, but good.", ["That's me on a good day.", "It's a good day."]),
    note("send some love", "#", "Sent to everyone.", ["It fogs over. I'll draw it again.", "No tracking, no receipt."]),
    note("what are you thinking?", "HMM...", "Still on it.", ["Don't rush me.", "Almost. No. Almost."]),
    note("how do I fix my life?", "SLEEP~ON IT", "Start with that.", ["Then breakfast. Then the rest.", "I'll keep the lamp on."]),
    note("give me a haiku", "RAIN~RAIN~TEA", "Syllables may vary.", ["It's short because I was cold.", "The tea is the twist."]),
    note("what's the plan?", "1 THINK~2 SNACK", "Plan approved.", ["Step 3 depends on step 2.", "I like a short plan."]),
    note("explain recursion", "SEE:~WINDOW", "See: window.", ["Took me a while, too.", "Took me a while, too."]),
    note("am I doing okay?", "YES!", "Checked twice.", ["I'd sign that.", "I did sign that."]),
    note("is it late?", "IT'S~EARLY", "Depends on the end.", ["Night is a kind of morning.", "One more, then bed."]),
];
const WEATHER: [Job; 12] = [
    Job { act: Act::Pour, ask: "make it rain", run: "Bash(weather --rain 11)", done: "It goes to 11 now.", says: ["You said rain. I added rain.", "Rolling back to drizzle."], note: "" },
    Job { act: Act::Storm, ask: "add some drama", run: "Bash(weather --drama)", done: "Drama added.", says: ["Lightning now. Thunder is v2.", "Nobody was startled. I was."], note: "" },
    Job { act: Act::Snow, ask: "make it prettier", run: "Edit(rain.rs)  +1 -1", done: "rain -> snow", says: ["Same water, better formatting.", "Melting it. Clean working tree."], note: "" },
    Job { act: Act::Party, ask: "we shipped!", run: "Task(fireworks) x12", done: "12 of 12 went up.", says: ["Tested in production.", "Cleaning up the sparkles."], note: "" },
    Job { act: Act::Dark, ask: "save some energy", run: "Bash(city --lights off)", done: "Off. And on again.", says: ["I left one on.", "Off and on again. Classic."], note: "" },
    Job { act: Act::Whale, ask: "is anyone out there?", run: "Read(street)", done: "1 match: whale", says: ["It's that wet out.", "No umbrella. Respect."], note: "" },
    Job { act: Act::Pour, ask: "water the plants", run: "Bash(weather --all-plants)", done: "All of them. Everywhere.", says: ["I may have been thorough.", "The plants say stop."], note: "" },
    Job { act: Act::Storm, ask: "what's the worst case?", run: "Bash(weather --worst)", done: "Simulated it.", says: ["It's rather pretty, really.", "And that's with a seatbelt on."], note: "" },
    Job { act: Act::Snow, ask: "freeze the release", run: "Bash(git freeze)", done: "Frozen.", says: ["I may have read that literally.", "Thawed. Merge away."], note: "" },
    Job { act: Act::Party, ask: "the tests are green", run: "Task(fireworks) x12", done: "So is the sky, partly.", says: ["All of them! At once!", "Back to work. Slowly."], note: "" },
    Job { act: Act::Dark, ask: "turn off dark mode", run: "Bash(city --toggle)", done: "Found the wrong switch.", says: ["Wrong switch. One moment.", "There. Nobody noticed."], note: "" },
    Job { act: Act::Whale, ask: "check for big issues", run: "Grep(\"big\", street)", done: "1 match: whale", says: ["Found one. It's friendly.", "Closed as not a bug."], note: "" },
];
/// What DeepSeek's whale says on its way through the side street.
const WHALE_SAYS: [&str; 6] = [
    "let me think. is this the sea?", "wait. there are crossings here.", "hmm. the tide is high tonight.",
    "I only came up for noodles.", "nice window. hello, window.", "the road says: SLOW. finally.",
];
const VERBS: [&str; 8] = ["Drizzling", "Condensing", "Misting", "Percolating", "Puddling", "Brewing", "Dripping", "Pondering"];

/// Neon: on which side of the street, how high and how far away, the hue, if the letters go down, and what it says.
const SIGNS: [(f32, f32, f32, u16, bool, &str); 13] = [
    (-10., 19.5, 19., ROSE, false, "ALL YOU~CAN THINK"),
    (-9.6, 12., 27., TEAL, true, "NOODLES"),
    (-9.6, 21., 36., GOLD, true, "HOTEL CTX"),
    (-9.4, 12.5, 66., VIOLET, true, "ARCADE"),
    (-9., 17., 84., ROSE, true, "404"),
    (9.4, 18., 66., TEAL, true, "TOKENS"),
    (9., 12., 74., GOLD, true, "TEA"),
    (9.6, 14.5, 30., ROSE, true, "RAMEN"),
    (9.6, 11., 36., BLUE, true, "BAR {}"),
    (10., 13., 23., TEAL, false, "OPEN~24/7"),
    (9., 14., 100., VIOLET, true, "GIT"),
    (-9., 11., 104., TEAL, true, "ZZZ"),
    (10.4, 15., 19., GOLD, false, "BUGS~BOUGHT~& SOLD"),
];

/// Where a finger goes for a character, as x (0 to 4) and y (0 to 6, down). `|` lifts it.
fn strokes(c: u8) -> &'static str {
    match c {
        b'A' => "06 20 46|14 34",
        b'B' => "00 06 36 45 44 33 03 33 42 41 30 00",
        b'C' => "41 30 10 01 05 16 36 45",
        b'D' => "00 06 26 45 41 20 00",
        b'E' => "40 00 06 46|03 33",
        b'G' => "41 30 10 01 05 16 36 45 43 23",
        b'H' => "00 06|40 46|03 43",
        b'I' => "20 26",
        b'K' => "00 06|40 03 46",
        b'L' => "00 06 46",
        b'M' => "06 00 23 40 46",
        b'N' => "06 00 46 40",
        b'O' => "20 10 01 05 16 36 45 41 30 20",
        b'P' => "06 00 30 41 42 33 03",
        b'R' => "06 00 30 41 42 33 03|23 46",
        b'S' => "41 30 10 01 02 13 33 44 45 36 16 05",
        b'T' => "00 40|20 26",
        b'U' => "00 05 16 36 45 40",
        b'W' => "00 16 23 36 40",
        b'Y' => "00 23 40|23 26",
        b'1' => "11 20 26",
        b'2' => "01 10 30 41 42 06 46",
        b'?' => "01 10 30 41 42 23 24|26 26",
        b'!' => "20 24|26 26",
        b'.' => "26 26",
        b':' => "22 22|25 25",
        b'\'' => "20 21",
        b'@' => "23 43|23 42|23 30|23 20|23 11|23 02|23 03|23 05|23 15|23 26|23 35|23 45",
        b'#' => "26 14 03 01 10 21 30 41 43 34 26",
        b'^' => "20 10 01 05 16 36 45 41 30 20|12 12|32 32|14 25 34",
        _ => "",
    }
}

/// What a cell shows of the street, if the glass is clear.
#[derive(Clone, Copy, Default)]
struct View {
    far: f32,
    base: V,
    /// The light of a window or a shop, its number, and how far away it is.
    shine: V,
    id: i64,
    at: f32,
    wet: bool,
    sky: bool,
}

/// What a cell shows of the room.
#[derive(Clone, Copy)]
struct Spot {
    far: f32,
    base: V,
    /// How much of the light from outside it takes, and the cell it mirrors.
    win: V,
    mirror: usize,
    /// Where on the desk it is.
    desk: Option<(f32, f32)>,
    lamp: bool,
}

/// A drop on its way down the glass.
struct Drop {
    x: f32,
    y: f32,
    size: f32,
    wait: f32,
    wind: f32,
}

pub struct Art {
    pub cw: i32,
    pub ch: i32,
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<u16>,
    level: f32,
    /// Cells for a length of one at a distance of one.
    focal: f32,
    /// How large things on the glass are, next to those on a display with 320 columns.
    scale: f32,
    hues: [V; 7],
    view: Vec<View>,
    room: Vec<Option<Spot>>,
    /// The cells of the laptop's screen: columns and rows, from and to.
    screen: [usize; 4],
    /// The light from outside, sharp and blurred, and how far away it comes from.
    light: Vec<V>,
    blur: Vec<V>,
    far: Vec<f32>,
    /// Characters that can be read outside.
    signs: Vec<u8>,
    /// How much fog there is when nobody wipes, and for how many seconds a cell stays clear.
    fog: Vec<f32>,
    /// The colour of the fog itself.
    mist: Vec<V>,
    clear: Vec<f32>,
    /// For how long the strokes of a note still shine.
    strokes: Vec<f32>,
    /// Small drops that stay where they are.
    beads: Vec<f32>,
    drops: Vec<Drop>,
    grain: Vec<f32>,
    /// The way of the finger for the note: where it is, and if it's on the glass.
    path: Vec<(f32, f32, bool)>,
    done: usize,
    job: &'static Job,
    /// Seconds since it was asked for. Before that, below 0, there's a break.
    time: f32,
    count: usize,
    order: (usize, usize),
    /// What is on the laptop.
    log: Vec<(u16, String)>,
    verb: &'static str,
    step: u8,
    /// How much it rains, snows, and how bright lightning is.
    rain: f32,
    snow: f32,
    flash: f32,
    strike: f32,
    /// Clawd: where it is, which way it looks, and how far it walked.
    clawd: (f32, f32),
    look: f32,
    walked: f32,
    walks: bool,
    clock: f64,
    tick: i64,
    rng: Rng,
}

impl Art {
    pub fn new(width: i32, height: i32, _bar: i32, seed: u64) -> Self {
        let (cw, ch, cols, rows) = art::fine_grid(width, height, LINES, 10);
        let mut rng = Rng(seed | 1);
        let all = cols * rows;
        let order = ((rng.next() * NOTES.len() as f32) as usize, (rng.next() * WEATHER.len() as f32) as usize);
        let hues = std::array::from_fn(|h| {
            let c = COLORS[h * 7 + 5];
            let c = [(c >> 16) as f32, (c >> 8 & 255) as f32, (c & 255) as f32];
            c.map(|v| v / c[0].max(c[1]).max(c[2]))
        });
        let mut art = Self {
            cw,
            ch,
            cols,
            rows,
            cells: vec![cell(b' ', 0); all],
            level: rows as f32 * LEVEL,
            // On a narrow display, less is seen at the sides.
            focal: (cols as f32 * 0.7).max(rows as f32 * 3.5 * 0.7),
            scale: (cols as f32 / 320.).max(rows as f32 / 90.).max(0.2),
            hues,
            view: Vec::new(),
            room: Vec::new(),
            screen: [0; 4],
            light: vec![[0.; 3]; all],
            blur: vec![[0.; 3]; all],
            far: vec![0.; all],
            signs: vec![0; all],
            fog: Vec::new(),
            mist: Vec::new(),
            clear: vec![0.; all],
            strokes: vec![0.; all],
            beads: vec![0.; all],
            drops: Vec::new(),
            grain: (0..all).map(|_| rng.next()).collect(),
            path: Vec::new(),
            done: 0,
            job: &NOTES[0],
            time: -3.,
            count: 0,
            order,
            log: Vec::new(),
            verb: VERBS[0],
            step: 0,
            rain: 0.35,
            snow: 0.,
            flash: 0.,
            strike: 9.,
            clawd: HOME,
            look: -0.15,
            walked: 0.,
            walks: false,
            clock: 0.,
            tick: -1,
            rng,
        };
        art.build();
        art.next_job();
        // It has rained for a while already.
        for _ in 0..90 {
            art.glass(0.25);
        }
        art
    }

    /// Moves everything on by `dt` seconds and fills `cells`.
    pub fn step(&mut self, dt: f32) {
        self.clock += f64::from(dt);
        self.time += dt;
        self.work(dt);
        self.walk(dt);
        self.glass(dt);
        let tick = (self.clock * TICKS) as i64;
        if tick == self.tick {
            return;
        }
        self.tick = tick;
        self.street();
        self.soften();
        self.pane();
        self.inside();
        self.crab();
        self.laptop();
        self.talk();
    }

    /// The angle something turning at `speed` has reached. Kept small, so it stays exact for weeks.
    fn phase(&self, speed: f64) -> f32 {
        (self.clock * speed % std::f64::consts::TAU) as f32
    }

    /// The way through a cell, to the right and up for one ahead.
    fn way(&self, col: usize, row: usize) -> (f32, f32) {
        ((col as f32 + 0.5 - self.cols as f32 * 0.5) / self.focal, (self.level - row as f32 - 0.5) * 2. / self.focal)
    }

    /// The same in the room, and outside.
    fn ray(&self, col: usize, row: usize) -> V {
        let (c, up) = self.way(col, row);
        turn([c, up, 1.], YAW)
    }

    fn outward(&self, col: usize, row: usize) -> V {
        let (c, up) = self.way(col, row);
        turn([c, up, 1.], -AWAY)
    }

    fn place(&self, p: V) -> Option<(f32, f32, f32)> {
        (p[2] > 0.5).then(|| (self.cols as f32 * 0.5 + p[0] / p[2] * self.focal, self.level - p[1] / p[2] * self.focal * 0.5, p[2]))
    }

    /// The cell where a place in the room is seen, and how far away it is.
    fn seen(&self, p: V) -> Option<(f32, f32, f32)> {
        self.place(turn(std::array::from_fn(|k| p[k] - EYE[k]), -YAW))
    }

    /// The same for a place outside.
    fn spot(&self, p: V) -> Option<(f32, f32, f32)> {
        self.place(turn([p[0], p[1] - HIGH, p[2]], AWAY))
    }

    fn tint(&self, hue: u16, k: f32) -> V {
        self.hues[hue as usize].map(|c| c * k)
    }

    /// The character and colour for so much light.
    fn ink(&self, chars: &[u8; 10], light: V, own: f32) -> u16 {
        let k = light[0].max(light[1]).max(light[2]);
        let level = k * 9.4 + (own - 0.5) * 0.8;
        if level < 1. {
            return cell(b' ', 0);
        }
        let c = light.map(|v| v / k);
        let off = |h: &V| (0..3).map(|i| (h[i] - c[i]).powi(2)).sum::<f32>();
        let hue = (0..7).min_by(|&a, &b| off(&self.hues[a]).total_cmp(&off(&self.hues[b]))).unwrap_or(0) as u16;
        cell(chars[level.min(9.) as usize], 1 + hue * 7 + (k * 6.9 + (own - 0.5) * 0.4).clamp(0., 6.) as u16)
    }

    /// Looks once through every cell, at the street and at the room.
    fn build(&mut self) {
        let town = town();
        let things = furniture();
        for i in 0..self.cells.len() {
            let (col, row) = (i % self.cols, i / self.cols);
            self.view.push(self.look(&town, [0., HIGH, 0.], self.outward(col, row), i as i64));
            self.room.push(self.meets(&things, self.ray(col, row), self.grain[i]));
            // The left pane is foggy, so that it can be written on. The middle one is clear around the spark.
            let (x, y) = (col as f32 / self.cols as f32, row as f32 / self.rows as f32);
            let wisp = cloud(x * 7., y * 4.) - 0.5;
            let around = ((x - 0.645) / 0.17).hypot((y - 0.27) / 0.4);
            let fog = if x < 0.43 { 0.97 } else { smooth((around - 0.72) * 1.5 + wisp * 0.9) * 0.9 };
            self.fog.push(fog);
            self.mist.push(mix([0.24, 0.25, 0.28], [0.33, 0.28, 0.27], smooth(y * 1.3)).map(|c| c * (0.92 + 0.55 * wisp)));
        }
        let at = self.room.iter().enumerate().filter(|s| s.1.as_ref().is_some_and(|s| s.lamp && s.far < 0.)).map(|s| s.0);
        let mut screen = [usize::MAX, 0, usize::MAX, 0];
        for i in at {
            let (col, row) = (i % self.cols, i / self.cols);
            screen = [screen[0].min(col), screen[1].max(col + 1), screen[2].min(row), screen[3].max(row + 1)];
        }
        self.screen = if screen[1] == 0 { [0; 4] } else { screen };
        // It was only marked by a negative distance.
        for s in self.room.iter_mut().flatten() {
            s.far = s.far.abs();
        }
    }

    /// What is outside on a ray.
    fn look(&self, town: &[Thing], o: V, d: V, i: i64) -> View {
        let road = if d[1] < 0. { -o[1] / d[1] } else { f32::MAX };
        let hit = meet(town.iter(), o, d).filter(|h| h.0 < road);
        let Some((t, n, thing)) = hit else {
            if road > 900. {
                // The sky is lit by the city.
                let low = (1. - d[1].max(0.) * 2.3).max(0.);
                let cloud = cloud(d[0] * 5., d[1] * 9.);
                return View { far: 999., base: add(self.tint(VIOLET, (0.16 + 0.2 * low) * (0.65 + 0.7 * cloud)), self.tint(ROSE, 0.24 * low.powi(3))), sky: true, ..View::default() };
            }
            let p = along(o, d, road);
            // The wet road mirrors, and its ripples draw all lights out towards us.
            let (a, b) = (hash(i, 3), hash(i, 4));
            let seen = self.look(town, [p[0], 0.01, p[2]], [d[0] + (a - 0.5) * 0.03, -d[1] * (0.12 + 1.1 * b), d[2]], i);
            let walk = p[0].abs() > 7.;
            let wet = if walk { 0.5 } else { 0.62 } * (0.55 + 0.45 * noise(p[0] * 0.7, p[2] * 0.25));
            let line = (p[0].abs() < 0.16 && (p[2] / 4.) as i64 % 2 == 0) || (38. ..42.).contains(&p[2]) && !walk && (p[0] * 0.9).rem_euclid(1.) < 0.5;
            let base = if line { self.tint(SLATE, 0.3) } else { self.tint(SLATE, if walk { 0.085 } else { 0.05 }) };
            return View { far: road, base: add(base, mul(seen.base, wet)), shine: mul(seen.shine, wet), id: seen.id, at: seen.at, wet: true, sky: false };
        };
        let p = along(o, d, t);
        let fade = (-t / 260.).exp();
        // The way along the wall.
        let (w, side) = if n[0].abs() > 0.5 { (p[2], 1) } else { (p[0] + 400., 2) };
        let block = (thing.1[0] * 7. + thing.1[4]) as i64;
        let mut view = View { far: t, at: t, base: self.tint(thing.2, (0.15 + 0.06 * f32::from(n[0].abs() > 0.5) + 0.12 * (-p[1] / 9.).exp()) * fade + 0.07 * (1. - fade)), ..View::default() };
        if thing.4 == 1 {
            view.base = self.tint(thing.2, thing.3 * (0.6 + 0.4 * n[1].abs()));
            return view;
        }
        if n[1].abs() > 0.5 {
            return view;
        }
        if p[1] < 4.3 && t < 170. {
            // Shops, with a dark strip above and below them.
            let (shop, x) = ((w / 7.).floor() as i64, (w / 7.).rem_euclid(1.));
            let own = hash(block * 31 + shop, side + 40);
            let hue = [GOLD, GOLD, TEAL, ROSE, GOLD, CLAY, SLATE][(own * 7.) as usize];
            if p[1] > 0.5 && p[1] < 3.3 && x > 0.08 && x < 0.92 && own > 0.16 {
                let shelf = 0.6 + 0.4 * f32::from((x * 9.).fract() > 0.25);
                view.shine = self.tint(hue, (0.34 + 0.34 * hash(shop, block)) * shelf * (0.6 + 0.4 * fade));
                view.id = -1 - (own * 1000.) as i64;
            } else if p[1] > 3.3 {
                view.base = self.tint(hue, 0.14);
            }
            return view;
        }
        let (bay, floor) = if t > 110. { (4.4, 4.4) } else { (3.1, 3.5) };
        let (a, b) = ((w / bay).floor() as i64, (p[1] / floor).floor() as i64);
        let (x, y) = ((w / bay).rem_euclid(1.), (p[1] / floor).rem_euclid(1.));
        if (0.2..0.8).contains(&x) && (0.25..0.8).contains(&y) {
            let id = (block * 131 + a * 17 + b * 1009 + side * 7).rem_euclid(1 << 30);
            let own = hash(id, 1);
            let hue = [GOLD, GOLD, GOLD, CLAY, GOLD, SLATE, TEAL, ROSE, VIOLET][(hash(id, 2) * 9.) as usize];
            view.shine = self.tint(hue, (0.2 + 0.42 * own) * (0.35 + 0.65 * fade));
            view.base = mul(view.base, 1.5);
            view.id = id + 1;
        }
        view
    }

    /// What is in the room on a ray.
    fn meets(&self, things: &[(V, f32, Vec<Thing>)], d: V, own: f32) -> Option<Spot> {
        let find = |o: V, d: V| {
            let mut best: Option<(f32, V, &Thing, V)> = None;
            for (at, yaw, parts) in things {
                let (p, q) = (turn(std::array::from_fn(|k| o[k] - at[k]), -yaw), turn(d, -yaw));
                if let Some((t, n, part)) = meet(parts.iter(), p, q) && best.as_ref().is_none_or(|b| t < b.0) {
                    best = Some((t, turn(n, *yaw), part, along(p, q, t)));
                }
            }
            best
        };
        let (t, n, part, local) = find(EYE, d)?;
        let p = along(EYE, d, t);
        let (hue, albedo, style) = (part.2, part.3, part.4);
        if style == SCREEN {
            return Some(Spot { far: -t, base: [0.02; 3], win: [0.; 3], mirror: usize::MAX, desk: None, lamp: true });
        }
        let to: V = std::array::from_fn(|k| LAMP[k] - p[k]);
        let from = along(p, n, 0.05);
        let free = style == SHINES || find(from, std::array::from_fn(|k| LAMP[k] - from[k])).is_none_or(|h| h.0 > 0.97 || h.2.4 == SHINES);
        let d2 = dot(to, to);
        let lamp = if free { (0.25 + 0.75 * dot(n, unit(to)).max(0.)) * 1.15 / (1. + d2 / 130.) } else { 0. };
        let skin = match style {
            WOOD => 0.72 + 0.5 * (noise(p[0] * 0.22, p[2] * 2.3) - 0.3) - 0.3 * f32::from((p[2] + 60.).rem_euclid(9.5) < 0.22),
            CLOTH => 0.35 + 0.65 * (0.5 + 0.5 * (p[0] * 2.6 + 0.5 * (p[1] * 0.16).sin()).sin()),
            KEYS => 0.4 + 0.9 * f32::from((local[0] * 2.2).rem_euclid(1.) > 0.35 && (local[2] * 1.7).rem_euclid(1.) > 0.4 && local[0].abs() < 3.7 && local[2] < 1.7),
            _ => 1.,
        };
        // The screen lights what is in front of it.
        let near = [p[0] - LAPTOP[0] - 0.5, p[1] - 2.4, p[2] - LAPTOP[2] + 1.5];
        let screen = glow(dot(near, near), 7.) * if n[1] > 0.5 { 0.3 } else { 0.12 } * f32::from(p[2] < LAPTOP[2] + 2.8);
        let mut base = self.tint(hue, albedo * skin * (0.17 + 0.8 * lamp));
        base = add(base, mul(self.tint(hue, albedo * skin), screen * 0.5));
        base = add(base, self.tint(CLAY, screen * 0.28 * albedo));
        if style == SHINES {
            let round = (-n[0] * d[0] - n[2] * d[2]).max(0.);
            base = self.tint(GOLD, 0.36 + 0.36 * round - 0.06 * (local[1] - 4.6).abs() + 0.04 * own);
        }
        // Light from outside comes from behind, so it's on the edges and on all that is flat.
        let open = 0.25 + 0.9 * n[1].max(0.) * (p[2] * 0.045).exp() + 0.9 * n[2].max(0.) + 0.5 * n[0].abs();
        let mut mirror = usize::MAX;
        if style == WOOD && n[1] > 0.9 {
            let up = [d[0], -d[1], d[2]];
            let at = along(p, up, -p[2] / up[2]);
            if let Some((x, y, _)) = self.seen(at) && x >= 0. && y >= 0. && (x as usize) < self.cols && (y as usize) < self.rows && at[0] > -10. {
                mirror = y as usize * self.cols + x as usize;
            }
        }
        Some(Spot { far: t, base, win: self.tint(hue, albedo * skin * open), mirror, desk: (n[1] > 0.9 && p[1] < 0.1).then_some((p[0], p[2])), lamp: false })
    }

    /// What there is to do next: a note, and then the weather.
    fn next_job(&mut self) {
        let n = self.count / 2;
        self.job = if self.count % 2 == 0 { &NOTES[(self.order.0 + n * 7) % NOTES.len()] } else { &WEATHER[(self.order.1 + n * 5) % WEATHER.len()] };
        self.count += 1;
        self.step = 0;
        self.verb = self.rng.pick(&VERBS);
        self.path.clear();
        self.done = 0;
    }

    /// When the prompt is typed, and it begins.
    fn typed(&self) -> f32 {
        self.job.ask.len() as f32 / 13. + 0.6
    }

    /// Seconds since something began outside, and how long it takes.
    fn act(&self) -> (f32, f32) {
        let long = match self.job.act {
            Act::Note => self.path.len() as f32 / 26. + 1.5,
            Act::Dark => 24.,
            Act::Whale => 32.,
            Act::Party => 30.,
            _ => 36.,
        };
        (self.time - self.typed() - 3.2, long)
    }

    fn doing(&self, act: Act) -> Option<f32> {
        let (t, long) = self.act();
        (self.job.act == act && t >= 0. && t < long).then_some(t)
    }

    fn write(&mut self, hue: u16, text: String) {
        self.log.push((hue, text));
        if self.log.len() > 40 {
            self.log.drain(..20);
        }
    }

    fn work(&mut self, dt: f32) {
        let (t, long) = self.act();
        if self.step == 0 && self.time >= self.typed() {
            self.step = 1;
            self.write(SLATE, format!("> {}", self.job.ask));
            if self.job.act == Act::Note {
                self.plan();
            }
        } else if self.step == 1 && t > -1.4 {
            self.step = 2;
            self.write(TEAL, format!("* {}", self.job.run));
        } else if self.step == 2 && t > long {
            self.step = 3;
            self.write(GOLD, format!("  {}", self.job.done));
            self.write(SLATE, String::new());
        } else if self.step == 3 && t > long + 20. {
            self.time = -1. - 3. * self.rng.next();
            self.next_job();
        }
        let ease = |now: f32, to: f32, slow: f32| now + (to - now) * (dt / slow).min(1.);
        let (pour, snow) = (self.doing(Act::Pour).is_some() || self.doing(Act::Storm).is_some(), self.doing(Act::Snow).is_some());
        self.rain = ease(self.rain, if snow { 0. } else if pour { 1. } else { 0.35 }, 2.5);
        self.snow = ease(self.snow, f32::from(snow), 3.);
        self.flash = ease(self.flash, 0., 0.22);
        if self.doing(Act::Storm).is_some() {
            self.strike -= dt;
            if self.strike < 0. {
                self.flash = 1.;
                // Often there is a second one right after the first.
                self.strike = if self.rng.next() < 0.45 { 0.35 } else { 3. + 4. * self.rng.next() };
            }
        } else {
            self.strike = 1.;
        }
    }

    /// Works out the way of the finger for the note.
    fn plan(&mut self) {
        let lines: Vec<&str> = self.job.note.split('~').collect();
        let wide = |l: &str| l.len() as f32 * 5.6 - 1.6;
        let most = lines.iter().map(|l| wide(l)).fold(4., f32::max);
        let high = lines.len() as f32 * 8.2 - 2.2;
        let g = (16.8 / most).min(10.8 / high).min(1.25);
        let (x0, mut y) = (0.2, 13.4 + high * g / 2.);
        for line in lines {
            let mut x = x0 - wide(line) * g / 2.;
            for c in line.bytes() {
                for stroke in strokes(c).split('|').filter(|s| !s.is_empty()) {
                    let points: Vec<(f32, f32)> = stroke.split(' ').map(|p| p.as_bytes()).map(|p| (f32::from(p[0] - b'0'), f32::from(p[1] - b'0'))).collect();
                    let mut last = None;
                    for (a, b) in points {
                        // By hand, so not quite straight.
                        let p = (x + (a + 0.25 * self.rng.next()) * g, y - (b + 0.3 * self.rng.next()) * g);
                        let from: (f32, f32) = last.unwrap_or(p);
                        let n = ((p.0 - from.0).hypot(p.1 - from.1) / 0.42).ceil().max(1.) as i32;
                        for i in 1..=n {
                            let k = i as f32 / n as f32;
                            self.path.push((from.0 + (p.0 - from.0) * k, from.1 + (p.1 - from.1) * k, last.is_some() || i == 1));
                        }
                        last = Some(p);
                    }
                    let end = last.unwrap_or_default();
                    self.path.extend([(end.0, end.1, false); 3]);
                }
                x += 5.6 * g;
            }
            y -= 8.2 * g;
        }
    }

    /// Wipes the glass at a cell, for so many seconds.
    fn wipe(&mut self, x: f32, y: f32, r: f32, secs: f32) {
        for row in (y - r * 0.5).round() as i32..=(y + r * 0.5).round() as i32 {
            for col in (x - r).round() as i32..=(x + r).round() as i32 {
                let (dx, dy) = ((col as f32 - x) / (r + 0.3), (row as f32 - y) / (r * 0.5 + 0.35));
                if dx * dx + dy * dy <= 1. && col >= 0 && row >= 0 && (col as usize) < self.cols && (row as usize) < self.rows {
                    let i = row as usize * self.cols + col as usize;
                    self.clear[i] = self.clear[i].max(secs);
                    self.beads[i] = 0.;
                    if secs >= KEEP {
                        self.strokes[i] = secs;
                    }
                }
            }
        }
    }

    /// What happens on the glass: the finger, the drops, and the fog that comes back.
    fn glass(&mut self, dt: f32) {
        for c in self.clear.iter_mut().chain(&mut self.strokes) {
            *c = (*c - dt).max(0.);
        }
        for b in &mut self.beads {
            *b = (*b - dt / 50.).max(0.);
        }
        let long = self.path.len();
        let upto = if let (Some(t), false) = (self.doing(Act::Note), self.path.is_empty()) { ((t * 26.) as usize).min(long) } else if self.step == 3 { long } else { self.done };
        for i in self.done..upto {
            let (x, y, on) = self.path[i];
            if on && let Some((x, y, _)) = self.seen([x, y, 0.]) {
                self.wipe(x, y, 1.45 * self.scale, KEEP);
                if self.rng.next() < 0.013 {
                    self.drops.push(Drop { x, y, size: 0.5, wait: 5. + 9. * self.rng.next(), wind: 0. });
                }
            }
        }
        self.done = self.done.max(upto);
        let wet = self.rain + 0.25 * self.snow;
        // New small drops.
        let many = (self.cells.len() as f32 * 0.0022 * wet * dt * 4.) + self.rng.next();
        for _ in 0..many as usize {
            let i = ((self.rng.next() * self.cells.len() as f32) as usize).min(self.cells.len() - 1);
            self.beads[i] = (self.beads[i] + 0.3 + 0.7 * self.rng.next()).min(1.);
        }
        if self.rng.next() < dt * wet * 7. && self.drops.len() < 70 {
            let x = self.rng.next();
            // Fewer on the left, where there is something to read.
            if x > 0.43 || self.rng.next() < 0.16 {
                let y = self.rng.next().powi(2) * 0.55;
                self.drops.push(Drop { x: x * self.cols as f32, y: y * self.rows as f32, size: 0.5 + 0.5 * self.rng.next(), wait: 0., wind: 0. });
            }
        }
        let mut drops = std::mem::take(&mut self.drops);
        for d in &mut drops {
            d.wait -= dt;
            if d.wait > 0. {
                continue;
            }
            if self.rng.next() < dt * 1.3 {
                // It gets stuck, and goes on a little to the side.
                d.wait = 0.3 + 2.4 * self.rng.next() * (1.2 - d.size);
                d.wind = (self.rng.next() - 0.5) * 2.4;
            }
            let way = (4. + 15. * d.size) * self.scale * dt;
            let from = d.y;
            d.y += way;
            d.x += d.wind * dt * self.scale;
            let mut y = from;
            while y < d.y {
                self.wipe(d.x, y, 0.55 + 0.5 * d.size, 7. + 7. * d.size);
                y += 0.5;
            }
            if self.rng.next() < dt * 2.5 && d.y as usize > 1 && (d.y as usize) < self.rows && d.x >= 0. && (d.x as usize) < self.cols {
                self.beads[(d.y as usize - 1) * self.cols + d.x as usize] = 0.6;
            }
        }
        drops.retain(|d| d.y < self.rows as f32 * 0.86 && d.x > -2. && d.x < self.cols as f32 + 2.);
        self.drops = drops;
    }

    /// If there is power at a distance: the lights go out from the end of the street to us, and come back.
    fn power(&self, far: f32) -> f32 {
        let Some(t) = self.doing(Act::Dark) else { return 1. };
        let (off, far) = (t < 14., far.min(200.));
        let (t, late) = if off { (t, (200. - far) / 42.) } else { (t - 14., far / 42.) };
        let on = (t < late) == off;
        // It flickers when it changes.
        if (t - late).abs() < 0.5 { if hash(self.tick, far as i64 / 9) < 0.5 { 1. } else { 0.1 } } else { f32::from(on) }
    }

    /// The street with all that moves in it, as light.
    fn street(&mut self) {
        let slow = self.tick / 3;
        let power: Vec<f32> = (0..52).map(|i| self.power(i as f32 * 5.)).collect();
        let evening = (self.clock / 23.) as i64;
        let flash = self.flash;
        for (i, v) in self.view.iter().enumerate() {
            let mut c = v.base;
            if v.id != 0 {
                // Now and then somebody turns a light on or off.
                let on = v.id < 0 || hash(v.id, (evening + v.id % 97) / 97 + 5) < 0.55;
                let k = if on { power[(v.at / 5.).min(51.) as usize] } else { 0.07 };
                c = add(c, mul(v.shine, k));
            }
            if v.wet {
                c = mul(c, 0.85 + 0.3 * hash(i as i64 / 3, slow + i as i64 % 5));
            }
            if flash > 0.02 {
                c = add(c, if v.sky { [0.62 * flash, 0.6 * flash, 0.8 * flash] } else { mul(v.base, 5. * flash) });
            }
            if self.snow > 0.05 && v.wet {
                c = add(c, [self.snow * (0.1 + 0.2 * self.grain[i]); 3]);
            }
            self.light[i] = c;
            self.far[i] = v.far;
        }
        self.signs.fill(0);
        self.wires();
        self.star();
        self.neon();
        self.lamps();
        self.train();
        self.cars();
        self.people();
        if let Some(t) = self.doing(Act::Whale) {
            self.whale(t);
        }
        if let Some(t) = self.doing(Act::Party) {
            self.fireworks(t);
        }
        self.falling();
    }

    /// A small flat thing outside that shines or doesn't, and what the wet road makes of it.
    fn patch(&mut self, at: V, half: (f32, f32), light: V, wet: f32) {
        let Some((x, y, far)) = self.spot(at) else { return };
        let k = self.focal / far;
        let (w, h) = ((half.0 * k).max(0.5), (half.1 * k * 0.5).max(0.5));
        self.cover(x, y, (w, h), far, light, 0);
        if wet > 0. {
            let Some((_, low, _)) = self.spot([at[0], -at[1] * 1.15, at[2]]) else { return };
            let Some((_, high, _)) = self.spot([at[0], 0., at[2]]) else { return };
            let slow = self.tick / 2;
            for row in high.max(0.) as usize..(low.max(high + 1.) as usize + 1).min(self.rows) {
                let fade = 1. - (row as f32 - high) / (low - high + 1.).max(1.) * 0.75;
                let sway = (hash(row as i64, slow) - 0.5) * 2.;
                for col in (x + sway - w).max(0.) as usize..((x + sway + w).max(0.) as usize + 1).min(self.cols) {
                    let i = row * self.cols + col;
                    if self.view[i].wet && self.far[i] > far * 0.3 && hash(row as i64, slow + 9) > 0.25 {
                        self.light[i] = add(self.light[i], mul(light, wet * fade.max(0.)));
                    }
                }
            }
        }
    }

    /// Fills cells around a place outside, if nothing closer is there.
    fn cover(&mut self, x: f32, y: f32, (w, h): (f32, f32), far: f32, light: V, char: u8) {
        for row in (y - h).round().max(0.) as usize..((y + h).round().max(0.) as usize).min(self.rows) {
            for col in (x - w).round().max(0.) as usize..((x + w).round().max(0.) as usize).min(self.cols) {
                let i = row * self.cols + col;
                if self.far[i] >= far {
                    (self.light[i], self.signs[i], self.far[i]) = (light, char, far);
                }
            }
        }
    }

    /// The cables that hold the spark.
    fn wires(&mut self) {
        for side in [-1f32, 1.] {
            for j in 0..60 {
                let k = j as f32 / 59.;
                let edge = SPARK[0] + side * SIZE * 0.4;
                let p = [edge + (side * WALL - edge) * k, SPARK[1] + SIZE * 0.5 + 2. * k * k, SPARK[2]];
                if let Some((x, y, far)) = self.spot(p) {
                    let light = self.tint(SLATE, 0.28);
                    self.cover(x, y, (0.5, 0.5), far, light, if side < 0. { b'\\' } else { b'/' });
                }
            }
        }
    }

    /// The Claude spark, as a large neon lamp over the street.
    fn star(&mut self) {
        let Some((cx, cy, far)) = self.spot(SPARK) else { return };
        let r = SIZE * self.focal / far;
        let (spin, breath) = (self.phase(0.035), 1. + 0.03 * self.phase(0.7).sin());
        let hot = if hash(self.tick / 2, 77) < 0.02 { 0.55 } else { 0.96 + 0.04 * self.phase(1.9).sin() };
        for row in (cy - r * 0.6).max(0.) as usize..((cy + r * 0.6).max(0.) as usize + 1).min(self.rows) {
            for col in (cx - r * 1.2).max(0.) as usize..((cx + r * 1.2).max(0.) as usize + 1).min(self.cols) {
                let i = row * self.cols + col;
                let (x, y) = ((col as f32 + 0.5 - cx) / r, (row as f32 + 0.5 - cy) * 2. / r);
                let gap = spark(x, y, spin, breath).0;
                if gap < 0.02 && self.far[i] >= far {
                    let d = x.hypot(y);
                    // Gold in the middle, and clay at the tips.
                    self.light[i] = mul(mix(self.tint(GOLD, 0.98), self.tint(CLAY, 0.74), smooth(d * 3.4 - 0.35)), hot);
                    (self.far[i], self.signs[i]) = (far, 0);
                }
            }
        }
        // Its light on the wet road.
        let slow = self.tick / 2;
        for row in self.level as usize..self.rows {
            let down = (row as f32 - self.level) / self.rows as f32;
            let wide = r * (0.35 + 1.3 * down);
            let sway = (hash(row as i64, slow) - 0.5) * r * 0.25;
            for col in (cx - 2.5 * wide).max(0.) as usize..((cx + 2.5 * wide).max(0.) as usize).min(self.cols) {
                let i = row * self.cols + col;
                let off = (col as f32 - cx - sway) / wide;
                if self.view[i].wet && self.view[i].far > 20. {
                    let k = 0.52 * (-off * off).exp() * (0.35 + 0.65 * hash(row as i64, slow / 2 + 3)) * smooth(down * 14.) * hot;
                    self.light[i] = add(self.light[i], self.tint(CLAY, k));
                }
            }
        }
    }

    fn neon(&mut self) {
        for (n, &(x, y, z, hue, down, text)) in SIGNS.iter().enumerate() {
            let Some((cx, cy, far)) = self.spot([x, y, z]) else { continue };
            // One of them has a loose wire.
            let hum = if n == 1 && hash(self.tick / 2, 5) < 0.16 { 0.25 } else { 1. };
            let k = self.power(z) * hum;
            let light = self.tint(hue, 0.06 + 0.86 * k);
            let back = self.tint(hue, 0.05 + if z < 40. { 0.3 } else { 0.16 } * k);
            let lines: Vec<String> = if down { text.chars().map(|c| format!(" {c} ")).collect() } else { text.split('~').map(|l| format!(" {l:^9} ")).collect() };
            let wide = lines[0].len() as f32;
            // Close to us there is a row between the lines.
            let gap = if z < 40. { 2. } else { 1. };
            let high = lines.len() as f32 * gap + 1.;
            let (left, top) = ((if x < 0. { cx } else { cx - wide - 2. }).round(), (cy - high / 2.).round());
            self.cover(left + wide / 2. + 1., top + high / 2., (wide / 2. + 1., high / 2. + 0.5), far, back, 0);
            for row in 0..=high as i32 {
                for side in [0., wide + 1.] {
                    self.cover(left + side + 0.5, top + row as f32 + 0.5, (0.5, 0.5), far, mul(light, 0.75), b'|');
                }
            }
            for (j, line) in lines.iter().enumerate() {
                for (i, c) in line.bytes().enumerate().filter(|c| c.1 != b' ') {
                    self.cover(left + 1.5 + i as f32, top + 1.5 + j as f32 * gap, (0.5, 0.5), far, light, c);
                }
            }
        }
    }

    fn lamps(&mut self) {
        for (i, z) in [26., 40., 64., 86., 112., 146., 190.].into_iter().enumerate() {
            for side in [-1., 1.] {
                let k = self.power(z);
                self.patch([side * 7.6, 3.2, z], (0.07, 3.4), self.tint(SLATE, 0.16), 0.);
                self.patch([side * 6.9, 6.6, z], (0.75, 0.22), self.tint(GOLD, 0.1 + 0.85 * k), if i % 2 == 0 { 0.5 * k } else { 0.3 * k });
            }
        }
        // The traffic light at the corner.
        let t = self.clock % 26.;
        let (hue, y) = if t < 12. { (TEAL, 4.6) } else if t < 14. { (GOLD, 5.2) } else { (ROSE, 5.8) };
        let k = self.power(44.);
        for x in [-6.4, 6.4] {
            self.patch([x, 2.6, 43.], (0.08, 2.6), self.tint(SLATE, 0.16), 0.);
            self.patch([x, 5.2, 42.9], (0.32, 1.1), self.tint(SLATE, 0.07), 0.);
            self.patch([x, y, 42.8], (0.3, 0.3), self.tint(hue, 0.1 + 0.9 * k), 0.75 * k);
        }
    }

    /// A train on a bridge over the street.
    fn train(&mut self) {
        let t = (self.clock % 47.) as f32;
        let (x0, go) = ((t - 6.) * 16. - 90., t < 20.);
        if !go {
            return;
        }
        for car in 0..5 {
            let x = x0 - car as f32 * 15.;
            if x.abs() > 40. {
                continue;
            }
            self.patch([x, 10.6, RAIL - 1.], (7.1, 1.8), self.tint(TEAL, 0.2), 0.);
            for w in 0..6 {
                self.patch([x - 5.6 + w as f32 * 2.25, 11., RAIL - 1.5], (0.8, 0.75), self.tint(GOLD, 0.85), 0.2);
            }
        }
    }

    fn cars(&mut self) {
        // One lane comes towards us, and one goes away.
        for (lane, gap, speed, n) in [(-3.2f32, 74., 11., 3), (3.2, 61., 9., 4)] {
            let round = gap * n as f32;
            for i in 0..n {
                let way = (self.clock * speed + f64::from(i as f32 * gap + 9. * hash(i, 8))) % f64::from(round);
                let z = if lane < 0. { 18. + round - way as f32 } else { 18. + way as f32 };
                let hue = [GOLD, SLATE, ROSE, BLUE, TEAL][(hash(i + lane as i64 * 9, 3) * 5.) as usize];
                let x = lane + 0.3 * (z * 0.07).sin();
                let under = 0.16 + 0.1 * self.power(z);
                self.patch([x, 0.85, z], (1.05, 0.55), self.tint(hue, under), 0.);
                self.patch([x, 1.65, z], (0.8, 0.3), self.tint(SLATE, 0.14), 0.);
                let (light, size) = if lane < 0. { (self.tint(GOLD, 1.), 0.26) } else { (self.tint(ROSE, 0.85), 0.22) };
                for side in [-0.75, 0.75] {
                    self.patch([x + side, 0.8, z - 0.1], (size, 0.2), light, if lane < 0. { 0.55 } else { 0.5 });
                }
            }
        }
    }

    /// People with umbrellas.
    fn people(&mut self) {
        for i in 0..11i64 {
            let (a, b) = (hash(i, 21), hash(i, 22));
            let way = (self.clock * f64::from(0.9 + 0.5 * a) + f64::from(b * 90.)) % 90.;
            let z = 24. + if i % 2 == 0 { way as f32 } else { 90. - way as f32 };
            let x = (if i % 3 == 0 { -1. } else { 1. }) * (8.2 + 1.8 * a);
            let step = 0.08 * ((self.clock * 5.) as f32 % TAU + a * 9.).sin();
            self.patch([x, 0.85, z], (0.24 + step, 0.85), self.tint(SLATE, 0.13), 0.);
            self.patch([x, 2.05, z], (0.72, 0.28), self.tint([ROSE, TEAL, GOLD, CLAY, BLUE][i as usize % 5], 0.34), 0.25);
        }
    }

    /// DeepSeek's whale, from one end of the side street to the other.
    fn swims(&self, t: f32) -> V {
        let k = t / 32.;
        [-36. + 72. * k, 11.6 + 1.2 * self.phase(0.5).sin(), (CORNER.0 + CORNER.1) / 2.]
    }

    fn whale(&mut self, t: f32) {
        const SIZE: f32 = 0.66;
        let at = self.swims(t);
        let (yaw, pitch) = (0.1f32, 0.06 * self.phase(0.5).cos());
        let (sin, cos) = pitch.sin_cos();
        // Its own x is ahead.
        let own = |d: V| {
            let d = turn(d, -yaw);
            [(d[0] * cos + d[1] * sin) / SIZE, (d[1] * cos - d[0] * sin) / SIZE, d[2] / SIZE]
        };
        let Some((x, y, far)) = self.spot(at) else { return };
        let (o, beat, k) = (own([-at[0], HIGH - at[1], -at[2]]), self.phase(1.3), self.focal / far * SIZE);
        for row in (y - 6. * k).max(0.) as usize..((y + 5. * k).max(0.) as usize).min(self.rows) {
            for col in (x - 24. * k).max(0.) as usize..((x + 20. * k).max(0.) as usize).min(self.cols) {
                let i = row * self.cols + col;
                let d = own(self.outward(col, row));
                let Some((from, _)) = enter(Shape::Box, &[-18., 14.5, -7., 8., -9., 9.], o, d) else { continue };
                let to = self.far[i].min(far * 1.6);
                let Some((t, n)) = house::strike(o, d, (from, to), beat) else { continue };
                let p = along(o, d, t);
                let eye = (p[0] - 8.6).hypot(p[1] - 0.2);
                let belly = p[1] < -1.3 && p[0] > -7.;
                // The shops light it from below, and the spark from above.
                let k = 0.2 + 0.34 * n[1].max(0.) + 0.14 * (-n[1]).max(0.) + 0.22 * (-n[2]).max(0.) + if belly { 0.22 } else { 0. };
                self.light[i] = if eye < 0.6 { [0.; 3] } else if eye < 1.15 { self.tint(SLATE, 0.9) } else { add(self.tint(BLUE, k), self.tint(CLAY, 0.16 * n[1].max(0.))) };
                (self.far[i], self.signs[i]) = (t, 0);
            }
        }
    }

    fn fireworks(&mut self, t: f32) {
        for j in 0..36i64 {
            let age = t - 0.6 - j as f32 * 0.74;
            if !(0. ..3.4).contains(&age) {
                continue;
            }
            let salt = self.count as i64 * 100 + j;
            let (x, y) = (self.cols as f32 * (0.5 + 0.3 * hash(salt, 1)), self.rows as f32 * (0.07 + 0.2 * hash(salt, 2)));
            let hue = [ROSE, GOLD, TEAL, CLAY, VIOLET, BLUE][(hash(salt, 3) * 6.) as usize];
            if age < 0.7 {
                // On its way up.
                let low = self.rows as f32 * 0.45;
                let light = self.tint(GOLD, 0.7);
                self.cover(x, low + (y - low) * smooth(age / 0.7), (0.5, 1.), 250., light, b'|');
                continue;
            }
            let age = age - 0.7;
            let (open, left) = (1. - (-age * 2.6).exp(), (1. - age / 2.7).max(0.));
            let size = (19. + 17. * hash(salt, 4)) * self.scale;
            for p in 0..210i64 {
                let a = p as f32 * 2.399;
                let r = ((p as f32 + 0.5) / 210.).sqrt() * size * open;
                let (px, py) = (x + a.cos() * r, y + (a.sin() * r + age * age * 2.4 * self.scale) * 0.5);
                // The middle goes out first.
                let k = (left * 1.5 - 0.7 * (1. - r / size.max(1.))) * (0.6 + 0.5 * hash(p, self.tick));
                if k < 0.1 {
                    continue;
                }
                let char = if left > 0.6 { b'*' } else if left > 0.3 { b'+' } else { b'.' };
                let light = self.tint(if p % 9 == 0 { SLATE } else { hue }, k);
                self.cover(px, py, (0.5, 0.5), 250., light, char);
            }
            if age < 0.3 {
                let light = self.tint(hue, 0.3);
                for i in (0..self.light.len()).filter(|&i| self.view[i].sky) {
                    self.light[i] = add(self.light[i], mul(light, 0.6));
                }
            }
        }
    }

    /// Rain and snow between us and the street.
    fn falling(&mut self) {
        let area = self.scale * self.cols as f32;
        let t = (self.clock % 3600.) as f32;
        for j in 0..(area * 1.9 * self.rain) as i64 {
            let (a, b) = (hash(j, 31), hash(j, 32));
            let fall = t * (1.1 + 0.9 * b) + a * 7.;
            let (x, y) = (hash(j, fall as i64) * self.cols as f32, fall.fract() * self.rows as f32 * 0.8);
            let long = if b > 0.6 { 1 + (2.4 * self.rain) as i32 } else { 1 };
            for k in 0..long {
                self.flake(x - 0.35 * k as f32, y - k as f32, if b > 0.6 { b'|' } else { b'\'' }, 0.13 + (0.06 + 0.16 * self.rain) * b);
            }
        }
        for j in 0..(area * 3.6 * self.snow) as i64 {
            let (a, b) = (hash(j, 33), hash(j, 34));
            let fall = t * (0.07 + 0.11 * b) + a * 7.;
            let x = hash(j, fall as i64) * self.cols as f32 + (t * 0.8 + a * 9.).sin() * 5. * self.scale;
            self.flake(x, fall.fract() * self.rows as f32 * 0.8, if b > 0.8 { b'*' } else if b > 0.4 { b'o' } else { b'.' }, 0.3 + 0.5 * b);
        }
    }

    fn flake(&mut self, x: f32, y: f32, char: u8, k: f32) {
        if x >= 0. && y >= 0. && (x as usize) < self.cols && (y as usize) < self.rows {
            let i = y as usize * self.cols + x as usize;
            if self.signs[i].is_ascii_alphanumeric() {
                return;
            }
            self.light[i] = add(mul(self.light[i], 0.9), self.tint(SLATE, k));
            self.signs[i] = char;
        }
    }

    /// Blurs the street, as the fog does.
    fn soften(&mut self) {
        self.blur.copy_from_slice(&self.light);
        let (wide, high) = (((6.5 * self.scale) as usize).max(1), ((3.3 * self.scale) as usize).max(1));
        let mut line = vec![[0f32; 3]; self.cols.max(self.rows)];
        for _ in 0..2 {
            for row in 0..self.rows {
                smear(&mut self.blur, row * self.cols, 1, self.cols, wide, &mut line);
            }
            for col in 0..self.cols {
                smear(&mut self.blur, col, self.cols, self.rows, high, &mut line);
            }
        }
    }

    /// The glass: what can be seen through it, the fog, and the drops.
    fn pane(&mut self) {
        for i in 0..self.cells.len() {
            if self.room[i].is_some() {
                continue;
            }
            let (sharp, soft, own) = (self.light[i], self.blur[i], self.grain[i]);
            let fog = self.fog[i] * (1. - smooth(self.clear[i] / 5.));
            let row = i / self.cols;
            if self.strokes[i] > 0. {
                // All the light of the street comes through where a finger was.
                let x = (i % self.cols) as f32 / self.cols as f32 / 0.43;
                let light = mix(self.tint(ROSE, 0.8), self.tint(GOLD, 0.84), smooth(x * 1.3 - 0.15));
                let k = smooth(self.strokes[i] / 14.) * (0.84 + 0.16 * self.power(20.)) + 0.1 * (own - 0.5);
                self.cells[i] = self.ink(SOLID, add(mul(light, k), mul(self.mist[i], 1. - k.min(1.))), own);
                continue;
            }
            if self.beads[i] > 0.45 && own < if fog > 0.4 { 0.2 } else { 0.13 } && self.signs[i] == 0 && sharp[0] < 0.6 {
                // A drop shows the street upside down, and brighter.
                let other = (2. * self.level - row as f32).clamp(0., self.rows as f32 - 1.) as usize * self.cols + i % self.cols;
                let light = add(mul(self.blur[other], 1.5), add(mul(soft, 0.5), [0.07; 3]));
                self.cells[i] = self.ink(b" ....,,ooo", light, own);
                continue;
            }
            if fog < 0.4 {
                // Lights have a halo in the rain.
                let own_light = sharp[0].max(sharp[1]).max(sharp[2]);
                let light = add(mul(sharp, 1. - 0.5 * fog), mul(soft, (0.34 + 0.5 * fog) * (1. - own_light).max(0.)));
                self.cells[i] = self.ink(SOLID, light, own);
                if self.signs[i] != 0 && self.cells[i] >> 7 != 0 {
                    self.cells[i] = self.cells[i] & !127 | u16::from(self.signs[i]);
                }
            } else {
                let light = add(mul(soft, 1.5), mul(self.mist[i], fog * (1. + 0.7 * self.flash)));
                self.cells[i] = self.ink(FOG, light, 0.5 + (own - 0.5) * 0.5);
            }
        }
        for d in 0..self.drops.len() {
            let Drop { x, y, size, .. } = self.drops[d];
            if x < 0. || y < 0. || x as usize >= self.cols || y as usize >= self.rows {
                continue;
            }
            let i = y as usize * self.cols + x as usize;
            if self.room[i].is_none() {
                let light = add(mul(self.blur[i], 1.6), [0.2; 3]);
                self.cells[i] = self.ink(if size > 0.75 { b" ..oo000OO" } else { b" ..,,ooooo" }, light, 0.5);
            }
        }
    }

    /// The frame, the desk and what stands on it.
    fn inside(&mut self) {
        let mut all = [0.; 3];
        for i in (0..self.blur.len()).step_by(37) {
            all = add(all, self.blur[i]);
        }
        let all = mul(all, 37. / self.blur.len() as f32 * 1.5);
        let (cx, cz) = self.clawd;
        for (i, s) in self.room.iter().enumerate() {
            let Some(s) = s else { continue };
            let mut light = add(s.base, std::array::from_fn(|k| s.win[k] * all[k]));
            if s.mirror != usize::MAX {
                light = add(light, mul(self.blur[s.mirror], 0.34));
            }
            if let Some((x, z)) = s.desk {
                // Clawd's shadow, away from the lamp.
                let (dx, dz) = (x - cx + 1.2, z - cz);
                light = mul(light, 1. - 0.6 * (-(dx * dx / 15. + dz * dz / 5.)).exp());
            }
            self.cells[i] = self.ink(SOLID, light, self.grain[i]);
        }
        // Steam over the cup.
        let t = (self.clock % 3600.) as f32;
        for j in 0..9 {
            let life = (t * 0.17 + j as f32 / 9.).fract();
            let p = [16.2 + 0.7 * (life * 7. + j as f32 + t * 0.5).sin() * life, 3. + 4.6 * life, -9.];
            if let Some((x, y, _)) = self.seen(p) {
                let char = if life < 0.5 { b"()"[j % 2] } else { b"~'"[j % 2] };
                put(&mut self.cells, self.cols, &[char], x as i32, y as i32, 1 + if life < 0.3 { 4 } else if life < 0.65 { 3 } else { 2 });
            }
        }
    }

    /// Where the finger is now.
    fn finger(&self) -> Option<(f32, f32)> {
        self.doing(Act::Note).filter(|_| self.done < self.path.len())?;
        self.path.get(self.done).map(|p| (p.0, p.1))
    }

    fn walk(&mut self, dt: f32) {
        // It goes to the glass a little before it starts, but not behind the laptop.
        let soon = self.job.act == Act::Note && self.step == 2 && self.done < self.path.len();
        let to = if soon { ((self.path[self.done].0 + 1.5).clamp(4.5, 7.), -4.) } else { HOME };
        let (dx, dz) = (to.0 - self.clawd.0, to.1 - self.clawd.1);
        let long = dx.hypot(dz);
        let way = long.min(9. * dt);
        self.walks = long > 0.5;
        if long > 0.01 {
            self.clawd = (self.clawd.0 + dx / long * way, self.clawd.1 + dz / long * way);
            self.walked += way;
        }
        let out = matches!(self.job.act, Act::Whale | Act::Party | Act::Storm) && self.act().0 > 9. && self.act().0 < self.act().1;
        let look = if soon { 2.55 } else if out { -0.85 } else if self.time > 0. && self.step == 0 { 0.75 } else { -0.05 + 0.25 * (self.clock * 0.13).sin() as f32 };
        self.look += (look - self.look) * (dt * 4.).min(1.);
    }

    fn crab(&mut self) {
        const SIZE: f32 = 0.86;
        let (x, z) = self.clawd;
        let types = self.step == 0 && self.time > 0.;
        let tap = |s: f64| if types { 0.55 * (((self.clock * s) as i64 % 2) as f32) } else { 0. };
        let cheer = if self.doing(Act::Party).is_some() { 1.3 * self.phase(5.).sin().abs() } else { 0. };
        let finger = self.finger();
        let arms = (0.1 + tap(6.3) + cheer, 0.1 + tap(5.1) + cheer + if finger.is_some() { 1.7 } else { 0. });
        let parts = art::crab(CLAY, arms, self.walks.then_some(self.walked * 2.6), self.clock % 4.9 < 0.2);
        let at = [x, 0., z];
        let Some((cx, cy, far)) = self.seen([x, 2.4, z]) else { return };
        let (k, o) = (self.focal / far, turn(std::array::from_fn(|k| (EYE[k] - at[k]) / SIZE), -self.look));
        let mut all = self.blur.get(self.level as usize * self.cols + self.cols / 2).copied().unwrap_or_default();
        all = add(mul(all, 0.5), [0.1 + 0.5 * self.flash; 3]);
        for row in (cy - 2.6 * k).max(0.) as usize..((cy + 2. * k).max(0.) as usize).min(self.rows) {
            for col in (cx - 6. * k).max(0.) as usize..((cx + 6. * k).max(0.) as usize).min(self.cols) {
                let i = row * self.cols + col;
                let d = self.ray(col, row);
                let Some((t, n, part)) = meet(parts.iter(), o, turn(d.map(|c| c / SIZE), -self.look)) else { continue };
                if self.room[i].as_ref().is_some_and(|s| s.far < t) {
                    continue;
                }
                let n = turn(n, self.look);
                let p = along(EYE, d, t);
                let to = unit(std::array::from_fn(|k| LAMP[k] + if k == 1 { 3. } else { 0. } - p[k]));
                let k = 0.52 + 0.16 * n[1].max(0.) + 0.36 * dot(n, to).max(0.) + 0.07 * (-n[2]).max(0.);
                self.cells[i] = if part.2 == 0 { cell(b' ', 0) } else {
                    let back: V = std::array::from_fn(|j| all[j] * (0.5 * n[1].max(0.) + 0.5 * n[2].max(0.)));
                    self.ink(SOLID, add(self.tint(CLAY, k), back), self.grain[i])
                };
            }
        }
        // The stick it writes with.
        if let Some(tip) = finger {
            let (Some(a), Some(b)) = (self.seen([x + 2.6, 4.6, z + 1.]), self.seen([tip.0, tip.1, -0.2])) else { return };
            let n = (b.1 - a.1).abs().max((b.0 - a.0).abs() * 0.5).ceil().max(1.) as i32;
            let lean = (b.0 - a.0) / (a.1 - b.1).abs().max(0.1);
            for j in 0..=n {
                let k = j as f32 / n as f32;
                let char = if j == n { b'O' } else if lean > 0.7 { b'/' } else if lean < -0.7 { b'\\' } else { b'|' };
                let color = if j == n { 1 + SLATE * 7 + 6 } else { 1 + GOLD * 7 + 4 };
                put(&mut self.cells, self.cols, &[char], (a.0 + (b.0 - a.0) * k) as i32, (a.1 + (b.1 - a.1) * k) as i32, color);
            }
        }
    }

    /// Claude Code on the laptop.
    fn laptop(&mut self) {
        let [left, right, top, low] = self.screen;
        if right < left + 24 || low < top + 6 {
            return;
        }
        let (wide, high) = (right - left - 4, low - top - 4);
        put(&mut self.cells, self.cols, b"* Claude Code", left as i32 + 2, top as i32 + 1, 1 + CLAY * 7 + 5);
        put(&mut self.cells, self.cols, b"~/weather", right as i32 - 11, top as i32 + 1, 1 + SLATE * 7 + 3);
        let mut lines: Vec<(u16, u16, String)> = self.log.iter().map(|l| (l.0, if l.1.starts_with('>') { 5 } else { 4 }, l.1.clone())).collect();
        let t = self.time;
        if self.step == 0 {
            let n = ((t.max(0.) * 13.) as usize).min(self.job.ask.len());
            let caret = if self.clock % 1. < 0.6 { "_" } else { "" };
            lines.push((SLATE, 5, format!("> {}{caret}", &self.job.ask[..n])));
        } else if self.step < 3 {
            let spin = ["*", "+", "x", "+"][(self.clock * 3.) as usize % 4];
            lines.push((CLAY, 5, format!("{spin} {}... ({}s)", self.verb, (t - self.typed()).max(0.) as i32)));
        } else if self.clock % 1. < 0.6 {
            lines.push((SLATE, 5, "> _".into()));
        } else {
            lines.push((SLATE, 5, ">".into()));
        }
        let from = lines.len().saturating_sub(high);
        for (row, (hue, k, text)) in (top as i32 + 3..).zip(&lines[from..]) {
            put(&mut self.cells, self.cols, &text.as_bytes()[..text.len().min(wide)], left as i32 + 2, row, 1 + hue * 7 + k);
        }
    }

    /// What is said now: if it's the whale, the words, and for how long already.
    fn says(&self) -> Option<(bool, &'static str, f32)> {
        let (t, long) = self.act();
        let first = if self.job.act == Act::Note { long + 0.8 } else { 2.5 };
        let second = first.max(long) + if self.job.act == Act::Note { 7. } else { 1.5 };
        let on = |from: f32| (from..from + 5.).contains(&t).then(|| t - from);
        if self.job.act == Act::Whale && let Some(t) = on(12.) {
            return Some((true, WHALE_SAYS[self.count / 2 % WHALE_SAYS.len()], t));
        }
        on(first).map(|t| (false, self.job.says[0], t)).or(on(second).map(|t| (false, self.job.says[1], t)))
    }

    fn talk(&mut self) {
        let Some((whale, text, t)) = self.says() else { return };
        let n = ((t * 22.) as usize).min(text.len());
        if n == 0 {
            return;
        }
        let (at, color) = if whale {
            let Some(t) = self.doing(Act::Whale) else { return };
            let p = self.swims(t);
            (self.spot([p[0], p[1] + 5.6, p[2]]), 1 + BLUE * 7 + 5)
        } else {
            (self.seen([self.clawd.0, 6.3, self.clawd.1]), 1 + GOLD * 7 + 6)
        };
        let Some((x, y, _)) = at else { return };
        say(&mut self.cells, self.cols, text, n, x as i32 - text.len() as i32 / 2, y as i32, color);
    }
}

fn add(a: V, b: V) -> V {
    std::array::from_fn(|k| a[k] + b[k])
}

fn mul(a: V, k: f32) -> V {
    a.map(|c| c * k)
}

fn mix(a: V, b: V, k: f32) -> V {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}

/// The mean of `reach` cells to both sides, for a line of cells.
fn smear(cells: &mut [V], from: usize, step: usize, n: usize, reach: usize, line: &mut [V]) {
    for (i, out) in line[..n].iter_mut().enumerate() {
        *out = cells[from + i * step];
    }
    let at = |i: isize| line[i.clamp(0, n as isize - 1) as usize];
    let (r, part) = (reach as isize, 1. / (2 * reach + 1) as f32);
    let mut sum = (-r..=r).fold([0.; 3], |s, i| add(s, at(i)));
    for i in 0..n as isize {
        cells[from + i as usize * step] = mul(sum, part);
        sum = add(sum, add(at(i + r + 1), mul(at(i - r), -1.)));
    }
}

/// The houses along the street, and the bridge. The last number says if it's a plain thing without windows.
fn town() -> Vec<Thing> {
    let mut all = Vec::new();
    // On each side: from, to, how high, and the hue.
    let left = [(2., CORNER.0, 46., VIOLET), (CORNER.1, 88., 20., SLATE), (88., RAIL - 7., 26., ROSE), (RAIL + 7., 176., 24., VIOLET), (176., 240., 40., SLATE)];
    let right = [(2., CORNER.0, 17.5, SLATE), (CORNER.1, 84., 17., CLAY), (84., RAIL - 7., 23., VIOLET), (RAIL + 7., 180., 30., SLATE), (180., 240., 23., ROSE)];
    for (side, row) in [(-1f32, left), (1., right)] {
        for (from, to, high, hue) in row {
            let (a, b) = (side * WALL, side * (WALL + 24.));
            all.push((Shape::Box, [a.min(b), a.max(b), 0., high, from, to], hue, 1., 0));
            // Something stands on most roofs, further back.
            let (c, d) = (side * (WALL + 5.), side * (WALL + 9.));
            all.push((Shape::Box, [c.min(d), c.max(d), high, high + 3.6, from + 7., from + 12.], SLATE, 0.09, 1));
        }
    }
    // Towers far away.
    for i in 0..15i64 {
        let x = -150. + 21. * i as f32 + 9. * hash(i, 11);
        let high = 26. + 34. * hash(i, 12) * if i % 3 == 0 { 1.1 } else { 0.5 };
        all.push((Shape::Box, [x, x + 13. + 9. * hash(i, 13), 0., high, 270. + 40. * hash(i, 14), 330.], if i % 2 == 0 { VIOLET } else { SLATE }, 1., 0));
    }
    // The bridge with the rails.
    all.push((Shape::Box, [-60., 60., 7.2, 8.6, RAIL - 2.5, RAIL + 2.5], SLATE, 0.16, 1));
    for x in [-9.4, 9.4] {
        all.push((Shape::Box, [x - 0.5, x + 0.5, 0., 7.2, RAIL - 1., RAIL + 1.], SLATE, 0.12, 1));
    }
    all
}

/// What is in the room, in groups that are turned together.
fn furniture() -> Vec<(V, f32, Vec<Thing>)> {
    let mut fixed = vec![
        (Shape::Box, [-90., 140., -3., 0., -42., 0.4], GOLD, 0.5, WOOD),
        // The frame, and the wall around it.
        (Shape::Box, [-11.2, 90., 0., 0.8, -1.3, 0.8], GOLD, 0.85, PLAIN),
        (Shape::Box, [-90., -10., 0., 90., -0.8, 0.8], VIOLET, 0.5, PLAIN),
        (Shape::Box, [10.4, 11.5, 0.8, 90., -0.8, 0.5], GOLD, 0.85, PLAIN),
        (Shape::Box, [38., 39., 0.8, 90., -0.8, 0.5], GOLD, 0.85, PLAIN),
        (Shape::Box, [-11.2, 90., 29., 31., -0.8, 0.5], GOLD, 0.85, PLAIN),
        (Shape::Box, [48., 90., 0.2, 90., -3., -1.8], ROSE, 0.55, CLOTH),
        // The cup.
        (Shape::Tube, [15., 17.4, 0., 2.7, -10.2, -7.8], TEAL, 0.9, PLAIN),
        (Shape::Box, [17.2, 18.1, 0.7, 2., -9.2, -8.8], TEAL, 0.9, PLAIN),
        // A duck, for hard problems.
        (Shape::Ball, [20.4, 23.4, 0., 1.9, -12.1, -9.9], GOLD, 1.15, PLAIN),
        (Shape::Ball, [20.2, 21.9, 1.4, 3.1, -11.9, -10.2], GOLD, 1.15, PLAIN),
        (Shape::Box, [19.6, 20.4, 1.9, 2.3, -11.4, -10.7], CLAY, 1.2, PLAIN),
        // The lamp.
        (Shape::Tube, [LAMP[0] - 1.3, LAMP[0] + 1.3, 0., 0.5, LAMP[2] - 1.3, LAMP[2] + 1.3], SLATE, 0.8, SHINES),
        (Shape::Tube, [LAMP[0] - 0.25, LAMP[0] + 0.25, 0., 3.4, LAMP[2] - 0.25, LAMP[2] + 0.25], SLATE, 0.8, SHINES),
        (Shape::Ball, [LAMP[0] - 2.4, LAMP[0] + 2.4, 3., 6.6, LAMP[2] - 2.4, LAMP[2] + 2.4], GOLD, 1., SHINES),
        // A plant.
        (Shape::Tube, [39.6, 43., 0., 3., -7.7, -4.3], CLAY, 0.8, PLAIN),
    ];
    for (x, y, r) in [(41.3, 5., 1.9), (39.6, 6.4, 1.5), (43., 6.7, 1.6), (41., 8., 1.6), (42.6, 9.2, 1.1)] {
        fixed.push((Shape::Ball, [x - r, x + r, y - r * 0.8, y + r * 0.8, -6. - r, -6. + r], TEAL, 0.62, PLAIN));
    }
    let books = [(0., 1.1, 3.1, BLUE), (1.1, 1.9, 2.7, ROSE), (1.9, 2.9, 2.9, GOLD)].map(|(a, b, w, hue)| (Shape::Box, [-w, w, a, b, -1.9, 1.9], hue, 0.62, PLAIN));
    let laptop = vec![
        (Shape::Box, [-4.5, 4.5, 0., 0.4, -2.2, 2.9], SLATE, 0.6, KEYS),
        (Shape::Box, [-4.5, 4.5, 0.4, 6.2, 2.9, 3.2], SLATE, 1.2, PLAIN),
        (Shape::Box, [-4.25, 4.25, 0.7, 5.95, 2.85, 2.9], SLATE, 0., SCREEN),
    ];
    vec![([0.; 3], 0., fixed), ([25.6, 0., -4.6], 0.3, books.to_vec()), (LAPTOP, YAW, laptop)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_stays_in_range() {
        for (w, h) in [(1920, 1080), (1366, 768), (100, 100), (3840, 2160)] {
            let mut art = Art::new(w, h, 48, 42);
            let (mut acts, mut words) = (Vec::new(), std::collections::HashSet::new());
            for i in 0..if w == 1366 { 4_200 } else { 260 } {
                art.step(0.25);
                assert!(art.cells.iter().all(|&c| (32..127).contains(&(c & 127)) && usize::from(c >> 7) < COLORS.len()), "{i}");
                assert!(art.drops.len() < 120 && art.log.len() <= 40, "{i}");
                assert!((4.4..7.3).contains(&art.clawd.0), "{i}");
                let now = [Act::Note, Act::Pour, Act::Storm, Act::Snow, Act::Party, Act::Dark, Act::Whale].into_iter().find(|&a| art.doing(a).is_some());
                if let Some(act) = now && !acts.contains(&act) {
                    acts.push(act);
                }
                words.extend(art.says().map(|s| s.1));
            }
            assert!(w != 1366 || acts.len() == 7 && words.len() > 20, "{acts:?} {}", words.len());
        }
    }

    /// What is asked for and said has to fit, and every letter of a note needs its strokes.
    #[test]
    fn words_fit() {
        for job in NOTES.iter().chain(&WEATHER) {
            assert!(job.says.iter().all(|s| s.is_ascii() && s.len() <= 48), "{}", job.ask);
            assert!([job.ask, job.run, job.done].iter().all(|s| s.is_ascii() && s.len() <= 40), "{}", job.ask);
            assert!(job.note.bytes().all(|c| matches!(c, b' ' | b'~') || !strokes(c).is_empty()), "{}", job.note);
        }
        assert!(WHALE_SAYS.iter().all(|s| s.is_ascii() && s.len() <= 48));
    }
}
