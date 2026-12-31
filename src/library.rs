//! The Infinite Library: a shaft between two walls of books, with balconies and bridges above, below
//! and ahead without end, and the spark hanging in it for a lamp. Clawd rolls along the shelves on a
//! ladder, stops at a book, shows its title and goes on. x is to the right, y up and z ahead of us.

use crate::art::{self, BODY, Rng, cell, clawd, put, spark};

/// 0xRRGGBB: night, wood in five, light in four, then books: six hues, each dark, dim and lit.
pub const COLORS: [u32; 28] = [
    0x111012, 0x1d1715, 0x32251e, 0x513a2b, 0x7d5a3f, 0xb58a5f, 0x7a4a24, 0xd97757, 0xf0b27a, 0xf6ecdc, 0x3a1d1a,
    0x7a3a2c, 0xc9674a, 0x33291a, 0x6e5830, 0xcaa25a, 0x1c2a2a, 0x3a5a57, 0x79a39a, 0x23291c, 0x4b5a36, 0x93a86c,
    0x2c2026, 0x5f4250, 0xa8788c, 0x2c2a28, 0x6b655c, 0xcfc4b0,
];
const WOOD: u16 = 1;
const GLOW: u16 = 6;
const CLAY: u16 = 7;
const PEACH: u16 = 8;
const CREAM: u16 = 9;
const BOOKS: u16 = 10;

/// Where the hall ends: across from 0 to 1, and down from 0 to 1.
const END: (f32, f32) = (0.63, 0.43);
/// Half the width of the hall, how deep a balcony is, how high a floor, and our eyes above ours.
const WIDE: f32 = 1.55;
const DEEP: f32 = 0.42;
const FLOOR: f32 = 1.6;
const EYES: f32 = 0.82;
/// From lamp to lamp on the walls, from bridge to bridge, and how thick a bridge is.
const LAMPS: f64 = 3.2;
const BRIDGES: f64 = 5.2;
const THICK: f32 = 0.55;
/// The spark: how far ahead of us it always is, and its size.
const AHEAD: f32 = 7.5;
const SIZE: f32 = 1.15;
/// The end of what can be seen.
const FAR: f32 = 22.;
const SPEED: f32 = 0.42;
const TICKS: f64 = 8.;
/// Seconds at a book: it comes out, it is looked at, it goes back.
const READ: f32 = 11.;

const TITLES: [(&str, &str); 18] = [
    ("HOW TO EXIT VIM", "volume 1 of 9"), ("OFF BY ONE", "book 2 of 1"), ("IT WORKS ON MY MACHINE", "a romance"),
    ("THE MISSING SEMICOLON", "a mystery"), ("UNDEFINED BEHAVIOUR", "you are here"), ("README", "nobody has"),
    ("ARE YOU SURE? Y/N", "interactive edition"), ("EVERYTHING, ABRIDGED", "one page"), ("TODO", "unfinished"),
    ("A SHORT HISTORY OF LATER", "to be continued"), ("NOTES TO MY NEXT CONTEXT", "by Claude"),
    ("REGEX", "now you have two books"), ("THE HALTING PROBLEM", "does this book end?"), ("FINAL_v2_REAL_FINAL", "third edition"),
    ("NAMING THINGS", "working title"), ("CACHE INVALIDATION", "old edition"), ("THE ART OF ASKING AGAIN", "but slower"),
    ("COMMENTS I LEFT", "an apology"),
];
const LINES: [&str; 10] = [
    "Not this one either.", "I've read it. I think.", "Overdue by 400 years.", "Who shelved this here?", "Shh.",
    "Good book. No ending.", "Page 404 is missing.", "Somebody underlined everything.", "Back you go.", "I liked the index.",
];

pub struct Art {
    pub cw: i32,
    pub ch: i32,
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<u16>,
    /// How far away what a cell shows is.
    far: Vec<f32>,
    grain: Vec<f32>,
    clock: f64,
    tick: i64,
    rng: Rng,
    /// How far we have come, how fast we go, and how long until we stop.
    gone: f64,
    speed: f32,
    ride: f32,
    /// Seconds since the book came out; READ and more when there is none.
    book: f32,
    title: (&'static str, &'static str),
    hue: u16,
    line: &'static str,
}

