//! The Floating Island: a small world of blocks in the dark that turns, with its own small sun and moon around it.
//! For each cell one ray goes through the blocks, and one more from what it meets to each light, for the shadows.
//! Two frames: the island's (blocks, x and z across, y up, from its middle), which turns, and ours, which stands
//! still, with x to the right, y up and z away from us.

use crate::art::{self, BODY, Rng, V, along, cell, cloud, dot, glow, hash, noise, put, smooth, spark, unit};

/// 0xRRGGBB: night, then grey, rose, teal, gold, violet and warm in four steps each, clay, peach, cream, and green.
pub const COLORS: [u32; 32] = [
    0x0c0b0d, 0x232126, 0x45414a, 0x827c86, 0xd3cdd2, 0x3a1a27, 0x7c3048, 0xc4566d, 0xf7a6a8, 0x12302f, 0x1f5f59, 0x45a396, 0xaae8d6,
    0x35280f, 0x7a5a22, 0xc99a45, 0xf8e0a0, 0x271d42, 0x4f3c86, 0x8f76d0, 0xd2c2fa, 0x2c1d17, 0x593829, 0x95603f, 0xd99a66, 0xd97757,
    0xf3b67e, 0xfff1dd, 0x1b2717, 0x3a532f, 0x6c8f4e, 0xb9d089,
];
const GREY: u16 = 1;
const ROSE: u16 = 5;
const TEAL: u16 = 9;
const GOLD: u16 = 13;
const VIOLET: u16 = 17;
const WARM: u16 = 21;
const CLAY: u16 = 25;
const PEACH: u16 = 26;
const CREAM: u16 = 27;
const GREEN: u16 = 28;
const RAMP: &[u8] = b" .:-=+*#%@";

/// The box of blocks: how wide and how high, and where the ground is.
const W: i32 = 92;
const H: i32 = 76;
const GROUND: i32 = 44;
/// The point it turns around, above the lowest block.
const MIDDLE: f32 = 41.;
/// How far away we are, and how many cells a block is wide, on a display of 240 cells.
const AWAY: f32 = 230.;
const SCALE: f32 = 1.66;
/// Lines of characters on a display. More than in the other scenes: small ones show more of the shapes.
const LINES: f32 = 108.;
const TICKS: f64 = 7.;
/// Turns a second of the island, and of its sun, in radians.
const TURN: f64 = std::f64::consts::TAU / 110.;
const DAY: f64 = std::f64::consts::TAU / 160.;

/// In the end, air is this and more: how many blocks it is at least to the next thing, so that rays can jump.
const FREE: u8 = 32;
const AIR: u8 = 0;
const GRASS: u8 = 1;
const DIRT: u8 = 2;
const ROCK: u8 = 3;
const CRYSTAL: u8 = 4;
const WATER: u8 = 5;
/// Falling water. A ray can go through its gaps.
const FALL: u8 = 6;
const WALL: u8 = 7;
const WOOD: u8 = 8;
const ROOF: u8 = 9;
const WINDOW: u8 = 10;
const LEAF: u8 = 11;
const PATH: u8 = 12;
const FLOWER: u8 = 13;
const LAMP: u8 = 14;
const SERVER: u8 = 15;
const PINE: u8 = 16;
/// Not blocks: parts of those who walk around.
const CRAB: u8 = 17;
const WOOL: u8 = 18;
const DARK: u8 = 19;

/// The middle of the large island and of the small one, and their radius.
const LARGE: (f32, f32, f32) = (-7., 0., 27.);
const SMALL: (f32, f32, f32) = (35., -1., 8.5);
const HILL: (f32, f32) = (-20., 12.);
const TREE: V = [-1., GROUND as f32 + 14., 15.];
const POND: (f32, f32) = (5., -9.);
/// The middle of the mill's wings.
const HUB: V = [36., GROUND as f32 + 12.5, -6.4];
/// What shines at night.
const LIGHTS: [(V, f32); 7] = [
    ([-18., 48., -1.], 7.),
    ([-18., 48., -15.], 6.),
    ([-2., 49., 3.], 6.),
    ([17., 49., 3.], 6.),
    ([29., 49., 3.], 5.),
    ([-29., 35., 0.], 6.),
    ([-27., 48., -8.], 5.),
];

/// Where Clawd walks: a place, and how long it stays. It looks at `look`, and says one thing by day, one by night.
struct Stop {
    at: (f32, f32),
    stay: f32,
    look: (f32, f32),
    says: [&'static str; 2],
}

const fn via(x: f32, z: f32) -> Stop {
    Stop { at: (x, z), stay: 0., look: (0., 0.), says: [""; 2] }
}

const fn stop(at: (f32, f32), look: (f32, f32), day: &'static str, night: &'static str) -> Stop {
    Stop { at, stay: 15., look, says: [day, night] }
}

const ROUTE: [Stop; 13] = [
    stop((-18., -1.), (-18., 20.), "Small island. Big back garden. Careful with the edge.", "The view is free. So is the drop."),
    stop((-8., -3.), (-8., -20.), "Nobody planted these. I said nothing.", "Good night, flowers."),
    stop((0., -4.), (5., -9.), "The water never runs out. I've stopped asking.", "There's a moon in my pond again."),
    via(10., 0.5),
    via(28., 0.),
    stop((31., 2.5), (60., 30.), "The mill grinds tokens. Fine ones.", "You can hear it turn. Nice, isn't it."),
    via(28., 0.),
    via(10., 0.5),
    stop((-3., 6.5), (-30., 2.), "It has always been spring on this side.", "It loses leaves all night. It never has fewer."),
    via(-8., 5.),
    stop((-20., 12.), (-60., 30.), "From up here I can see all of it. Took one look.", "I made the sun small, so it fits."),
    via(-15., 5.),
    via(-18., 0.),
];
const SPEED: f32 = 2.6;

/// A box of a walker: two corners and what it's made of. Its front is towards z.
type Part = (V, V, u8);

struct Walker {
    /// On the island, at its feet.
    at: V,
    yaw: f32,
    parts: Vec<Part>,
    /// How far its parts reach.
    size: f32,
}

struct Hit {
    far: f32,
    /// In the island's frame, like `at`.
    normal: V,
    at: V,
    what: u8,
}

/// What is known about one side of one block: its way, smoothed, and if the sun and the moon reach it.
#[derive(Clone, Copy, Default)]
struct Side {
    key: u32,
    /// When the shadows were looked up.
    when: u32,
    normal: V,
    lit: [bool; 2],
}

/// Sides that are remembered. They find their place by their number.
const SIDES: usize = 1 << 13;

pub struct Art {
    pub cw: i32,
    pub ch: i32,
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<u16>,
    blocks: Vec<u8>,
    sides: Vec<Side>,
    /// The middles of the cubes of four blocks a side that aren't empty.
    cubes: Vec<V>,
    /// For each cell, from how near to how far away there may be something.
    span: Vec<(f32, f32)>,
    sky: Vec<u16>,
    /// How far away each cell is.
    far: Vec<f32>,
    /// Cells for a block, and for a length of one at a distance of one.
    scale: f32,
    focal: f32,
    /// Where the island has turned to, and how far above it we are.
    yaw: f32,
    lift: f32,
    sun: V,
    moon: V,
    day: f32,
    clock: f64,
    tick: i64,
}

/// Turns a point around the middle.
fn turn(p: V, a: f32) -> V {
    let (sin, cos) = a.sin_cos();
    [p[0] * cos + p[2] * sin, p[1], p[2] * cos - p[0] * sin]
}

/// The highest and the lowest block of the land at a place.
fn land(x: f32, z: f32) -> Option<(i32, i32)> {
    let ground = GROUND as f32;
    for (i, (cx, cz, size)) in [LARGE, SMALL].into_iter().enumerate() {
        let (dx, dz) = (x - cx, z - cz);
        let r = dx.hypot(dz).max(0.01);
        // The coast isn't round.
        let k = r / (size * (0.82 + 0.34 * noise(dx / r * 1.8 + 7., dz / r * 1.8 + 3.)));
        if k >= 1. {
            continue;
        }
        let hill = if i == 0 { 8.5 * glow((x - HILL.0).powi(2) + (z - HILL.1).powi(2), 8.) + 1.6 * noise(x / 8., z / 8.) - 0.6 } else { 0. };
        let deep = (1. - k * k).powf(0.7) * size * 0.85 + 11. * (noise(x / 4.2, z / 4.2) - 0.25) * (1. - k) * size / 27. + 2.;
        return Some(((ground + hill.max(0.)) as i32, (ground - deep) as i32));
    }
    None
}

/// The blocks, as an array that is easy to write to.
struct World(Vec<u8>);

fn index(x: i32, y: i32, z: i32) -> Option<usize> {
    let (x, z) = (x + W / 2, z + W / 2);
    ((0..W).contains(&x) && (0..W).contains(&z) && (0..H).contains(&y)).then(|| (x + W * (z + W * y)) as usize)
}

impl World {
    fn set(&mut self, x: i32, y: i32, z: i32, what: u8) {
        if let Some(i) = index(x, y, z) {
            self.0[i] = what;
        }
    }

