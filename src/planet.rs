//! Planet of thoughts: a planet whose great storm is the Claude spark, thoughts in its ring, and
//! Clawd watching from a small moon. Built with `--features planet`.

use crate::art::{self, BODY, Rng, THOUGHTS, cell, clawd, put, spark};
use std::f32::consts::{PI, TAU};

const LINES: [&str; 10] = [
    "One small step for Clawd.", "Is that storm... me?", "Low gravity. High hopes.", "Nice planet. Good rings.",
    "Hello, down there!", "So many thoughts.", "I can see your prompt from here.", "It's quiet up here.",
    "Orbiting an idea...", "No bugs in space. Yet.",
];
/// 0xRRGGBB: space, the moon, stars, the planet from shadow to light, cream, and two for the ring.
pub const COLORS: [u32; 12] = [
    0x101015, 0x24232b, 0x3a3741, 0x6d6872, 0x4a2b24, 0x7d4a38, 0xb4634a, 0xd97757, 0xeda082, 0xf3e9dc, 0x574c43,
    0x8f7d6a,
];
const STAR: u16 = 3;
const CLAY: u16 = 7;
const CREAM: u16 = 9;
const RING: u16 = 10;
const SHADE: &[u8; 10] = b" .:-=+*#%@";
/// The planet and its ring lean this much, and the ring is seen this far from its edge.
const LEAN: f32 = -0.32;
const OPEN: f32 = 0.3;
/// Where the light comes from: up, left and behind us.
const LIGHT: (f32, f32, f32) = (-0.6, -0.42, 0.68);
/// Moves a second; more would only cost more.
const TICKS: f64 = 6.;

pub struct Art {
    pub cw: i32,
    pub ch: i32,
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<u16>,
    grain: Vec<f32>,
    clock: f64,
    tick: i64,
    rng: Rng,
    /// Seconds until the next hop; below 0 it is in the air.
    hop: f32,
    said: f32,
    line: &'static str,
}