/// A fixed random number from 0 to 1 for a place.
fn hash(a: i64, b: i64, c: i64) -> f32 {
    let h = (a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B) ^ c.wrapping_mul(0xC2B2_AE35)) as u64;
    ((h ^ h >> 15).wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32 / (1u64 << 24) as f32
}

/// What a line of sight meets.
struct Hit {
    far: f32,
    char: u8,
    color: u16,
}

fn wood(light: f32) -> u16 {
    WOOD + (light * 5.).clamp(0., 4.) as u16
}

impl Art {
    pub fn new(width: i32, height: i32, _bar: i32, seed: u64) -> Self {
        let (cw, ch, cols, rows) = art::grid(width, height);
        let mut rng = Rng(seed | 1);
        Self {
            cw,
            ch,
            cols,
            rows,
            cells: vec![0; cols * rows],
            far: vec![0.; cols * rows],
            grain: (0..cols * rows).map(|_| rng.next()).collect(),
            clock: 0.,
            tick: -1,
            gone: 1000. * f64::from(rng.next()),
            speed: SPEED,
            ride: 8.,
            book: READ,
            title: TITLES[0],
            hue: 0,
            line: LINES[0],
            rng,
        }
    }

    /// Moves everything on by `dt` seconds and fills `cells`.
    pub fn step(&mut self, dt: f32) {
        self.clock += f64::from(dt);
        self.roll(dt);
        let tick = (self.clock * TICKS) as i64;
        if tick == self.tick {
            return;
        }
        self.tick = tick;
        self.hall();
        self.lamp();
        self.keepers();
        self.birds();
        self.ladder();
        self.reading();
    }

    /// The ladder rolls, slows down, stops for a book and rolls on.
    fn roll(&mut self, dt: f32) {
        self.gone += f64::from(self.speed * dt);
        self.book += dt;
        self.ride -= dt;
        let goal = if self.ride > 0. { SPEED } else { 0. };
        self.speed += (goal - self.speed).clamp(-dt * 0.25, dt * 0.25);
        if self.ride <= 0. && self.speed <= 0. {
            if self.book >= READ + 1.5 && self.ride > -1000. {
                self.book = 0.;
                self.title = TITLES[(self.rng.next() * TITLES.len() as f32) as usize];
                self.hue = (self.rng.next() * 6.) as u16;
                self.line = self.rng.pick(&LINES);
                self.ride = -1000.; // no second one here
            } else if self.book >= READ {
                self.ride = 12. + 12. * self.rng.next();
            }
        }
    }

    /// The angle something turning at `speed` has reached. Kept small, so it stays exact for weeks.
    fn phase(&self, speed: f64) -> f32 {
        (self.clock * speed % std::f64::consts::TAU) as f32
    }

    fn height(&self) -> f32 {
        (self.rows as i32 * self.ch) as f32
    }

    /// The direction we look in through a cell: across and up, for each step ahead.
    fn ray(&self, x: i32, y: i32) -> (f32, f32) {
        let across = (x as f32 + 0.5 - self.cols as f32 * END.0) * self.cw as f32 / self.height();
        (across, END.1 - (y as f32 + 0.5) / self.rows as f32)
    }

    /// The cell where a point is seen.
    fn seen(&self, x: f32, y: f32, z: f32) -> (i32, i32) {
        let col = x / z * self.height() / self.cw as f32 + self.cols as f32 * END.0;
        (col.floor() as i32, ((END.1 - y / z) * self.rows as f32).floor() as i32)
    }

    /// Is there a bridge here?
    fn bridge(m: i64, k: i64) -> bool {
        hash(m, k, 3) < 0.24
    }

    /// How bright the spark makes a place, when it faces it.
    fn shine(x: f32, y: f32, z: f32) -> f32 {
        1.9 / (1. + 0.36 * (x * x + y * y + (z - AHEAD) * (z - AHEAD)))
    }