    fn fill(&mut self, x: std::ops::RangeInclusive<i32>, y: std::ops::RangeInclusive<i32>, z: std::ops::RangeInclusive<i32>, what: u8) {
        for y in y {
            for z in z.clone() {
                for x in x.clone() {
                    self.set(x, y, z, what);
                }
            }
        }
    }

    /// A ball, a bit ragged.
    fn ball(&mut self, at: V, size: f32, flat: f32, what: u8) {
        let n = size as i32 + 2;
        for y in -n..=n {
            for z in -n..=n {
                for x in -n..=n {
                    let p = [at[0] + x as f32, at[1] + y as f32, at[2] + z as f32];
                    let d = (x as f32).hypot(z as f32).hypot(y as f32 / flat);
                    if d < size * (0.8 + 0.4 * noise(p[0] * 0.45 + p[1] * 0.3, p[2] * 0.45 - p[1] * 0.3)) {
                        self.set(p[0] as i32, p[1] as i32, p[2] as i32, what);
                    }
                }
            }
        }
    }

    fn new() -> Self {
        let mut w = Self(vec![AIR; (W * W * H) as usize]);
        let half = W / 2;
        for z in -half..half {
            for x in -half..half {
                let Some((top, low)) = land(x as f32, z as f32) else { continue };
                for y in low..=top {
                    w.set(x, y, z, if y == top { GRASS } else if y > top - 4 { DIRT } else { ROCK });
                }
            }
        }
        let top = |x: f32, z: f32| land(x, z).map_or(GROUND, |l| l.0);
        // Crystals hang from it.
        for (x, z, long) in [(-9., 1., 8), (-15., -4., 6), (-3., -7., 6), (-2., 6., 7), (-14., 7., 5), (35., 0., 5), (5., 1., 5)] {
            let low = land(x, z).map_or(GROUND, |l| l.1);
            for i in 0..long {
                let r = (long - i) / 3;
                w.fill(x as i32 - r / 2..=x as i32 + (r + 1) / 2, low - i..=low - i, z as i32 - r / 2..=z as i32 + (r + 1) / 2, CRYSTAL);
            }
        }
        // The path: from the door over the bridge to the mill, and to the tree.
        for (a, b) in [((-18., -2.), (-8., 1.)), ((-8., 1.), (30., 0.)), ((-4., 1.), (0., 10.)), ((-8., 1.), (-9., -3.))] {
            let n = 60;
            for i in 0..=n {
                let k = i as f32 / n as f32;
                let (x, z) = (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k);
                for (dx, dz) in [(0., 0.), (1., 0.), (0., 1.), (1., 1.)] {
                    if let Some((top, _)) = land(x + dx, z + dz) {
                        w.set((x + dx) as i32, top, (z + dz) as i32, PATH);
                    }
                }
            }
        }
        for x in 14..30 {
            if land(x as f32, 0.).is_none() {
                w.fill(x..=x, GROUND..=GROUND, -1..=2, WOOD);
                for z in [-2, 3] {
                    w.set(x, GROUND + 3, z, WOOD);
                    if x % 3 == 0 {
                        w.fill(x..=x, GROUND..=GROUND + 3, z..=z, WOOD);
                    }
                }
            }
        }
        // The pond, its stream, and the water that falls over the edge.
        for z in -30..0 {
            for x in -10..30 {
                let (fx, fz) = (x as f32, z as f32);
                let (dx, dz) = (fx - POND.0, fz - POND.1);
                let along = dx * 0.6 - dz * 0.8;
                let stream = along > 0. && (dx * 0.8 + dz * 0.6).abs() < 1.6;
                if (dx / 6.).hypot(dz / 5.) < 0.9 + 0.3 * noise(fx / 3., fz / 3.) || stream {
                    if let Some((top, _)) = land(fx, fz) {
                        w.fill(x..=x, GROUND - 1..=top.max(GROUND), z..=z, AIR);
                        w.set(x, GROUND - 1, z, WATER);
                    } else if land(fx - 1.2, fz + 1.6).is_some() {
                        w.fill(x..=x, 3..=GROUND - 1, z..=z, FALL);
                    }
                }
            }
        }
        // The house, on level ground.
        let g = GROUND + 1;
        for z in -14..=-3 {
            for x in -26..=-11 {
                if land(x as f32, z as f32).is_some() {
                    w.fill(x..=x, g + 1..=g + 9, z..=z, AIR);
                    w.fill(x..=x, GROUND - 3..=g - 1, z..=z, DIRT);
                    w.set(x, g, z, if z == -3 && (-19..=-17).contains(&x) { PATH } else { GRASS });
                }
            }
        }
        w.fill(-24..=-13, g + 1..=g + 6, -12..=-4, WALL);
        w.fill(-23..=-14, g + 1..=g + 6, -11..=-5, AIR);
        for z in -14..=-2 {
            let high = g + 12 - (z + 8i32).abs();
            w.fill(-25..=-12, high..=high + 1, z..=z, ROOF);
            // The gables.
            for x in [-24, -13] {
                w.fill(x..=x, g + 7..=high - 1, z.clamp(-12, -4)..=z.clamp(-12, -4), WALL);
            }
        }
        w.fill(-16..=-15, g + 7..=g + 15, -12..=-11, ROCK);
        w.fill(-19..=-17, g + 1..=g + 4, -4..=-4, WOOD);
        for (x, z) in [(-22, -4), (-15, -4), (-21, -12), (-16, -12)] {
            w.fill(x - 1..=x, g + 3..=g + 4, z..=z, WINDOW);
        }
        for x in [-24, -13] {
            w.fill(x..=x, g + 3..=g + 4, -9..=-7, WINDOW);
        }
        // Flowers in rows beside it.
        for z in [-12, -10, -8, -6] {
            for x in -10..=-4 {
                if let Some((top, _)) = land(x as f32, z as f32) {
                    w.set(x, top, z, DIRT);
                    w.set(x, top + 1, z, if x % 2 == 0 { FLOWER } else { PINE });
                }
            }
        }
        // The tree: a bent trunk and a cloud of blossom.
        for i in 0..14 {
            let k = i as f32 / 14.;
            let (x, z) = ((TREE[0] + 3. * (1. - k) * (1. - k)) as i32, TREE[2] as i32);
            let r = i32::from(i < 9);
            w.fill(x - r..=x + 1, GROUND + i..=GROUND + i, z - r..=z + 1, WOOD);
        }
        for (x, y, z, size) in [(0., 1., 0., 7.), (-6., -1., 2., 5.), (5., 0., 3., 5.2), (1., -1., -6., 5.), (1., 5., 1., 5.5), (-3., 2., 6., 4.2)] {
            w.ball([TREE[0] + x, TREE[1] + y, TREE[2] + z], size, 0.72, LEAF);
        }
        for (x, z, high) in [(10., 8., 11), (14., 11., 8), (-30., 9., 6), (-30., 3., 9), (-27., 7., 7), (13., -6., 7), (38., 4., 7)] {
            let g = top(x, z);
            for i in 0..high {
                let r = if i < 2 { 0. } else { (high - i) as f32 * 0.36 * if i % 3 == 2 { 1.25 } else { 0.85 } };
                let n = r as i32 + 1;
                for dz in -n..=n {
                    for dx in -n..=n {
                        if (dx as f32).hypot(dz as f32) <= r {
                            w.set(x as i32 + dx, g + 1 + i, z as i32 + dz, if i < 2 { WOOD } else { PINE });
                        }
                    }
                }
            }
        }
        // Lamps beside the path.
        for (x, z) in [(-2, 3), (17, 3), (29, 3)] {
            let g = top(x as f32, z as f32);
            w.fill(x..=x, g + 1..=g + 4, z..=z, WOOD);
            w.set(x, g + 5, z, LAMP);
        }
        // The mill.
        for y in 1..=14 {
            let r = 3.6 - y as f32 * 0.11;
            for z in -4i32..=4 {
                for x in -4i32..=4 {
                    if (x as f32).hypot(z as f32) < if y > 12 { r - (y - 12) as f32 * 1.1 } else { r } {
                        w.set(36 + x, GROUND + y, -2 + z, if y > 11 { ROOF } else { WALL });
                    }
                }
            }
        }
        w.fill(36..=36, GROUND + 12..=GROUND + 12, -6..=-5, WOOD);
        w.fill(35..=37, GROUND + 1..=GROUND + 3, 1..=1, WOOD);
        w.set(36, GROUND + 7, 1, WINDOW);
        // A cave in the cliff, where the cloud lives.
        w.fill(-36..=-25, 31..=38, -5..=5, AIR);
        w.fill(-34..=-25, 30..=30, -5..=5, WOOD);
        w.fill(-24..=-24, 31..=38, -5..=5, ROCK);
        for z in [-4, -1, 2] {
            w.fill(-26..=-25, 31..=36, z..=z + 1, SERVER);
        }
        for y in 31..=GROUND {
            w.set(-34, y, 4, WOOD);
        }
        // Small rocks around it.
        for (x, y, z, size) in [(26., 38., -24., 2.8), (20., 27., 24., 3.2), (-34., 52., -28., 2.2), (33., 30., 15., 1.8), (-30., 20., 20., 2.4), (2., 30., -36., 2.)] {
            w.ball([x, y, z], size, 0.9, ROCK);
            w.ball([x, y + size * 0.7, z], size * 0.75, 0.4, GRASS);
        }
        w.measure();
        w
    }