/// A number from 0 to 1 that is always the same for the same place.
fn noise(a: i32, b: i32) -> f32 {
    let mut n = (a.wrapping_mul(374_761_393) ^ b.wrapping_mul(668_265_263)) as u32;
    n = (n ^ n >> 13).wrapping_mul(1_274_126_177);
    ((n ^ n >> 16) & 0xffff) as f32 / 65536.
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
            grain: (0..cols * rows).map(|_| rng.next()).collect(),
            clock: 0.,
            tick: -1,
            rng,
            hop: 9.,
            said: 0.,
            line: LINES[0],
        }
    }

    /// Moves everything on by `dt` seconds and fills `cells`.
    pub fn step(&mut self, dt: f32) {
        self.clock += f64::from(dt);
        self.hop -= dt;
        self.said += dt;
        if self.hop < -3. {
            self.hop = 10. + self.rng.next() * 12.;
            self.line = self.rng.pick(&LINES);
            self.said = 0.;
        }
        let tick = (self.clock * TICKS) as i64;
        if tick != self.tick {
            self.tick = tick;
            self.space();
            self.thoughts();
            self.moon();
        }
    }

    /// The angle something turning at `speed` has reached. Kept small, so it stays exact for weeks.
    fn phase(&self, speed: f64) -> f32 {
        (self.tick as f64 / TICKS * speed % std::f64::consts::TAU) as f32
    }

    /// The planet's middle and radius, in pixels.
    fn planet(&self) -> (f32, f32, f32) {
        let (w, h) = ((self.cols as i32 * self.cw) as f32, (self.rows as i32 * self.ch) as f32);
        (w * 0.63, h * 0.42, w.min(h) * 0.265)
    }

    /// Stars, the planet and the dust of the ring.
    fn space(&mut self) {
        let (cx, cy, radius) = self.planet();
        let (sin, cos) = LEAN.sin_cos();
        let (tip, up) = (OPEN, (1. - OPEN * OPEN).sqrt());
        let (spin, drift) = (self.phase(0.16), self.phase(0.05));
        for i in 0..self.cells.len() {
            let grain = self.grain[i];
            let x = (((i % self.cols) as f32 + 0.5) * self.cw as f32 - cx) / radius;
            let y = (((i / self.cols) as f32 + 0.5) * self.ch as f32 - cy) / radius;
            // Along the ring, and across it.
            let (u, v) = (x * cos + y * sin, y * cos - x * sin);
            let r2 = x * x + y * y;
            let deep = v / tip;
            let far = (u * u + deep * deep).sqrt();
            let in_ring = (1.32..2.3).contains(&far) && !(1.76..1.84).contains(&far);
            if in_ring && (deep > 0. || r2 > 1.) {
                let lane = (far * 34.) as i32;
                let turn = (u.atan2(deep) - drift * 2. + TAU * 2.) % TAU;
                let dust = noise(lane, (turn * 40.) as i32);
                let thick = 0.42 + 0.3 * noise(lane, 7);
                if dust < thick {
                    let near = deep > 0.;
                    let char = if dust < 0.1 { b'=' } else if dust < 0.3 { b'-' } else { b'.' };
                    self.cells[i] = cell(char, if near && dust < 0.3 { RING + 1 } else { RING });
                    continue;
                }
            }
            self.cells[i] = if r2 < 1. {
                let z = (1. - r2).sqrt();
                let lat = (z * tip - v * up).clamp(-1., 1.).asin();
                let lon = u.atan2(v * tip + z * up) - spin;
                let light = (x * LIGHT.0 + y * LIGHT.1 + z * LIGHT.2).max(0.);
                // The storm, on the side of the planet that turns past.
                let (east, north) = ((lon - 0.4 + 3. * PI).rem_euclid(TAU) - PI, lat - 0.28);
                let gap = spark(east * lat.cos() / 0.46, -north / 0.46, drift * 2., 1.).0;
                if gap < 0. && light > 0.04 {
                    cell(BODY[(1.5 + grain * 4.4) as usize], if light > 0.35 { CREAM } else { 6 })
                } else {
                    let bend = 0.4 * (lon * 3. + lat * 4.).sin() + 0.25 * (lon * 5. - lat * 9.).sin();
                    let band = 0.5 + 0.5 * (lat * 11. + bend).sin();
                    let calm = (gap * 4.).clamp(0.25, 1.); // darker around the storm
                    let v = light.powf(0.8) * (0.42 + 0.5 * band + 0.16 * (grain - 0.5)) * calm;
                    let color = if v < 0.13 { 4 } else if v < 0.3 { 5 } else if v < 0.5 { 6 } else if v < 0.76 { 7 } else { 8 };
                    cell(SHADE[(v.clamp(0., 0.99) * 10.) as usize], color)
                }
            } else if grain > 0.987 {
                let own = (grain - 0.987) / 0.013;
                let light = (self.phase(0.5 + (own * 8.).floor() as f64 * 0.1) + own * 40.).sin();
                let char = if own > 0.93 { b'*' } else if own > 0.7 { b'+' } else { b'.' };
                cell(char, if light > 0.75 && own > 0.5 { CREAM } else if light > -0.3 { STAR } else { 2 })
            } else {
                cell(b' ', 0)
            };
        }
    }

    /// Thoughts go round in the ring, and out of sight behind the planet.
    fn thoughts(&mut self) {
        let (cx, cy, radius) = self.planet();
        let (sin, cos) = LEAN.sin_cos();
        for (i, text) in THOUGHTS.into_iter().enumerate() {
            let far = [1.5, 2.08, 1.64, 2.2][i % 4];
            // The inner ones are faster, as in real rings.
            let speed = [0.1, 0.06, 0.085, 0.055][i % 4];
            let (deep, u) = (i as f32 * TAU * 5. / 16. + self.phase(speed)).sin_cos();
            let (u, v) = (-u * far, deep * far * OPEN);
            let (x, y) = (u * cos - v * sin, u * sin + v * cos);
            let row = ((cy + y * radius) / self.ch as f32) as i32;
            let left = ((cx + x * radius) / self.cw as f32) as i32 - text.len() as i32 / 2 - 1;
            for (x, c) in (left..).zip(format!(" {text} ").bytes()) {
                let px = ((x as f32 + 0.5) * self.cw as f32 - cx) / radius;
                let py = ((row as f32 + 0.5) * self.ch as f32 - cy) / radius;
                if deep > 0. || px * px + py * py > 1. {
                    let color = if deep > 0.1 { CREAM } else if deep > -0.4 { 8 } else { RING + 1 };
                    put(&mut self.cells, self.cols, &[c], x, row, color);
                }
            }
        }
    }

    /// The small moon at the bottom left, with Clawd, a flag, and hardly any gravity.
    fn moon(&mut self) {
        let (w, h) = ((self.cols as i32 * self.cw) as f32, (self.rows as i32 * self.ch) as f32);
        let (mx, top, round) = (w * 0.15, h * 0.8, h * 1.1);
        for x in 0..self.cols {
            let off = (x as f32 + 0.5) * self.cw as f32 - mx;
            let y = top + round - (round * round - off * off).max(0.).sqrt();
            let first = (y / self.ch as f32) as usize;
            for row in first..self.rows {
                let i = row * self.cols + x;
                let grain = self.grain[i];
                self.cells[i] = if row == first {
                    cell(if grain < 0.8 { b'_' } else { b'.' }, 11)
                } else {
                    let depth = (row - first) as f32 / 14.;
                    let color = if grain + depth * 0.5 < 0.45 { 3 } else { 2 };
                    cell(if grain < 0.12 { b':' } else if grain < 0.34 { b'.' } else { b' ' }, color)
                };
            }
        }
        let (at, ground) = ((mx / self.cw as f32) as i32, (top / self.ch as f32) as i32);
        for (x, y, crater) in [(-22, 4, "(_____)"), (16, 5, "(___)"), (-4, 7, "(_________)"), (36, 9, "(_____)")] {
            put(&mut self.cells, self.cols, crater.as_bytes(), at + x, ground + y, STAR);
        }

        let wave = (self.tick / 3 % 2) as usize;
        for (i, line) in [["|~*~~", "|*~~*"][wave], ["|~~*~", "|~*~~"][wave], "|", "|", "|"].into_iter().enumerate() {
            put(&mut self.cells, self.cols, line.as_bytes(), at + 14, ground - 4 + i as i32, if i < 2 { CLAY } else { 11 });
        }

        let up = if self.hop < 0. { (7. * (-self.hop / 3. * PI).sin()).round() as i32 } else { 0 };
        let blink = self.clock % 4.7 < 0.17;
        clawd(&mut self.cells, self.cols, at - 9, ground - 4 - up, (up > 0).then_some(0), blink, (CLAY, CREAM));
        let text = if self.hop < 0. { "wheee" } else if self.said < 7. { self.line } else { return };
        let typed = if self.hop < 0. { text.len() } else { ((self.said * 18.) as usize).min(text.len()) };
        put(&mut self.cells, self.cols, &text.as_bytes()[..typed], at - 6, ground - 6 - up, CREAM);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_hour_in_orbit_stays_in_range() {
        for (w, h) in [(1920, 1080), (1366, 768), (100, 100), (3840, 2160)] {
            let mut art = Art::new(w, h, 48, 42);
            for i in 0..if w == 1366 { 12_000 } else { 1_500 } {
                art.step(0.3);
                assert!(art.cells.iter().all(|&c| (32..127).contains(&(c & 127)) && usize::from(c >> 7) < COLORS.len()), "{i}");
            }
        }
    }
}