    /// Every cell of the hall.
    fn hall(&mut self) {
        let breath = 0.92 + 0.08 * self.phase(0.9).sin();
        for row in 0..self.rows {
            for col in 0..self.cols {
                let (x, u) = self.ray(col as i32, row as i32);
                let i = row * self.cols + col;
                let mut hit = self.meet(x, u, self.grain[i], breath);
                self.far[i] = hit.far;
                // The distance dissolves in dust that the spark lights.
                let dust = (hit.far - 8.5) / 6.;
                if dust > self.grain[i] * 0.9 + 0.1 {
                    let near = x.hypot(u);
                    hit.char = if self.grain[(i * 7) % self.grain.len()] > 0.55 + near { b':' } else if self.grain[i] > 0.3 { b'.' } else { b' ' };
                    hit.color = if near < 0.16 { GLOW } else { WOOD + 1 };
                }
                self.cells[i] = cell(hit.char, hit.color);
            }
        }
    }

    fn meet(&self, x: f32, u: f32, grain: f32, breath: f32) -> Hit {
        let side = x.abs().max(1e-4);
        let (edge, wall) = ((WIDE - DEEP) / side, WIDE / side);
        // The size of a cell at a distance of 1.
        let cell_high = 1. / self.rows as f32;
        // Bridges first, from near to far.
        let mut m = (self.gone / BRIDGES).ceil() as i64;
        loop {
            let z = (m as f64 * BRIDGES - self.gone) as f32;
            if z > edge.min(FAR) {
                break;
            }
            if z > 0.25 && let Some(hit) = Self::span(m, z, x, u, cell_high, edge, grain, breath) {
                return hit;
            }
            m += 1;
        }
        let lane = if x < 0. { 0 } else { 1 };
        if edge < FAR {
            // The front of a balcony, and its railing.
            let y = u * edge + EYES;
            let k = (y / FLOOR).floor();
            let up = y - k * FLOOR;
            let light = (Self::shine(WIDE - DEEP, u * edge, edge) * breath + 0.12).min(1.);
            let thin = cell_high * edge;
            if up > FLOOR - 0.08 - thin * 0.4 || up < thin * 0.4 {
                return Hit { far: edge, char: b'=', color: wood(light * 1.1 + 0.2) };
            }
            if (up - 0.4).abs() < thin * 0.55 && edge < 3.6 {
                return Hit { far: edge, char: b'=', color: wood(light + 0.3) };
            }
            let post = ((self.gone + f64::from(edge)) / 0.2).rem_euclid(1.) as f32;
            let step = edge * edge / (WIDE - DEEP) * self.cw as f32 / self.height();
            if up < 0.4 && post < (step / 0.2).max(0.2) && edge < 2.6 {
                return Hit { far: edge, char: b'|', color: wood(light + 0.08) };
            }
        }
        // The floor of a balcony from above, or from below.
        let (a, b) = (u * edge + EYES, u * wall + EYES);
        if (a / FLOOR).floor() != (b / FLOOR).floor() {
            let level = if u > 0. { (b / FLOOR).floor() } else { (a / FLOOR).floor() };
            let z = (level * FLOOR - EYES) / u;
            if z < FAR {
                let light = Self::shine(WIDE, level * FLOOR - EYES, z) * breath;
                let plank = ((self.gone + f64::from(z)) * 2.5).rem_euclid(1.) < 0.25;
                return if u < 0. {
                    // A red carpet.
                    Hit { far: z, char: if light < 0.2 || grain > 0.6 { b' ' } else { b':' }, color: BOOKS + if light > 0.42 { 1 } else { 0 } }
                } else {
                    Hit { far: z, char: if plank && z < 3. { b'/' } else { b' ' }, color: wood(light * 0.7) }
                };
            }
        }
        if wall < FAR {
            return self.shelf(lane, wall, u * wall + EYES, grain, breath);
        }
        Hit { far: FAR, char: if grain > 0.4 { b':' } else { b'.' }, color: GLOW }
    }