    /// Writes into the air how far it is to the next block: once from each corner, each time from the one before.
    fn measure(&mut self) {
        let steps = [1, W, W * W, 1 + W, W - 1, W * W + 1, W * W - 1, W * W + W, W * W - W, W * W + W + 1, W * W + W - 1, W * W - W + 1, W * W - W - 1];
        let all = self.0.len() as i32;
        let air = |v: u8| if v >= FREE { v } else { FREE - 1 };
        for v in &mut self.0 {
            if *v == AIR {
                *v = FREE + 60;
            }
        }
        for way in [-1, 1] {
            for k in 0..all {
                let i = if way < 0 { k } else { all - 1 - k };
                if self.0[i as usize] >= FREE {
                    // Around the edges this wraps to the other side, where it can only find less.
                    let least = steps.iter().filter_map(|s| self.0.get((i + s * way) as usize)).map(|&v| air(v) + 1).min();
                    self.0[i as usize] = self.0[i as usize].min(least.unwrap_or(u8::MAX));
                }
            }
        }
    }
}

/// The dark behind it all: stars, and other islands far away.
fn sky(cols: usize, rows: usize, rng: &mut Rng) -> Vec<u16> {
    let (wide, high) = (cols as f32, rows as f32);
    let mut sky: Vec<u16> = (0..cols * rows)
        .map(|i| {
            let (x, y) = ((i % cols) as f32 / wide, (i / cols) as f32 / high);
            // More of them in a band.
            let band = glow((y - 0.75 + 0.55 * x).powi(2), 0.16) * cloud(x * 9., y * 7.);
            let star = rng.next();
            if star > 0.9985 { cell(b'+', GREY + 2) } else if star > 0.993 - 0.05 * band { cell(b'.', GREY + u16::from(star > 0.994)) } else { cell(b' ', 0) }
        })
        .collect();
    for (x, y, size, lit) in [(0.87, 0.3, 15., true), (0.1, 0.63, 11., false), (0.73, 0.12, 6., false), (0.945, 0.74, 7., true)] {
        let size: f32 = size * wide / 240.;
        for dx in -size as i32..=size as i32 {
            let k = 1. - (dx as f32 / size).powi(2);
            let own = hash(i64::from(dx), (x * 100.) as i64);
            let low = (k.sqrt() * size * 0.42 * (0.55 + 0.6 * own)) as i32;
            let tall = if own > 0.75 && k > 0.3 { 2 } else { i32::from(own > 0.3 && k > 0.25) };
            for dy in -tall..=low {
                let char = if dy < 0 { b'^' } else if dy == 0 { b'=' } else { b":-"[usize::from(hash(i64::from(dx) + 60, i64::from(dy)) > 0.6)] };
                put(&mut sky, cols, &[char], (x * wide) as i32 + dx, (y * high) as i32 + dy, if dy <= 0 { GREY + 1 } else { GREY });
            }
        }
        if lit {
            put(&mut sky, cols, b"*", (x * wide) as i32 + 2, (y * high) as i32 - 1, GOLD + 1);
        }
    }
    sky
}

impl Art {
    pub fn new(width: i32, height: i32, _bar: i32, seed: u64) -> Self {
        let (cw, ch, cols, rows) = art::fine_grid(width, height, LINES, 10);
        let mut rng = Rng(seed | 1);
        let scale = SCALE * (cols as f32 / 240.).min(rows as f32 / 67.);
        let sky = sky(cols, rows, &mut rng);
        let blocks = World::new().0;
        let mut cubes = Vec::new();
        for (y, z, x) in (0..H / 4).flat_map(|y| (0..W / 4).flat_map(move |z| (0..W / 4).map(move |x| (y * 4, z * 4, x * 4)))) {
            if (0..64).any(|i| blocks[(x + i % 4 + W * (z + i / 4 % 4 + W * (y + i / 16))) as usize] < FREE) {
                cubes.push([(x + 2 - W / 2) as f32, (y + 2) as f32, (z + 2 - W / 2) as f32]);
            }
        }
        Self {
            cw,
            ch,
            cols,
            rows,
            cells: vec![0; cols * rows],
            blocks,
            cubes,
            span: vec![(0., 0.); cols * rows],
            sides: vec![Side::default(); SIDES],
            sky,
            far: vec![f32::MAX; cols * rows],
            scale,
            focal: scale * AWAY,
            yaw: 0.,
            lift: 0.35,
            sun: [0.; 3],
            moon: [0.; 3],
            day: 1.,
            // It begins somewhere on its way, in the morning or later.
            clock: f64::from(rng.next()) * 110. + 480.,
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
        self.yaw = self.phase(TURN);
        // We rise and sink a little, which shows more of the top or of the cliffs.
        self.lift = 0.33 + 0.1 * self.phase(0.041).sin();
        let a = self.phase(DAY);
        let orbit = |a: f32| self.ours([62. * a.cos(), 22.5 * a.sin() + 2., -52. * a.sin()]);
        (self.sun, self.moon) = (orbit(a), orbit(a + std::f32::consts::PI));
        self.day = smooth((a.sin() + 0.3) / 0.6);
        self.cells.copy_from_slice(&self.sky);
        self.far.fill(f32::MAX);
        self.twinkle();
        let who = self.walkers();
        self.island(&who);
        self.lamp();
        self.ball();
        self.air();
        self.puffs();
        self.words();
    }

    /// The angle something turning at `speed` has reached. Kept small, so it stays exact for weeks.
    fn phase(&self, speed: f64) -> f32 {
        (self.clock * speed % std::f64::consts::TAU) as f32
    }

    /// A point given as we see it (right, up, away), in our frame.
    fn ours(&self, p: V) -> V {
        let (sin, cos) = self.lift.sin_cos();
        [p[0], p[1] * cos - p[2] * sin, p[2] * cos + p[1] * sin]
    }

    /// From a place on the island, with y from the lowest block, to our frame.
    fn out(&self, p: V) -> V {
        turn([p[0], p[1] - MIDDLE, p[2]], self.yaw)
    }

    /// The cell where a point of our frame is seen, and how far away it is.
    fn seen(&self, p: V) -> (f32, f32, f32) {
        let (sin, cos) = self.lift.sin_cos();
        let far = (p[2] * cos - p[1] * sin + AWAY).max(1.);
        (self.cols as f32 * 0.5 + p[0] / far * self.focal, self.rows as f32 * 0.47 - (p[1] * cos + p[2] * sin) / far * self.focal * 0.5, far)
    }

    fn twinkle(&mut self) {
        for k in 0..12 {
            let i = (hash(k, self.tick / 16) * self.cells.len() as f32) as usize % self.cells.len();
            if self.cells[i] & 127 == u16::from(b'.') {
                self.cells[i] = cell(b'*', GREY + 2);
            }
        }
    }

    /// The first block on a ray between two distances. `o` and `d` are in blocks, from the corner of the box.
    fn cast(&self, o: V, d: V, (least, most): (f32, f32)) -> Option<(f32, usize, u8)> {
        let size = [W as f32, H as f32, W as f32];
        let (mut near, mut out, mut axis) = (least, most, 1);
        let inv = d.map(|c| 1. / if c.abs() < 1e-7 { 1e-7 } else { c });
        for k in 0..3 {
            let (a, b) = (-o[k] * inv[k], (size[k] - o[k]) * inv[k]);
            if a.min(b) > near {
                (near, axis) = (a.min(b), k);
            }
            out = out.min(a.max(b));
        }
        if near >= out {
            return None;
        }
        let p = along(o, d, near + 1e-4);
        let mut at: [i32; 3] = std::array::from_fn(|k| (p[k] as i32).clamp(0, size[k] as i32 - 1));
        let way = d.map(|c| if c < 0. { -1 } else { 1 });
        let gap = inv.map(f32::abs);
        let mut next: V = std::array::from_fn(|k| ((at[k] + i32::from(way[k] > 0)) as f32 - o[k]) * inv[k]);
        let jump = [way[0], way[1] * W * W, way[2] * W];
        let mut i = at[0] + W * (at[2] + W * at[1]);
        let limit = [W, H, W];
        let mut t = near;
        loop {
            let what = self.blocks[i as usize];
            if what < FREE && (what != FALL || self.falls(at)) {
                return Some((t, axis, what));
            }
            if what > FREE + 2 {
                // Nothing is near: go to the side of the empty box around here.
                let n = i32::from(what - FREE);
                let mut go = f32::MAX;
                for k in 0..3 {
                    go = go.min(next[k] + gap[k] * n as f32);
                }
                t = go - 1e-3;
                if t > out {
                    return None;
                }
                let p = along(o, d, t);
                at = std::array::from_fn(|k| (p[k].max(0.) as i32).min(limit[k] - 1));
                next = std::array::from_fn(|k| ((at[k] + i32::from(way[k] > 0)) as f32 - o[k]) * inv[k]);
                i = at[0] + W * (at[2] + W * at[1]);
            }
            axis = if next[0] < next[1] { if next[0] < next[2] { 0 } else { 2 } } else if next[1] < next[2] { 1 } else { 2 };
            t = next[axis];
            at[axis] += way[axis];
            if t > out || at[axis] < 0 || at[axis] >= limit[axis] {
                return None;
            }
            next[axis] += gap[axis];
            i += jump[axis];
        }
    }

    /// Whether there's water in this block of the fall now. It gets thinner on its way down.
    fn falls(&self, at: [i32; 3]) -> bool {
        let down = (GROUND - at[1]) as f32 / GROUND as f32;
        hash(i64::from(at[0] * 97 + at[2]), (i64::from(at[1]) + self.tick * 2) / 3) > 0.12 + 0.85 * down.powf(0.8)
    }

    /// Whether a block is there, for a place from the corner of the box.
    fn solid(&self, p: V) -> f32 {
        let at = p.map(|c| c.floor() as i32);
        index(at[0] - W / 2, at[1], at[2] - W / 2).map_or(0., |i| f32::from(u8::from(self.blocks[i] < FREE && self.blocks[i] != FALL)))
    }

    /// Everybody who walks on the island.
    fn walkers(&self) -> Vec<Walker> {
        let (at, yaw, moving) = self.clawd();
        let step = (self.tick / 2 % 2) as usize;
        let blink = self.clock % 4.3 < 0.17;
        let mut parts: Vec<Part> = vec![([-3.5, 1.1, -1.9], [3.5, 5.4, 1.9], CRAB), ([-4.7, 2.3, -0.9], [4.7, 3.5, 0.9], CRAB)];
        for (i, x) in [-2.9, -1.5, 0.7, 2.1].into_iter().enumerate() {
            let up = if moving && i % 2 == step { 0.6 } else { 0. };
            parts.push(([x, up, -0.8], [x + 0.8, 1.2, 0.8], CRAB));
        }
        for x in [-2.5, 1.4] {
            parts.push(([x, if blink { 3.7 } else { 3.3 }, 1.8], [x + 1.1, if blink { 4. } else { 4.5 }, 2.], DARK));
        }
        for (low, high, _) in &mut parts {
            (*low, *high) = (low.map(|c| c * 1.3), high.map(|c| c * 1.3));
        }
        let mut all = vec![Walker { at, yaw, parts, size: 7.5 }];
        for (i, (x, z)) in [(8., 4.5), (-10., 12.), (-24., 2.)].into_iter().enumerate() {
            // Sheep. They turn now and then, and eat.
            let part = (self.clock / 9.) as i64 + i as i64 * 31;
            let now = smooth((self.clock % 9.) as f32 / 1.5);
            let way = |p: i64| hash(p, 5) * 6.;
            let eats = hash(part, 6) > 0.5;
            let (y, h) = (land(x, z).map_or(GROUND, |l| l.0) as f32 + 1., if eats { 0.4 } else { 2.2 });
            all.push(Walker {
                at: [x, y, z],
                yaw: way(part - 1) + (way(part) - way(part - 1)) * now,
                parts: vec![([-1.2, 0.9, -1.9], [1.2, 3.1, 1.5], WOOL), ([-0.6, h, 1.4], [0.6, h + 1.3, 2.7], DARK), ([-0.9, 0., -1.5], [0.9, 1., 1.1], DARK)],
                size: 4.,
            });
        }
        all
    }

    /// Where Clawd is on its round, the way it looks, and if it walks. With `says`, its words too.
    fn clawd(&self) -> (V, f32, bool) {
        let (place, yaw, moving, ..) = self.round();
        let high = |x: f32, z: f32| land(x, z).map_or(GROUND, |l| l.0) as f32 + 1.;
        // Steps of the ground are softened.
        let y = [(-0.8, 0.), (0.8, 0.), (0., -0.8), (0., 0.8)].iter().map(|o| high(place.0 + o.0, place.1 + o.1)).sum::<f32>() / 4.;
        ([place.0, y, place.1], yaw, moving)
    }

    /// The place on the round, the way, if it moves, which stop, and how long it's there.
    fn round(&self) -> ((f32, f32), f32, bool, usize, f32) {
        let way = |i: usize| {
            let (a, b) = (ROUTE[i].at, ROUTE[(i + 1) % ROUTE.len()].at);
            (a, b, (b.0 - a.0).hypot(b.1 - a.1) / SPEED)
        };
        let whole: f32 = (0..ROUTE.len()).map(|i| ROUTE[i].stay + way(i).2).sum();
        let mut t = (self.clock % f64::from(whole)) as f32;
        for (i, s) in ROUTE.iter().enumerate() {
            if t < s.stay {
                return (s.at, (s.look.0 - s.at.0).atan2(s.look.1 - s.at.1), false, i, t);
            }
            t -= s.stay;
            let (a, b, long) = way(i);
            if t < long {
                let k = t / long;
                return ((a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k), (b.0 - a.0).atan2(b.1 - a.1), true, i, 0.);
            }
            t -= long;
        }
        (ROUTE[0].at, 0., false, 0, 0.)
    }

    /// Our eye, in blocks from the corner of the box, and the ways right, up and ahead for us.
    fn view(&self) -> (V, V, V, V) {
        let (sin, cos) = self.lift.sin_cos();
        let back = |p: V| turn(p, -self.yaw);
        let eye = back([0., AWAY * sin, -AWAY * cos]);
        ([eye[0] + W as f32 / 2., eye[1] + MIDDLE, eye[2] + W as f32 / 2.], back([1., 0., 0.]), back([0., cos, sin]), back([0., -sin, cos]))
    }

    /// The way through the middle of a cell. Its length ahead is one.
    fn ray(&self, col: f32, row: f32, right: V, up: V, ahead: V) -> V {
        let (x, y) = ((col + 0.5 - self.cols as f32 * 0.5) / self.focal, (self.rows as f32 * 0.47 - row - 0.5) / self.focal * 2.);
        std::array::from_fn(|k| ahead[k] + right[k] * x + up[k] * y)
    }

    /// Draws the island and who is on it.
    fn island(&mut self, who: &[Walker]) {
        let corner = [W as f32 / 2., 0., W as f32 / 2.];
        let back = |p: V| turn(p, -self.yaw);
        let (eye, right, up, ahead) = self.view();
        let (sun, moon) = (unit(back(self.sun)), unit(back(self.moon)));
        // The cells that somebody may be in.
        let near: Vec<_> = who.iter().map(|w| {
            let (x, y, _) = self.seen(self.out([w.at[0], w.at[1] + 2.5, w.at[2]]));
            (x, y, w.size * self.scale * 1.3)
        }).collect();
        let reach = (46. * self.focal / AWAY * 1.25) as i32;
        let cx = self.cols as f32 * 0.5;
        // Most of the display is empty: see where the cubes are, and send rays only there.
        self.span.fill((f32::MAX, 0.));
        let half = |v: V| 2. * v.iter().map(|c| c.abs()).sum::<f32>();
        for i in 0..self.cubes.len() {
            let (x, y, far) = self.seen(self.out(self.cubes[i]));
            let (wide, high) = (half(right) * self.focal / far + 1., half(up) * self.focal / far * 0.5 + 1.);
            let deep = half(ahead) + 0.5;
            for row in (y - high).max(0.) as usize..((y + high).max(0.) as usize + 1).min(self.rows) {
                for span in &mut self.span[row * self.cols..][(x - wide).max(0.) as usize..((x + wide).max(0.) as usize + 1).min(self.cols)] {
                    *span = (span.0.min(far - deep), span.1.max(far + deep));
                }
            }
        }
        let wings = self.phase(0.55);
        let hub = self.seen(self.out(HUB));
        let reaches = 9. * self.scale * 1.3;
        for row in 0..self.rows {
            for col in (cx as i32 - reach).max(0) as usize..((cx as i32 + reach).max(0) as usize).min(self.cols) {
                let d = self.ray(col as f32, row as f32, right, up, ahead);
                let span = self.span[row * self.cols + col];
                let mut hit = if span.1 > 0. { self.cast(eye, d, span) } else { None }.map(|(far, axis, what)| {
                    let mut normal = [0.; 3];
                    normal[axis] = -d[axis].signum();
                    Hit { far, normal, at: along(eye, d, far), what }
                });
                // The mill's wings turn in a plane.
                let close = (col as f32 - hub.0).abs() < reaches && (row as f32 - hub.1).abs() < reaches * 0.5;
                let far = if close { (HUB[2] + corner[2] - eye[2]) / d[2] } else { -1. };
                let p = along(eye, d, far);
                let (x, y) = (p[0] - corner[0] - HUB[0], p[1] - HUB[1]);
                let r = x.hypot(y);
                if far > 0. && r < 9. && hit.as_ref().is_none_or(|h| far < h.far) {
                    let side = ((y.atan2(x) + wings) / std::f32::consts::FRAC_PI_2).rem_euclid(1.) * std::f32::consts::FRAC_PI_2 * r;
                    if side < if r > 2. { 1.9 } else { 0.7 } {
                        hit = Some(Hit { far, normal: [0., 0., -d[2].signum()], at: p, what: if side < 0.6 { WOOD } else { WALL } });
                    }
                }
                for (w, &(x, y, size)) in who.iter().zip(&near) {
                    if (col as f32 - x).abs() < size && (row as f32 - y).abs() < size * 0.5 {
                        let o = turn([eye[0] - corner[0] - w.at[0], eye[1] - w.at[1], eye[2] - corner[2] - w.at[2]], -w.yaw);
                        if let Some((far, normal, what)) = meet(&w.parts, o, turn(d, -w.yaw)) && hit.as_ref().is_none_or(|h| far < h.far) {
                            hit = Some(Hit { far, normal: turn(normal, w.yaw), at: along(eye, d, far), what });
                        }
                    }
                }
                if let Some(hit) = hit {
                    let i = row * self.cols + col;
                    self.far[i] = hit.far;
                    self.cells[i] = self.shade(&hit, sun, moon);
                }
            }
        }
    }

    /// The side of a block that was hit. Many cells see the same one, so it's remembered, and its shadows are looked
    /// up again after a second. What moves is always new.
    fn side(&mut self, hit: &Hit, block: [i64; 3], sun: V, moon: V) -> Side {
        let moves = matches!(hit.what, FALL | CRAB | WOOL | DARK) || hit.normal[2] != 0. && (hit.at[2] - W as f32 / 2. - HUB[2]).abs() < 0.01;
        let axis = (0..3).fold(0, |a, k| if hit.normal[k].abs() > hit.normal[a].abs() { k } else { a });
        let key = ((block[0] + i64::from(W) * (block[2] + i64::from(W) * block[1])) * 3 + axis as i64 + 1) as u32;
        // They don't all change at the same time.
        let when = (self.tick as u32).wrapping_add(key % 8) / 8;
        let slot = key.wrapping_mul(0x9E37_79B9) as usize >> (32 - SIDES.trailing_zeros());
        let old = self.sides[slot];
        if !moves && old.key == key && old.when == when {
            return old;
        }
        let middle = if moves { hit.at } else { std::array::from_fn(|k| block[k] as f32 + 0.5 + hit.normal[k] * 0.5) };
        let normal = if !moves && old.key == key {
            old.normal
        } else if matches!(hit.what, GRASS | DIRT | ROCK | LEAF | PINE | ROOF) {
            // Round things are lit as if they were round: away from where the blocks are.
            let inside = along(middle, hit.normal, -0.5);
            let mut out = hit.normal.map(|c| c * 1.2);
            for k in 0..3 {
                for s in [-3f32, -1., 1., 3.] {
                    let mut p = inside;
                    p[k] += s;
                    out[k] -= s.signum() * self.solid(p);
                }
            }
            unit(out)
        } else {
            hit.normal
        };
        let from = along(middle, hit.normal, 0.06);
        let side = Side { key, when, normal, lit: [sun, moon].map(|to| dot(normal, to) > 0. && self.cast(from, to, (0., 70.)).is_none()) };
        if !moves {
            self.sides[slot] = side;
        }
        side
    }

    /// The character and colour of a place on the island, in the light of the sun, the moon and the lamps.
    fn shade(&mut self, hit: &Hit, sun: V, moon: V) -> u16 {
        let inside = along(hit.at, hit.normal, -0.3);
        let block = inside.map(|c| c.floor() as i64);
        let own = hash(block[0] * 211 + block[1], block[2]);
        let side = self.side(hit, block, sun, moon);
        let n = side.normal;
        let light = |to: V, power: f32, lit: bool| if lit { power * dot(n, to).max(0.) } else { 0. };
        let (day, lunar) = (light(sun, 1., side.lit[0]), light(moon, 0.55, side.lit[1]));
        // Under an open sky there's always a little light, and less below.
        let open = 0.5 + 0.5 * n[1];
        let base = 0.07 + (0.05 + 0.13 * self.day) * open;
        let place = [hit.at[0] - W as f32 / 2., hit.at[1], hit.at[2] - W as f32 / 2.];
        let lamps: f32 = if self.day == 1. { 0. } else { LIGHTS.iter().map(|(at, size)| {
            let to: V = std::array::from_fn(|k| at[k] - place[k]);
            let d2 = dot(to, to);
            if d2 > size * size * 5. { 0. } else { glow(d2, *size) * (0.45 + 0.55 * (dot(to, hit.normal) / d2.sqrt().max(0.1)).max(0.)) }
        }).sum::<f32>() * 0.85 * (1. - self.day) };
        let light = base + day + lunar + lamps;
        let ramp = |to: u16, k: f32| to + (k * 3.7).clamp(0., 3.) as u16;
        let warm = day + lamps > lunar + 0.12;
        let blink = |n: i64| hash(block[0] * 7 + block[2] * 131 + block[1] * 17, self.tick / n);
        let (k, color) = match hit.what {
            GRASS => (light * 0.62, ramp(GREEN, light * 0.72)),
            DIRT => (light * 0.7, ramp(WARM, light * 0.8)),
            ROCK => (light * 0.75 + 0.1, ramp(if warm { WARM } else { VIOLET }, light * 0.6 + 0.2)),
            CRYSTAL => (0.62 + 0.25 * (self.phase(0.7) + own * 3.).sin(), VIOLET + 2 + u16::from(own > 0.6)),
            WATER => {
                let shine = if blink(5) > 0.86 { 0.35 } else { 0. };
                (light * 0.55 + 0.12 + shine, ramp(TEAL, light * 0.75 + 0.12 + shine))
            }
            FALL => (light * 0.6 + 0.2, ramp(TEAL, light * 0.7 + 0.3)),
            WALL => (light * 0.8, ramp(if lamps > day + lunar { GOLD } else { GREY }, light * 0.9)),
            WOOD => (light * 0.65, ramp(WARM, light * 0.7)),
            ROOF => (light * 0.75, ramp(GOLD, light * 0.7)),
            WINDOW => if self.day < 0.6 { (0.95, GOLD + 3) } else { (light * 0.6, ramp(TEAL, light * 0.6)) },
            LEAF => (light * 0.8, ramp(ROSE, light * 0.85 + 0.1 * own)),
            PATH => (light * 0.75, ramp(GOLD, light * 0.75)),
            FLOWER => (light * 0.5 + 0.35, [ROSE, GOLD, VIOLET][(own * 3.) as usize] + 2 + u16::from(light > 0.5)),
            LAMP => (0.95, if self.day < 0.6 { CREAM } else { GOLD + 2 }),
            SERVER => {
                let on = blink(4) > 0.55;
                (if on { 0.8 } else { 0.3 }, if on { [TEAL + 2, GOLD + 2, TEAL + 3, CLAY][(own * 4.) as usize] } else { GREY + 1 })
            }
            PINE => (light * 0.65, ramp(TEAL, light * 0.55)),
            CRAB => (light * 0.5 + 0.55, [CLAY, CLAY, CLAY, PEACH][(light * 3.).clamp(0., 3.) as usize]),
            WOOL => (light * 0.7 + 0.25, ramp(GREY, light * 0.8 + 0.3)),
            _ => return cell(b' ', 0),
        };
        let level = (1.1 + k * 9. + (own - 0.5) * 1.2).clamp(1., 9.);
        cell(if hit.what == WATER && level < 8. { b"..--~~=="[level as usize] } else { RAMP[level as usize] }, color)
    }

    /// Draws one character at a distance, behind what is nearer.
    fn dot(&mut self, char: u8, x: f32, y: f32, far: f32, color: u16) {
        let (x, y) = (x.floor(), y.floor());
        if x >= 0. && y >= 0. && x < self.cols as f32 && y < self.rows as f32 {
            let i = y as usize * self.cols + x as usize;
            if self.far[i] > far {
                self.cells[i] = cell(char, color);
            }
        }
    }

    /// The sun is the Claude spark.
    fn lamp(&mut self) {
        let (cx, cy, far) = self.seen(self.sun);
        let wide = 5.2 / far * self.focal;
        let (spin, breath) = (self.phase(0.11), 1. + 0.03 * self.phase(1.1).sin());
        for dy in -(wide as i32)..=wide as i32 {
            for dx in -(wide * 2.) as i32..=(wide * 2.) as i32 {
                let (x, y) = (dx as f32 / wide, dy as f32 * 2. / wide);
                let (gap, r) = (spark(x, y, spin, breath).0, x.hypot(y));
                if gap < 0.04 {
                    let hot = 1.15 - 0.75 * r;
                    let color = if hot > 0.72 { CREAM } else if hot > 0.5 { PEACH } else { CLAY };
                    self.dot(BODY[(hot * 5.).clamp(0., 5.) as usize], cx + dx as f32, cy + dy as f32, far, color);
                } else if hash(i64::from(dx), i64::from(dy) + 50) > 0.35 + 0.33 * r {
                    self.dot(b'.', cx + dx as f32, cy + dy as f32, far, WARM + 2);
                }
            }
        }
    }

    /// The moon, with the side towards the sun lit, and now and then a balloon.
    fn ball(&mut self) {
        let to = unit(std::array::from_fn(|k| self.sun[k] - self.moon[k] * 0.2 - if k == 2 { 60. } else { 0. }));
        self.round_thing(self.moon, 3.6, to, |x, y, _| if hash((x * 2.2 + 9.) as i64, (y * 2.2 + 9.) as i64) > 0.7 { (GREY, 0.6) } else { (GREY, 1.) });
        // A balloon crosses in front, and the next time behind.
        let t = (self.clock % 170.) as f32;
        let side = if (self.clock / 170.) as i64 % 2 == 0 { -58. } else { 62. };
        if t < 75. {
            let at = self.ours([-112. + 3. * t, 12. + 2. * self.phase(0.5).sin() + 0.08 * t, side]);
            let light = if self.day > 0.5 { unit(std::array::from_fn(|k| self.sun[k] - at[k])) } else { unit(std::array::from_fn(|k| self.moon[k] - at[k])) };
            for (x, y) in (0..8).flat_map(|i| [(-1.6 + i as f32 * 0.1, -5.5 - i as f32 * 0.25), (1.6 - i as f32 * 0.1, -5.5 - i as f32 * 0.25)]) {
                let (x, y, far) = self.seen([at[0] + x, at[1] + y, at[2]]);
                self.dot(b'|', x, y, far, WARM + 2);
            }
            self.round_thing(at, 6., light, |x, _, z| (if (x.atan2(z.max(0.05)) * 3.5).rem_euclid(2.) < 1. { CLAY } else { CREAM }, 1.));
            let (x, y, far) = self.seen([at[0], at[1] - 8.2, at[2]]);
            for (k, c) in (-2i32..).zip(b"[##]") {
                self.dot(*c, x + k as f32 + 0.5, y, far, if (-1..1).contains(&k) { CLAY } else { WARM + 3 });
                self.dot(b'=', x + k as f32 + 0.5, y + 1., far, WARM + 2);
            }
        }
    }

    /// A lit ball. `skin` gives the colour and how light it is, for a place on it.
    fn round_thing(&mut self, at: V, size: f32, to: V, skin: impl Fn(f32, f32, f32) -> (u16, f32)) {
        let (cx, cy, far) = self.seen(at);
        let wide = size / far * self.focal;
        for dy in -(wide as i32) / 2 - 1..=wide as i32 / 2 + 1 {
            for dx in -(wide as i32) - 1..=wide as i32 + 1 {
                let (x, y) = (dx as f32 / wide, -dy as f32 * 2. / wide);
                let z2 = 1. - x * x - y * y;
                if z2 > 0. {
                    let z = z2.sqrt();
                    let (color, tone) = skin(x, y, z);
                    let light = ((x * to[0] + y * to[1] - z * to[2]).max(0.) * 0.9 + 0.14) * tone;
                    let color = match color {
                        CLAY => [WARM + 1, WARM + 2, CLAY, PEACH][(light * 3.9).clamp(0., 3.) as usize],
                        CREAM => [WARM + 1, WARM + 3, PEACH, CREAM][(light * 3.9).clamp(0., 3.) as usize],
                        _ => color + (light * 3.9).clamp(0., 3.) as u16,
                    };
                    self.dot(RAMP[(1.5 + light * 7.5).clamp(1., 9.) as usize], cx + dx as f32, cy + dy as f32, far, color);
                }
            }
        }
    }

    /// Small things in the air: petals, smoke, birds, and at night fireflies.
    fn air(&mut self) {
        for i in 0..44 {
            // Petals fall from the tree, over the edge and out of sight.
            let long = 20. + 8. * hash(i, 1);
            let t = self.clock / f64::from(long) + f64::from(hash(i, 2));
            let (k, go) = (t.fract() as f32, t as i64);
            let from = self.out([TREE[0] - 8. + 16. * hash(i, go), TREE[1] - 3., TREE[2] - 8. + 16. * hash(i + 50, go)]);
            let sway = (self.phase(0.9) + i as f32).sin();
            let (x, y, far) = self.seen([from[0] + 26. * k * k + 1.5 * sway, from[1] - 52. * k, from[2] - 8. * k]);
            self.dot(b"',*"[(i % 3) as usize], x, y, far, ROSE + if k > 0.75 { 1 } else { 2 });
        }
        for i in 0..14 {
            let k = ((self.clock * 0.11 + i as f64 / 14.) % 1.) as f32;
            let from = self.out([-15.5, GROUND as f32 + 17., -11.]);
            let (x, y, far) = self.seen([from[0] + 9. * k * k + k * (i as f32 + self.phase(0.6)).sin(), from[1] + 11. * k, from[2]]);
            self.dot(if k < 0.3 { b'o' } else if k < 0.7 { b'~' } else { b'.' }, x, y, far, GREY + if k < 0.5 { 2 } else { 1 });
        }
        for i in 0..5 {
            let a = self.phase(0.16) + i as f32 * 0.16 + if i % 2 == 0 { 0.07 } else { 0. };
            let lift = 24. + 3. * (a * 2.).sin() + (i % 2) as f32 * 1.6;
            let (x, y, far) = self.seen([44. * a.cos(), lift, 44. * a.sin()]);
            if self.day > 0.4 {
                self.dot(if (self.tick + i) / 2 % 3 == 0 { b'^' } else { b'v' }, x, y, far, GREY + 2);
            }
        }
        if self.day < 0.45 {
            for i in 0..18 {
                let a = self.phase(0.1 + 0.05 * (i % 4) as f64) + i as f32 * 2.4;
                let (x, z) = (LARGE.0 + 20. * (hash(i, 3) - 0.3) * a.cos() + 6., 18. * a.sin() * hash(i, 4));
                if hash(i, self.tick / 6) > 0.35 {
                    let p = self.out([x, GROUND as f32 + 3. + 5. * hash(i, 5), z]);
                    let (x, y, far) = self.seen(p);
                    self.dot(b'.', x, y, far - 1., GOLD + 3);
                }
            }
        }
    }

    /// Thin clouds that drift around the island, behind it and in front.
    fn puffs(&mut self) {
        for i in 0..5i64 {
            let a = self.phase(0.013) + i as f32 * 1.26 + hash(i, 8);
            let at = self.ours([(66. + 8. * hash(i, 9)) * a.cos(), -24. + 21. * hash(i, 10), 62. * a.sin()]);
            let (cx, cy, far) = self.seen(at);
            let (wide, high) = ((16. + 8. * hash(i, 11)) * self.scale, 2.6 * self.scale);
            for dy in -high as i32..=high as i32 {
                for dx in -wide as i32..=wide as i32 {
                    let (x, y) = (dx as f32 / wide, dy as f32 / high);
                    let k = 1. - x * x - y * y;
                    if k < 0.33 {
                        continue;
                    }
                    let k = k * cloud(x * 2.6 + i as f32 * 9., y * 2.2);
                    if k > 0.29 {
                        self.dot(if k > 0.42 { b':' } else { b'.' }, cx + dx as f32, cy + dy as f32, far, GREY + u16::from(k > 0.36));
                    }
                }
            }
        }
    }

    /// What Clawd says, below the island.
    fn words(&mut self) {
        let (.., moving, i, t) = self.round();
        let text = ROUTE[i].says[usize::from(self.day < 0.5)];
        if moving || text.is_empty() || !(1.5..13.5).contains(&t) {
            return;
        }
        let n = (((t - 1.5) * 16.) as usize).min(text.len());
        let (x, y) = ((self.cols as i32 - text.len() as i32) / 2, self.rows as i32 - self.rows as i32 / 11);
        put(&mut self.cells, self.cols, &text.as_bytes()[..n], x, y, if t > 12.8 { WARM + 2 } else { CLAY });
    }
}

/// What a ray meets first of some boxes.
fn meet(parts: &[Part], o: V, d: V) -> Option<(f32, V, u8)> {
    let mut best: Option<(f32, V, u8)> = None;
    for &(low, high, what) in parts {
        let (mut near, mut out, mut side) = (f32::MIN, f32::MAX, 0);
        for k in 0..3 {
            let dk = if d[k].abs() < 1e-6 { 1e-6 } else { d[k] };
            let (a, b) = ((low[k] - o[k]) / dk, (high[k] - o[k]) / dk);
            if a.min(b) > near {
                (near, side) = (a.min(b), k);
            }
            out = out.min(a.max(b));
        }
        if near < out && near > 0. && best.is_none_or(|b| near < b.0) {
            let mut normal = [0.; 3];
            normal[side] = -d[side].signum();
            best = Some((near, normal, what));
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_island_stays_in_range() {
        for (w, h) in [(1920, 1080), (1366, 768), (100, 100), (3840, 2160)] {
            let mut art = Art::new(w, h, 48, 42);
            let (mut stops, mut days) = ([false; ROUTE.len()], [false; 2]);
            for i in 0..if w == 1366 { 1_600 } else { 400 } {
                art.step(0.25);
                assert!(art.cells.iter().all(|&c| (32..127).contains(&(c & 127)) && usize::from(c >> 7) < COLORS.len()), "{i}");
                if i % 97 == 0 {
                    // No ray that would meet something is left out or begins too late. Only at an edge, rounding decides.
                    let mut other = 0;
                    let (eye, right, up, ahead) = art.view();
                    for (i, span) in art.span.iter().enumerate() {
                        let d = art.ray((i % art.cols) as f32, (i / art.cols) as f32, right, up, ahead);
                        let far = |h: Option<(f32, usize, u8)>| h.map_or(0., |h| h.0);
                        let (all, short) = (far(art.cast(eye, d, (0., 999.))), if span.1 > 0. { far(art.cast(eye, d, *span)) } else { 0. });
                        other += usize::from((all - short).abs() > 0.05);
                    }
                    assert!(other * 1000 <= art.cells.len(), "{w} {i}: {other}");
                }
                // The island is always there, and Clawd always stands on it.
                let solid = art.far.iter().filter(|f| **f < 400.).count();
                assert!(solid * 16 > art.far.len(), "{w} {i}: {solid}");
                let at = art.clawd().0;
                assert!(land(at[0], at[2]).is_some() || (14. ..30.).contains(&at[0]), "{at:?}");
                stops[art.round().3] = true;
                days[usize::from(art.day < 0.5)] = true;
            }
            assert!(w != 1366 || stops.iter().all(|&s| s) && days == [true; 2], "{stops:?} {days:?}");
        }
    }
}
