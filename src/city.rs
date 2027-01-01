//! Codebase City: every building is a file, and its lit windows are its lines. Clawd sits on a roof at a
//! Claude Code terminal. A prompt comes in; a bug sits on one of the houses; helpers hop over the roofs,
//! a line is taken out and another put in, and when the tests pass the city turns green for a moment.
//! The view stands still, so what each cell sees is worked out once. x is to the right, y up, z ahead.

use crate::art::{self, BODY, Rng, cell, clawd, put, spark};

/// 0xRRGGBB: night, walls in three, then text in three steps each: plain, clay, gold, green; red in two,
/// and light.
pub const COLORS: [u32; 21] = [
    0x0d0d0e, 0x201e22, 0x343037, 0x504a52, 0x34302d, 0x5b544d, 0x958c81, 0x432820, 0x7a4534, 0xb4634a, 0x3a3122,
    0x6b5835, 0xa88b52, 0x1e3527, 0x33694a, 0x6cc088, 0x6a2327, 0xd4504f, 0xd97757, 0xf0b27a, 0xfff1dd,
];
const WALL: u16 = 1;
const PLAIN: u16 = 4;
const WARM: u16 = 7;
const GOLD: u16 = 10;
const GREEN: u16 = 13;
const RED: u16 = 16;
const CLAY: u16 = 18;
const PEACH: u16 = 19;
const CREAM: u16 = 20;

/// Our eyes, how far down we look (radians), and how much we see.
const EYE: [f32; 3] = [0., 5., -8.4];
const DOWN: f32 = 0.19;
const ZOOM: f32 = 1.25;
/// From house to house, and half the width of one.
const STREET: f32 = 3.5;
const HALF: f32 = 1.05;
/// How far the spark is over its tower.
const SIGN: f32 = 1.6;
const TICKS: f64 = 8.;

const NAMES: [&str; 28] = [
    "main.rs", "lib.rs", "auth.rs", "README.md", "utils.js", "utils2.js", "api.py", "config.yml", "index.html", "test.rs", "db.sql",
    "types.ts", "app.tsx", "Makefile", "parser.rs", "cache.go", "LICENSE", "mail.py", "old.js", "old_old.js", "queue.go", "math.rs",
    "theme.css", "hooks.ts", "Dockerfile", "jobs.py", "routes.ts", "CLAUDE.md",
];
/// One long file; each house shows a part of it.
const SOURCE: [&str; 40] = [
    "fn main() {", "  let city = City::new();", "  for house in &city {", "    house.light(true);", "  }", "}", "",
    "// nobody knows why", "if day == \"monday\" {", "  return Err(coffee);", "}", "", "struct Cat {", "  lives: u8, // 9", "  name: String,",
    "}", "", "while !done {", "  try_again();", "}", "", "def hello(name):", "  print(\"hi \" + name)", "", "const PORT = 8080;",
    "let x = 1; // why", "export default app;", "", "match answer {", "  42 => Ok(()),", "  _ => ask_again(),", "}", "",
    "SELECT * FROM stars", "WHERE bright = true;", "", "// TODO: later", "impl Light for Spark {", "  fn rays() -> u8 { 12 }", "}",
];
/// The file, the prompt, the line that goes, the one that comes, and what Clawd says in the end.
const TASKS: [[&str; 5]; 14] = [
    ["auth.rs", "let people who aren't bob log in", "if user == \"bob\" {", "if user.is_ok() {", "Sorry, Bob. You had a good run."],
    ["date.rs", "why is it always 1970?", "Date::from(0)", "Date::now()", "Welcome back. You missed a lot."],
    ["retry.rs", "make it stop", "loop { retry() }", "for _ in 0..3 {", "It had been at it since May."],
    ["cart.js", "the total is NaN dollars", "price * \"two\"", "price * 2", "Still cheaper than before."],
    ["index.js", "something is off by one", "i <= list.length", "i < list.length", "There it was. One too far."],
    ["magic.rs", "it works but nobody knows why", "// don't touch", "// it's the cache", "I touched it."],
    ["sleep.rs", "make it faster", "sleep(5000);", "// well rested", "5 seconds faster. You're welcome."],
    ["todo.md", "do the todo", "[ ] fix later", "[x] fixed", "Later is now."],
    ["test.rs", "make the tests pass", "assert!(false)", "assert!(works())", "Properly. I didn't delete any."],
    ["page.css", "center the div", "margin: 13px 7px", "place-items:center", "It took the whole team."],
    ["conf.yml", "take the password out of the repo", "pass: hunter2", "pass: $SECRET", "Change it anyway. Please."],
    ["README.md", "explain this to a human", "see code", "# Why this exists", "Two humans get it now."],
    ["mail.py", "who sent 4,000 emails?", "while True: send()", "send()", "It was us. I wrote an apology."],
    ["comma.json", "it won't parse", "\"last\": true,", "\"last\": true", "It was a comma. It's always a comma."],
];
const VERBS: [&str; 10] = [
    "Pondering", "Noodling", "Percolating", "Untangling", "Simmering", "Tinkering", "Wandering", "Squinting", "Brewing", "Humming",
];
/// When, in seconds after the prompt: it's sent, helpers go, the line changes, the tests run, it's done,
/// the helpers are home, and the next one can come.
const SENT: f32 = 4.;
const GO: f32 = 9.;
const CHANGE: f32 = 17.;
const TESTS: f32 = 24.;
const DONE: f32 = 33.;
const HOME: f32 = 42.;
const NEXT: f32 = 80.;

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Sky,
    Road,
    Roof,
    /// Facing us: which line, and which letter of it.
    Front(i32, i32),
    Side(i32),
}