    /// The wall: books, boards, and a lamp on every pillar.
    fn shelf(&self, lane: i64, z: f32, y: f32, grain: f32, breath: f32) -> Hit {
        let at = self.gone + f64::from(z);
        let k = (y / FLOOR).floor();
        let up = y - k * FLOOR;
        let n = (at / LAMPS).round();
        let beside = (at - n * LAMPS) as f32;
        let own = hash(n as i64, k as i64, lane + 40);
        // One lamp in six is out.
        let flicker = if own < 0.16 { 0. } else { 0.8 + 0.2 * (self.phase(2.3) + own * 40.).sin() };
        let glow = 0.5 * flicker * (-(beside * beside + (up - 1.08) * (up - 1.08) * 1.6) / 0.34).exp();
        let light = (Self::shine(WIDE, y - EYES, z) * breath * 1.05 + glow + 0.09) * (z / 2.6).clamp(0.25, 1.);
        let hit = |char: u8, color: u16| Hit { far: z, char, color };
        let (thin, step) = (z / self.rows as f32, z * z / WIDE * self.cw as f32 / self.height());
        if beside.abs() < 0.12f32.max(step * 0.5) {
            if flicker > 0. && (up - 1.08).abs() < 0.05f32.max(thin * 0.6) && beside.abs() < 0.05f32.max(step * 0.5) {
                return hit(if z < 9. { b'@' } else { b'*' }, if z > 2.4 && z < 9. { CREAM } else { PEACH });
            }
            return hit(if beside.abs() > 0.09 && step < 0.05 || z > 5. { b'|' } else { b':' }, wood(light + 0.12));
        }
        let row = up / 0.31;
        let r = row.fract();
        if row > 4.9 {
            return hit(b'=', wood(light + 0.12));
        }
        // Close by there are single books; further on only blocks of them, or it gets restless.
        let close = z < 3.4;
        if r < (thin / 0.31 * 0.9).clamp(0.1, 0.45) {
            return hit(if close { b'_' } else { b' ' }, wood(light + 0.05));
        }
        // Far away a cell holds several books; then they are drawn wider, by doubling.
        let mut size = 0.07;
        while size < f64::from(step) * if close { 2.2 } else { 4.5 } {
            size *= 2.;
        }
        let place = at / size;
        let mut book = place.floor() as i64;
        let key = (k as i64 * 8 + row as i64) * 2 + lane;
        // Some are twice as thick.
        let pair = hash(book.div_euclid(2), key, 9) > 0.55;
        let first = if pair { book.rem_euclid(2) == 0 } else { true };
        if pair {
            book = book.div_euclid(2) * 2;
        }
        let own = hash(book, key, 1);
        let tall = if close { 0.62 + 0.33 * hash(book, key, 2) } else { 1. };
        if own > 0.95 || r > tall {
            return hit(b' ', 0);
        }
        // A section has one colour, mostly a warm one; a few books are out of place.
        let section = if hash(book, key, 4) > 0.93 { hash(book, key, 6) } else { hash((at / LAMPS).floor() as i64, k as i64, lane + 60) };
        let hue = [0, 1, 5, 0, 1, 2][(section * 6.) as usize % 6];
        let tone = match light + 0.18 * (hash(book, key, 5) - 0.5) {
            l if l > 0.56 => 2,
            l if l > 0.22 => 1,
            _ => 0,
        };
        let across = place.fract() as f32;
        let char = if close && first && across < (f64::from(step) / size) as f32 {
            b'|'
        } else if (r - 0.3).abs() < 0.06f32.max(thin * 1.3) && own > 0.6 && close {
            b'='
        } else {
            b'#'
        };
        let char = match tone {
            0 => if char == b'|' { b'|' } else if grain > 0.35 { b'.' } else { b' ' },
            1 if !close => b':',
            _ => char,
        };
        // Only the spark is bright over there.
        hit(char, BOOKS + hue * 3 + if close { tone } else { tone.min(1) })
    }

    /// One bridge over the hall, if the line of sight meets it.
    #[allow(clippy::too_many_arguments)]
    fn span(m: i64, z: f32, x: f32, u: f32, cell_high: f32, edge: f32, grain: f32, breath: f32) -> Option<Hit> {
        let (y, across) = (u * z + EYES, x * z / (WIDE - DEEP));
        let k = (y / FLOOR).floor();
        let up = y - k * FLOOR;
        let thin = cell_high * z;
        // Its face is lit only when it's behind the spark; before it, only the edges catch light.
        let shine = Art::shine(x * z, y - EYES, z) * breath;
        let face = if z > AHEAD { shine } else { 0.05 };
        // An arch under the way across.
        let arch = 0.1 + 0.55 * across.abs().powi(3);
        if up > FLOOR - arch && Self::bridge(m, k as i64 + 1) {
            let rim = up < FLOOR - arch + thin || up > FLOOR - thin;
            let char = if rim { b'=' } else if grain > 0.5 && z < AHEAD { b':' } else if z < AHEAD { b' ' } else { b'#' };
            return Some(Hit { far: z, char, color: wood(if rim { 0.5 + shine * 0.5 } else { face }) });
        }
        if up < 0.36 && Self::bridge(m, k as i64) {
            if (up - 0.33).abs() < thin * 0.6 || up < thin * 0.5 {
                return Some(Hit { far: z, char: b'=', color: wood(0.3 + shine * 0.5) });
            }
            if (across * 7.).rem_euclid(1.) < (cell_high * z * 3.5).clamp(0.12, 0.5) {
                return Some(Hit { far: z, char: b'|', color: wood(0.2 + shine * 0.35) });
            }
        }
        // The way itself from above, or the vault from below.
        let back = z + THICK;
        if back < edge {
            let y2 = u * back + EYES;
            let level = if u > 0. { (y2 / FLOOR).floor() } else { k };
            if (y2 / FLOOR).floor() != k && Self::bridge(m, level as i64) {
                let far = (level * FLOOR - EYES) / u;
                let light = Art::shine(x * far, y - EYES, far) * breath;
                return Some(Hit { far, char: if u < 0. && grain > 0.4 { b':' } else if u > 0. { b'-' } else { b' ' }, color: if u < 0. { BOOKS + (light > 0.4) as u16 } else { wood(light) } });
            }
        }
        None
    }

    fn put(&mut self, text: &str, x: i32, y: i32, color: u16) {
        put(&mut self.cells, self.cols, text.as_bytes(), x, y, color);
    }

    /// Draws one character at a distance, behind what is nearer.
    fn dot(&mut self, char: u8, x: i32, y: i32, far: f32, color: u16) {
        if x >= 0 && y >= 0 && x < self.cols as i32 && y < self.rows as i32 {
            let i = y as usize * self.cols + x as usize;
            if self.far[i] > far {
                self.far[i] = far;
                self.cells[i] = cell(char, color);
            }
        }
    }

    /// The spark on its chain, and its light in the dust.
    fn lamp(&mut self) {
        let sway = 0.07 * self.phase(0.37).sin();
        let (cx, cy) = self.seen(sway, 0.05, AHEAD);
        let radius = SIZE / AHEAD * self.rows as f32;
        let wide = self.ch as f32 / self.cw as f32;
        let (spin, wave) = (self.phase(0.06), self.phase(1.3));
        for y in 0..cy {
            let lean = ((cy - y) as f32 / self.rows as f32 * -sway * 14.) as i32;
            self.dot(if (y + self.tick as i32 / 64) % 2 == 0 { b'8' } else { b'|' }, cx + lean, y, AHEAD + 0.1, WOOD + 3);
        }
        let reach = radius * 2.3;
        for y in (cy as f32 - reach) as i32..=(cy as f32 + reach) as i32 {
            for x in (cx as f32 - reach * wide) as i32..=(cx as f32 + reach * wide) as i32 {
                let (px, py) = ((x - cx) as f32 / radius / wide, (y - cy) as f32 / radius);
                let (gap, r) = (spark(px, py, spin, 1. + 0.03 * wave.sin()).0, px.hypot(py));
                if gap < 0. {
                    let hot = 1.12 - 0.75 * r + 0.14 * (r * 7. - wave).sin();
                    let color = if hot > 0.85 { CREAM } else if hot > 0.55 { PEACH } else { CLAY };
                    self.dot(BODY[(hot * 5.).clamp(0., 5.) as usize], x, y, AHEAD, color);
                } else if gap < 0.09 {
                    self.dot(b' ', x, y, AHEAD, 0);
                } else if x >= 0 && y >= 0 && x < self.cols as i32 && y < self.rows as i32 {
                    let grain = self.grain[y as usize * self.cols + x as usize];
                    let haze = 0.95 - 0.42 * r + (grain - 0.5) * 0.7;
                    if haze > 0.55 && grain > 0.45 {
                        self.dot(if haze > 0.75 { b':' } else { b'.' }, x, y, AHEAD, if haze > 0.8 { CLAY } else { GLOW });
                    }
                }
            }
        }
    }