/// What one cell sees, and how far away it is.
#[derive(Clone, Copy)]
struct Spot {
    part: Part,
    house: usize,
    far: f32,
    x: f32,
    z: f32,
    /// How much of the spark's light falls here: 0 to 3.
    light: u16,
}

struct House {
    x: f32,
    z: f32,
    high: f32,
    name: &'static str,
    /// Where in the source it starts.
    from: usize,
    /// How many cells of its front can be seen, and whether that's enough to read it.
    seen: usize,
    read: bool,
}

pub struct Art {
    pub cw: i32,
    pub ch: i32,
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<u16>,
    far: Vec<f32>,
    spots: Vec<Spot>,
    houses: Vec<House>,
    /// The house with the spark on it, and those that a bug can sit on.
    tower: usize,
    stage: Vec<usize>,
    task: usize,
    target: usize,
    verb: &'static str,
    /// Seconds since the prompt.
    at: f32,
    spin: f32,
    clock: f64,
    tick: i64,
    rng: Rng,
}

/// A fixed random number from 0 to 1 for a place.
fn hash(a: i64, b: i64) -> f32 {
    let h = a.wrapping_mul(0x1E37_79B9_7F4A_7C15).wrapping_add(b.wrapping_mul(0x42B2_AE3D_27D4_EB4F)) as u64;
    let h = (h ^ h >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    ((h ^ h >> 27).wrapping_mul(0x94D0_49BB_1331_11EB) >> 40) as f32 / (1u64 << 24) as f32
}

/// The colour of a letter in a line of code: the first of its three steps.
fn syntax(line: &[u8], i: usize) -> u16 {
    let text = std::str::from_utf8(line).unwrap_or("");
    if text.find("//").is_some_and(|c| i >= c) || text.trim_start().starts_with('#') {
        return PLAIN - 1;
    }
    if line[..=i].iter().filter(|&&c| c == b'"').count() % 2 == 1 || line[i] == b'"' || line[i].is_ascii_digit() {
        return GOLD;
    }
    let word = |c: &u8| c.is_ascii_alphabetic();
    let start = line[..i].iter().rposition(|c| !word(c)).map_or(0, |p| p + 1);
    let end = line[i..].iter().position(|c| !word(c)).map_or(line.len(), |p| p + i);
    const KEYS: [&str; 22] = [
        "fn", "let", "for", "in", "if", "return", "struct", "while", "def", "const", "export", "default", "match", "SELECT", "FROM",
        "WHERE", "impl", "loop", "assert", "self", "print", "true",
    ];
    if text.get(start..end).is_some_and(|w| KEYS.contains(&w)) { WARM } else { PLAIN }
}

impl Art {
    pub fn new(width: i32, height: i32, _bar: i32, seed: u64) -> Self {
        let (cw, ch, cols, rows) = art::grid(width, height);
        let mut rng = Rng(seed | 1);
        let (mut houses, mut tower) = (Vec::new(), 0);
        for k in 0..10 {
            for i in -6..6 {
                let z = k as f32 * STREET + 1.2;
                let own = rng.next();
                let mut high = 1.5 + 0.9 * own + k as f32 * 0.42 * (0.3 + 1.2 * rng.next());
                if (i, k) == (1, 3) {
                    tower = houses.len();
                    high = 5.;
                }
                let name = NAMES[(rng.next() * NAMES.len() as f32) as usize];
                houses.push(House { x: (i as f32 + 0.5) * STREET, z, high, name, from: (rng.next() * 40.) as usize, seen: 0, read: false });
            }
        }
        houses[tower].name = "claude";
        let mut art = Self {
            cw,
            ch,
            cols,
            rows,
            cells: vec![0; cols * rows],
            far: vec![0.; cols * rows],
            spots: Vec::with_capacity(cols * rows),
            houses,
            tower,
            stage: Vec::new(),
            task: (rng.next() * TASKS.len() as f32) as usize,
            target: 0,
            verb: VERBS[0],
            at: NEXT - 3.,
            spin: 0.,
            clock: 0.,
            tick: -1,
            rng,
        };
        for row in 0..rows as i32 {
            for col in 0..cols as i32 {
                let spot = art.look(col, row);
                // What the terminal will cover doesn't count.
                let covered = row > rows as i32 * 6 / 10 && col > cols as i32 * 4 / 10;
                if matches!(spot.part, Part::Front(..)) && !covered {
                    art.houses[spot.house].seen += 1;
                }
                art.spots.push(spot);
            }
        }
        // Those we see well get real code. The others are only dark blocks with a few windows.
        for i in 0..art.houses.len() {
            let h = &art.houses[i];
            let ((left, top, far), (right, _, _)) = (art.seen(h.x - HALF, h.high, h.z - HALF), art.seen(h.x + HALF, h.high, h.z - HALF));
            let whole = (right - left) * (art.seen(h.x, 0., h.z - HALF).1 - top);
            art.houses[i].read = far < 21. && art.houses[i].seen as i32 * 20 > whole * 9;
        }
        let mut best: Vec<usize> = (0..art.houses.len()).filter(|&i| i != tower && art.houses[i].read).collect();
        best.sort_by_key(|&i| std::cmp::Reverse(art.houses[i].seen));
        best.truncate(5);
        if best.is_empty() {
            best.push((tower + 1) % art.houses.len());
        }
        art.stage = best;
        art.target = art.stage[0];
        art
    }

    /// Moves everything on by `dt` seconds and fills `cells`.
    pub fn step(&mut self, dt: f32) {
        self.clock += f64::from(dt);
        self.at += dt;
        if self.at >= NEXT {
            self.at = 0.;
            self.task = (self.task + 1 + (self.rng.next() * (TASKS.len() - 1) as f32) as usize) % TASKS.len();
            self.target = self.stage[(self.rng.next() * self.stage.len() as f32) as usize];
            self.houses[self.target].name = TASKS[self.task][0];
            self.verb = self.rng.pick(&VERBS);
        }
        let working = (SENT..DONE).contains(&self.at);
        self.spin = (self.spin + dt * if working { 0.9 } else { 0.07 }) % std::f32::consts::TAU;
        let tick = (self.clock * TICKS) as i64;
        if tick == self.tick {
            return;
        }
        self.tick = tick;
        self.city();
        self.traffic();
        self.sign();
        self.bug();
        self.helpers();
        self.desk();
    }

    /// The angle something turning at `speed` has reached. Kept small, so it stays exact for weeks.
    fn phase(&self, speed: f64) -> f32 {
        (self.clock * speed % std::f64::consts::TAU) as f32
    }

    /// The cell where a point is seen, and how far away it is.
    fn seen(&self, x: f32, y: f32, z: f32) -> (i32, i32, f32) {
        let (sin, cos) = DOWN.sin_cos();
        let (dy, dz) = (y - EYE[1], z - EYE[2]);
        let (up, ahead) = (dy * cos + dz * sin, (dz * cos - dy * sin).max(0.1));
        let col = self.cols as f32 * 0.5 + (x - EYE[0]) / ahead * ZOOM * (self.rows as i32 * self.ch) as f32 / self.cw as f32;
        (col.floor() as i32, ((0.5 - up / ahead * ZOOM) * self.rows as f32).floor() as i32, ahead)
    }

    /// What one cell sees.
    fn look(&self, col: i32, row: i32) -> Spot {
        let (sin, cos) = DOWN.sin_cos();
        let dx = (col as f32 + 0.5 - self.cols as f32 * 0.5) * self.cw as f32 / (self.rows as i32 * self.ch) as f32 / ZOOM;
        let up = (0.5 - (row as f32 + 0.5) / self.rows as f32) / ZOOM;
        let (dy, dz) = (up * cos - sin, cos + up * sin);
        let mut best = Spot { part: Part::Sky, house: 0, far: 99., x: 0., z: 0., light: 0 };
        if dy < 0. {
            let t = -EYE[1] / dy;
            if t < 46. {
                best = Spot { part: Part::Road, house: 0, far: t, x: EYE[0] + dx * t, z: EYE[2] + dz * t, light: 0 };
            }
        }
        for (i, h) in self.houses.iter().enumerate() {
            let cut = |from: f32, d: f32, low: f32, high: f32| {
                let (a, b) = ((low - from) / d, (high - from) / d);
                (a.min(b), a.max(b))
            };
            let dx = if dx.abs() < 1e-5 { 1e-5 } else { dx };
            let (x, y, z) = (cut(EYE[0], dx, h.x - HALF, h.x + HALF), cut(EYE[1], dy, 0., h.high), cut(EYE[2], dz, h.z - HALF, h.z + HALF));
            let (t, out) = (x.0.max(y.0).max(z.0), x.1.min(y.1).min(z.1));
            if t <= 0.1 || t > out || t >= best.far {
                continue;
            }
            let (px, py, pz) = (EYE[0] + dx * t, EYE[1] + dy * t, EYE[2] + dz * t);
            let part = if t == z.0 {
                let (left, top, _) = self.seen(h.x - HALF, h.high, h.z - HALF);
                // The wall leans a little, so each row has its own left edge.
                let left = left.max(self.seen(h.x - HALF, py, h.z - HALF).0);
                Part::Front(row - top, col - left)
            } else if t == x.0 {
                Part::Side(((h.high - py) / 0.17) as i32)
            } else {
                Part::Roof
            };
            // The spark is over the tower. Its light is grainy, as there are only a few steps of it.
            let lamp = &self.houses[self.tower];
            let to = [lamp.x - px, lamp.high + SIGN - py, lamp.z - pz];
            let facing = match part {
                Part::Front(..) => -to[2],
                Part::Side(_) => to[0] * if px > h.x { 1. } else { -1. },
                _ => to[1],
            };
            let d2 = to.iter().map(|c| c * c).sum::<f32>();
            let light = 75. * facing.max(0.) / d2.sqrt() / (4. + d2) + 0.7 * (hash(i64::from(col), i64::from(row) + 7) - 0.5);
            best = Spot { part, house: i, far: t, x: px, z: pz, light: (light * 1.3).clamp(0., 3.) as u16 };
        }
        best
    }

    /// The test run goes out from the house that changed: how far it has come, and how far it is to here.
    fn passed(&self, x: f32, z: f32) -> f32 {
        let home = &self.houses[self.target];
        (self.at - TESTS) * 3.2 - (x - home.x).hypot(z - home.z)
    }

    fn city(&mut self) {
        let [_, _, old, new, _] = TASKS[self.task];
        // Lights go on and off behind the windows, a few at a time.
        let hour = self.clock / 9.;
        let slot = (self.clock / 40.) as i64;
        for i in 0..self.cells.len() {
            let spot = self.spots[i];
            let house = &self.houses[spot.house];
            self.far[i] = spot.far;
            let near = if spot.far < 15. { 2 } else if spot.far < 22. { 1 } else { 0 };
            let passed = if self.at > TESTS && self.at < HOME { self.passed(spot.x, spot.z) } else { -1. };
            let wave = (0. ..4.).contains(&passed);
            // A bare wall.
            let bare = [WALL, WALL + 1, WARM, WARM + 1][spot.light as usize];
            self.cells[i] = match spot.part {
                Part::Sky => {
                    let star = hash(i as i64, 5) > 0.992 && i / self.cols < self.rows / 9;
                    cell(if star { b'.' } else { b' ' }, WALL + 2)
                }
                Part::Road => {
                    let (a, b) = ((spot.x / STREET).rem_euclid(1.) - 0.5, ((spot.z - 1.2) / STREET + 0.5).rem_euclid(1.) - 0.5);
                    // The middle of a street is half way between two houses.
                    let (a, b) = (0.5 - a.abs(), 0.5 - b.abs());
                    let mark = (a < 0.02 && (spot.z * 2.).rem_euclid(1.) < 0.5) || (b < 0.03 && (spot.x * 2.).rem_euclid(1.) < 0.5);
                    if wave { cell(b'.', GREEN + 1) } else if mark && spot.far < 24. { cell(b'.', WALL + 1) } else { cell(b' ', 0) }
                }
                Part::Roof => {
                    let edge = HALF - (spot.x - house.x).abs() < 0.1 || HALF - (spot.z - house.z).abs() < 0.12;
                    if wave { cell(b':', GREEN + 1) } else { cell(if edge { b'-' } else { b'.' }, if edge { bare.max(WALL + 1) } else { bare }) }
                }
                Part::Side(line) => {
                    let pane = (spot.z * 3.) as i64;
                    let on = line % 3 == 1 && hash(spot.house as i64 * 64 + i64::from(line), pane + 9) > 0.74;
                    if wave { cell(b'#', GREEN + u16::from(passed < 1.5)) } else if on { cell(b'=', GOLD + 1) } else { cell(b'#', bare) }
                }
                Part::Front(0, k) => {
                    // The name of the file.
                    let (alarm, fixed) = (spot.house == self.target && self.at < CHANGE + 3., passed > 0.);
                    let color = if alarm { RED + 1 } else if fixed { GREEN + 2 } else if spot.house == self.tower { PEACH } else { [WALL + 2, PLAIN + 1, PLAIN + 2][near] };
                    let char = (k > 0 && house.read).then(|| house.name.as_bytes().get(k as usize - 1)).flatten().copied();
                    if !house.read { cell(b'_', if wave { GREEN + 1 } else { WALL + 1 + u16::from(near > 0) }) } else { cell(char.unwrap_or(b'_'), if char.is_some() { color } else { color.min(WALL + 2) }) }
                }
                Part::Front(line, k) if !house.read => {
                    let own = hash(spot.house as i64 * 64 + i64::from(line), i64::from(k / 3) + 70);
                    // Somebody goes to bed, somebody gets up.
                    let own = if own > 0.9 { hash(slot, own.to_bits().into()) * 0.5 + 0.5 } else { own };
                    let on = line % 2 == 0 && k % 3 != 0 && own > 0.68;
                    if k == 0 {
                        cell(b'|', WALL + 1)
                    } else if on {
                        cell(b'#', if wave { GREEN + 2 } else { GOLD + u16::from(own > 0.76) + u16::from(own > 0.9 && near > 0) })
                    } else {
                        cell(b':', if wave { GREEN + u16::from(passed < 1.5) } else { bare })
                    }
                }
                Part::Front(line, k) => {
                    let own = hash(spot.house as i64 * 64 + i64::from(line), 1);
                    let hour = (hour + f64::from(own) * 7.) as i64;
                    let on = hash(hour, spot.house as i64 * 64 + i64::from(line)) > 0.42;
                    let text = SOURCE[(house.from + line.max(0) as usize) % SOURCE.len()].as_bytes();
                    let (mut text, mut color) = (text, None);
                    if spot.house == self.target && line == 3 && self.at < HOME {
                        (text, color) = if self.at < CHANGE { (old.as_bytes(), Some(RED + 1)) } else { (new.as_bytes(), Some(GREEN + 2)) };
                        if (CHANGE..CHANGE + 1.5).contains(&self.at) && f32::from(k as u8) > (self.at - CHANGE) * 14. {
                            text = b"";
                        }
                    }
                    let c = (k > 0).then(|| text.get(k as usize - 1)).flatten().copied().unwrap_or(b' ');
                    if k == 0 {
                        cell(b'|', WALL + if near == 2 { 2 } else { 1 })
                    } else if c == b' ' {
                        cell(b':', if wave { GREEN } else { bare })
                    } else if let Some(color) = color {
                        cell(c, color)
                    } else if wave {
                        cell(c, GREEN + 1 + u16::from(near == 2))
                    } else {
                        let step = if on { near as u16 } else { 0 };
                        cell(c, if on || near == 2 { syntax(text, k as usize - 1) + step } else { WALL + 1 })
                    }
                }
            };
        }
    }

    /// Draws one character at a distance, behind what is nearer.
    fn dot(&mut self, char: u8, x: i32, y: i32, far: f32, color: u16) {
        if x >= 0 && y >= 0 && x < self.cols as i32 && y < self.rows as i32 {
            let i = y as usize * self.cols + x as usize;
            if self.far[i] > far {
                self.cells[i] = cell(char, color);
            }
        }
    }

    /// Small lights in the streets: going away they are red, coming they are white.
    fn traffic(&mut self) {
        for i in 0..70 {
            let own = |k: i64| hash(i, k + 20);
            let speed = 0.5 + (own(0) * 4.).floor() * 0.15;
            let run = ((self.clock * f64::from(speed) + f64::from(own(1)) * 40.) % 40.) as f32;
            let back = own(2) > 0.5;
            let along = if back { 20. - run } else { run - 20. };
            let lane = if back { 0.13 } else { -0.13 };
            let (x, z) = if own(3) > 0.35 {
                (((own(4) * 5.).floor() - 2.) * STREET - lane, along + 14.)
            } else {
                (along, ((own(4) * 8.).floor() + 0.5) * STREET + 1.2 + lane)
            };
            if z < EYE[2] + 2. {
                continue;
            }
            let (px, py, far) = self.seen(x, 0.06, z);
            let color = if own(3) > 0.35 && !back { RED } else if far < 18. { GOLD + 2 } else { GOLD + 1 };
            self.dot(b'o', px, py, far - 0.2, color);
        }
    }

    /// The spark over the tower. It turns fast while there is work.
    fn sign(&mut self) {
        let (x, z, high) = (self.houses[self.tower].x, self.houses[self.tower].z, self.houses[self.tower].high);
        let (cx, cy, far) = self.seen(x, high + SIGN, z);
        let (_, foot, _) = self.seen(x, high, z);
        for y in cy..foot {
            self.dot(b'|', cx, y, far, WALL + 2);
        }
        let radius = 1.05 / far * ZOOM * self.rows as f32;
        let wide = self.ch as f32 / self.cw as f32;
        let pulse = self.phase(1.3).sin();
        let reach = radius * 1.9;
        for dy in -(reach as i32)..=reach as i32 {
            for dx in -((reach * wide) as i32)..=(reach * wide) as i32 {
                let (px, py) = (dx as f32 / radius / wide, dy as f32 / radius);
                let (gap, r) = (spark(px, py, self.spin, 1. + 0.03 * pulse).0, px.hypot(py));
                if gap < 0.04 {
                    let hot = 1.15 - 0.8 * r;
                    let color = if hot > 0.8 { CREAM } else if hot > 0.5 { PEACH } else { CLAY };
                    self.dot(BODY[(hot * 5.).clamp(0., 5.) as usize], cx + dx, cy + dy, far, color);
                } else if gap > 0.15 && hash(i64::from(cx + dx), i64::from(cy + dy)) > 0.25 + 0.38 * r {
                    self.dot(b'.', cx + dx, cy + dy, far + 1., WARM);
                }
            }
        }
    }

    /// Where the bug is on its house.
    fn nest(&self) -> [f32; 3] {
        let house = &self.houses[self.target];
        let (a, b) = (self.phase(0.5).sin(), self.phase(0.83).sin());
        [house.x + 0.42 * a, house.high - 0.95 - 0.2 * b, house.z - HALF - 0.05]
    }

    fn bug(&mut self) {
        let t = self.at - CHANGE;
        if self.at < 0.8 || t > 1.2 {
            return;
        }
        let [x, y, z] = self.nest();
        let (cx, cy, far) = self.seen(x, y, z);
        if t > 0. {
            // Gone.
            let r = t * 7.;
            for k in 0..12 {
                let a = k as f32 * 0.524;
                self.dot(b'*', cx + (r * a.cos()) as i32, cy + (r * 0.5 * a.sin()) as i32, far - 0.3, if t < 0.5 { CREAM } else { GOLD + 2 });
            }
            return;
        }
        let legs = self.tick % 4 < 2;
        let shape = if legs { [r" \ _ / ", r"--(@)--", r" / ' \ "] } else { [r" / _ \ ", r"--(@)--", r" \ ' / "] };
        for (dy, line) in (-1..).zip(shape) {
            for (dx, c) in (-3..).zip(line.bytes()) {
                self.dot(c, cx + dx, cy + dy, far - 0.3, if c == b'@' { CREAM } else { RED + 1 });
            }
        }
    }

    /// Small ones with lamps, from the tower to the bug and back, over the roofs.
    fn helpers(&mut self) {
        if !(GO..HOME).contains(&self.at) {
            return;
        }
        let (from, to) = (&self.houses[self.tower], &self.houses[self.target]);
        let (a, b) = ([from.x, from.high, from.z - HALF], [to.x, to.high, to.z - HALF * 0.6]);
        for i in 0..3 {
            let late = i as f32 * 0.7;
            let there = ((self.at - GO - late) / 5.5).clamp(0., 1.);
            let back = ((self.at - DONE - 1. - late) / 5.5).clamp(0., 1.);
            let way = there - back;
            if way <= 0. {
                continue;
            }
            let side = (i as f32 - 1.) * 0.5;
            let hop = (way * std::f32::consts::PI * 5.).sin().abs() * if way < 1. { 0.9 } else { 0. };
            let cheer = if way >= 1. && self.at > CHANGE && (self.tick / 2 + i64::from(i)) % 3 == 0 { 0.15 } else { 0. };
            let p: [f32; 3] = std::array::from_fn(|k| a[k] + (b[k] - a[k]) * way);
            let (x, y, far) = self.seen(p[0] + side * way, p[1] + hop + cheer, p[2]);
            for (dy, line) in (-2..).zip(["#####", "#-#-#", " ' ' "]) {
                for (dx, c) in (-2..).zip(line.bytes()) {
                    let c = if c == b'-' { b' ' } else { c };
                    self.dot(c, x + dx, y + dy, far.min(self.houses[self.target].z - EYE[2]) - 1.5, CLAY);
                }
            }
            self.dot(b'o', x + 3, y - 1, far - 2.5, CREAM);
        }
    }

    /// What the terminal shows now.
    fn screen(&self) -> Vec<(String, u16)> {
        let [file, prompt, old, new, done] = TASKS[self.task];
        let t = self.at;
        let mut out = Vec::new();
        if t > HOME + 18. {
            // Quiet again.
            out.push((String::new(), 0));
            out.push((format!("> {}", if self.tick % 8 < 4 { "_" } else { " " }), PLAIN + 2));
            return out;
        }
        let typed = ((t * 14.) as usize).min(prompt.len());
        let caret = if t < SENT && self.tick % 4 < 2 { "_" } else { "" };
        out.push((format!("> {}{caret}", &prompt[..typed]), CREAM));
        out.push((String::new(), 0));
        if t < SENT {
            return out;
        }
        out.push((format!("* Read({file})"), PLAIN + 2));
        if t > GO {
            out.push(("* Task(3 helpers)".into(), PLAIN + 2));
        }
        if t > CHANGE - 1. {
            out.push((format!("* Update({file})"), PLAIN + 2));
            out.push((format!("    4 - {old}"), RED + 1));
        }
        if t > CHANGE {
            out.push((format!("    4 + {new}"), GREEN + 2));
        }
        if t > TESTS {
            let count = (((t - TESTS) / (DONE - TESTS) * 142.) as u32).min(142);
            out.push(("* Bash(cargo test)".into(), PLAIN + 2));
            out.push((format!("    {count} passed"), if count == 142 { GREEN + 2 } else { GREEN + 1 }));
        }
        out.push((String::new(), 0));
        if t < DONE {
            let star = ["+", "*", "#", "*"][(self.tick / 2 % 4) as usize];
            out.push((format!("{star} {}... ({}s)", self.verb, (t - SENT) as u32), CLAY));
        } else {
            let n = (((t - DONE) * 16.) as usize).min(done.len());
            out.push((done[..n].to_string(), CREAM));
        }
        out
    }

    /// The roof close to us, with Clawd and the terminal.
    fn desk(&mut self) {
        const WIDE: i32 = 46;
        const HIGH: i32 = 14;
        let (cols, rows) = (self.cols as i32, self.rows as i32);
        let (left, floor) = (cols - WIDE - 8, rows - 5);
        let top = floor - HIGH - 1;
        let start = left - 30;
        let working = (SENT..DONE).contains(&self.at);
        // The roof, and the light of the screen on it.
        for y in floor..rows {
            for x in start - (y - floor) * 2..cols {
                let light = 1. - ((x - left + 6) as f32 / 30.).abs() - (y - floor) as f32 * 0.25;
                let (char, color) = if y == floor { (b'=', if light > 0.3 { GOLD + 1 } else { WALL + 2 }) } else if light > hash(i64::from(x), i64::from(y)) { (b':', GOLD) } else { (b' ', 0) };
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
                put(&mut self.cells, self.cols, &[char], x, y, if char == b' ' { 0 } else { WARM + 1 });
            }
        }
        put(&mut self.cells, self.cols, b" * Claude Code ", left + 2, top, CLAY);
        let hint: &[u8] = if working { b" esc to interrupt " } else { b" ? for shortcuts " };
        put(&mut self.cells, self.cols, hint, left + 2, floor - 1, PLAIN + 1);
        for (y, (line, color)) in (top + 1..floor - 1).zip(self.screen()) {
            let line = &line[..line.len().min(WIDE as usize - 4)];
            put(&mut self.cells, self.cols, line.as_bytes(), left + 2, y, color);
        }
        // Clawd, typing while the prompt is worked on.
        let (x, y) = (left - 21, floor - 5);
        for row in y..floor {
            put(&mut self.cells, self.cols, b"              ", x + 2, row, 0);
        }
        let step = working.then_some((self.tick / 3) as usize);
        clawd(&mut self.cells, self.cols, x, y, step, self.clock % 5.1 < 0.17, (CLAY, CREAM));
        // A cup of something warm.
        put(&mut self.cells, self.cols, b"c[_]", x - 6, floor - 1, GOLD + 2);
        for k in 0..3 {
            if (self.tick / 3 + k) % 4 != 0 {
                put(&mut self.cells, self.cols, if (self.tick / 4 + k) % 2 == 0 { b"(" } else { b")" }, x - 4, floor - 2 - k as i32, WALL + 2);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_city_stays_in_range() {
        for (w, h) in [(1920, 1080), (1366, 768), (100, 100), (3840, 2160)] {
            let (mut art, mut tasks, mut green) = (Art::new(w, h, 48, 42), 0, 0);
            for i in 0..if w == 1366 { 6_000 } else { 1_400 } {
                let before = art.at;
                art.step(0.25);
                tasks += usize::from(art.at < before);
                green = green.max(art.cells.iter().filter(|&&c| (GREEN..RED).contains(&(c >> 7))).count());
                assert!(art.cells.iter().all(|&c| (32..127).contains(&(c & 127)) && usize::from(c >> 7) < COLORS.len()), "{i}");
            }
            assert!(tasks > 3 && (w == 100 || green * 20 > art.cells.len()), "{w}: {tasks} tasks, {green} green");
        }
        // Everything fits on the screen and on a house.
        for [file, prompt, old, new, done] in TASKS {
            assert!(prompt.len() < 40 && old.len().max(new.len()) < 20 && done.len() < 42 && file.len() < 12, "{prompt}");
        }
    }
}