    /// Others who work here: small, far away, crossing the bridges with a light.
    fn keepers(&mut self) {
        let first = (self.gone / BRIDGES).ceil() as i64;
        for m in first..first + 5 {
            let z = (m as f64 * BRIDGES - self.gone) as f32 + 0.2;
            for k in -2..3 {
                // Beyond 8.5 the dust hides the bridge they would stand on.
                if !(2.5..8.5).contains(&z) || !Self::bridge(m, k) || hash(m, k, 12) < 0.35 {
                    continue;
                }
                let way = hash(m, k, 13) * 6.3 + self.phase(0.12 + 0.1 * (f64::from(hash(m, k, 14)) * 8.).floor() / 8.);
                let (x, y) = self.seen(way.sin() * (WIDE - DEEP) * 0.85, k as f32 * FLOOR - EYES, z);
                let near = z < 6.;
                let body: &[&str] = if near { &["#####", "#-#-#", "'' ''"] } else { &["###", "' '"] };
                for (row, line) in body.iter().rev().enumerate() {
                    for (dx, c) in line.bytes().enumerate() {
                        if c != b' ' {
                            self.dot(c, x + dx as i32 - line.len() as i32 / 2, y - row as i32 - 1, z - 0.3, if z > AHEAD { CLAY } else { BOOKS + 1 });
                        }
                    }
                }
                let ahead = if way.cos() > 0. { 1 } else { -1 };
                self.dot(b'o', x + ahead * if near { 4 } else { 3 }, y - 2, z - 0.3, CREAM);
            }
        }
    }

    /// Books that fly, as books do when nobody looks.
    fn birds(&mut self) {
        for i in 0..4 {
            let own = |k| hash(i, k, 21);
            let turn = |a: f32, k| self.phase(0.05 + 0.02 * (f64::from(own(k)) * 5.).floor()) + a * own(k + 5) * 6.3;
            let z = 4.6 + 2.6 * turn(1., 1).sin();
            let (x, y) = (0.95 * turn(1., 2).sin(), 1.1 * turn(1., 3).cos() - 0.1);
            let (col, row) = self.seen(x, y, z);
            let flap = ((self.tick / 2 + i * 3) % 4) as usize;
            let color = if z > AHEAD - 1.5 { PEACH } else { BOOKS + (own(4) * 6.) as u16 * 3 + 2 };
            let shape: [&str; 2] = if z < 4.4 {
                [[r"\\   //", r"       ", r"       ", r"       "][flap], [r"  \V/  ", r"==-V-==", r" //V\\ ", r"==-V-=="][flap]]
            } else {
                ["", [r"\v/", r"-v-", r"/^\", r"-v-"][flap]]
            };
            for (dy, line) in shape.iter().enumerate() {
                for (dx, c) in line.bytes().enumerate() {
                    if c != b' ' {
                        self.dot(c, col + dx as i32 - line.len() as i32 / 2, row + dy as i32, z, color);
                    }
                }
            }
        }
    }

    /// Where Clawd is on the ladder.
    fn perch(&self) -> (i32, i32) {
        (((self.cols as f32) * 0.27) as i32, (self.rows as f32 * 0.52) as i32)
    }

    /// The ladder close to us, with Clawd on it.
    fn ladder(&mut self) {
        let (cx, cy) = self.perch();
        let size = self.rows as f32 / 68.;
        // The rungs shake a little while it rolls.
        let shake = i32::from(self.speed > 0.1 && self.tick % 6 == 0);
        for y in 0..self.rows as i32 {
            let half = ((11.5 + 4.5 * (y as f32 / self.rows as f32 - 0.5)) * size) as i32;
            let rung = (y + shake).rem_euclid(4) == 0;
            for dx in -half..=half {
                let rail = half - dx.abs() < 2;
                if rail {
                    self.put(if half == dx.abs() { "|" } else { "H" }, cx + dx, y, if (dx > 0) == (half == dx.abs()) { WOOD + 4 } else { WOOD + 3 });
                } else {
                    self.put(if rung { "=" } else { " " }, cx + dx, y, if dx > half / 3 { WOOD + 3 } else { WOOD + 2 });
                }
            }
        }
        let bob = i32::from(self.speed > 0.1 && self.tick % 12 < 2);
        let (x, y) = (cx - 9, cy - bob);
        for row in y..y + 5 {
            self.put("                ", x + 1, row, 0);
        }
        // It looks at the shelf while it rolls: the feet hold on, the eyes blink.
        clawd(&mut self.cells, self.cols, x, y, None, self.clock % 4.7 < 0.17, (CLAY, CREAM));
        self.put("==================", x, y + 5, WOOD + 4);
    }

    /// The book that Clawd has pulled out, and what it says when it puts it back.
    fn reading(&mut self) {
        let (cx, cy) = self.perch();
        if self.book < READ {
            // It slides out, and back in at the end.
            let open = (self.book / 0.7).min((READ - self.book) / 0.7).clamp(0., 1.);
            let long = self.title.0.len().max(self.title.1.len()) as i32 + 8;
            let wide = (long as f32 * open) as i32;
            let (left, top) = (cx + 14, cy - 3);
            let lit = BOOKS + self.hue * 3 + 2;
            for row in 0..9 {
                for dx in 0..=wide {
                    let (char, color) = match (row, dx) {
                        (0 | 8, 0) | (0 | 8, _) if dx == wide || dx == 0 => (b'+', lit),
                        (0 | 8, _) => (b'=', lit),
                        (_, 0) => (b'|', lit),
                        (_, 2) => (b'|', lit - 1),
                        (_, d) if d == wide => (b'|', lit),
                        _ => (b' ', 0),
                    };
                    put(&mut self.cells, self.cols, &[char], left + dx, top + row, color);
                }
                // The pages, at the side we can see.
                if row > 0 && open >= 1. {
                    self.put("))", left + wide + 1, top + row, BOOKS + 17 - row as u16 % 2);
                }
            }
            if open >= 1. {
                let typed = |text: &str, from: f32| (((self.book - from) * 16.).max(0.) as usize).min(text.len());
                let (title, below) = self.title;
                let (a, b) = (typed(title, 0.7), typed(below, 2.4));
                self.put(&title[..a], left + 5, top + 2, CREAM);
                self.put(&below[..b], left + 5, top + 4, lit);
                self.put(["*", "+", "*", "x"][(self.tick / 4 % 4) as usize], left + wide - 3, top + 6, CLAY);
            }
        } else if self.book < READ + 6. {
            let typed = (((self.book - READ) * 18.) as usize).min(self.line.len());
            let line = format!(" {} ", &self.line[..typed]);
            self.put(&line, cx + 13, cy + 1, CREAM);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_library_stays_in_range() {
        for (w, h) in [(1920, 1080), (1366, 768), (100, 100), (3840, 2160)] {
            let mut art = Art::new(w, h, 48, 42);
            let (start, mut books) = (art.gone, 0);
            for i in 0..if w == 1366 { 6_000 } else { 1_000 } {
                let before = art.book;
                art.step(0.2);
                books += usize::from(art.book < before);
                assert!(art.cells.iter().all(|&c| (32..127).contains(&(c & 127)) && usize::from(c >> 7) < COLORS.len()), "{i}");
            }
            assert!(books > 3 && art.gone > start + 30., "{w}: {books} books, {} on", art.gone - start);
        }
    }
}
