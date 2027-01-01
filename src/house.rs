//! The Cutaway House: a dollhouse without its front wall, in the rain. Six Clawds live in it, the Claude spark hangs
//! in the attic, and DeepSeek's whale has the cellar, which is under water.
//! x is to the right, y up and z away from us, from the cut at the front. The cut always stays at the same place of the
//! display and only what is behind it shifts, as when you move your head before a window. So as long as we don't move,
//! each ray is traced once (`spots`) and only the light is new.

use std::f32::consts::FRAC_PI_2;

use crate::art::{self, BODY, Rng, V, along, cell, cloud, dot, glow, hash, noise, put, smooth, spark, unit};

/// 0xRRGGBB: night, seven hues in five steps, the whale's blue in seven, and clay to cream.
pub const COLORS: [u32; 47] = [
    0x0c0b0d, 0x1f1d21, 0x3a373d, 0x66616a, 0x9d979e, 0xddd6d6, 0x241813, 0x4a2e21, 0x7b4c33, 0xb0764d, 0xe2b07f, 0x2b2110, 0x5a4319,
    0x96712f, 0xcf9f4b, 0xf8dd98, 0x2d151d, 0x5c2636, 0x97415a, 0xcf6d82, 0xf7b3b2, 0x1c172d, 0x37295c, 0x5d489b, 0x8f78cc, 0xcfc1f5,
    0x0f2424, 0x1b4a47, 0x2f7a72, 0x5cb3a4, 0xb4e8d8, 0x162014, 0x2b4426, 0x4a6e3b, 0x7fa25b, 0xc3d996, 0x0d1226, 0x152150, 0x22368c,
    0x3a55d0, 0x4d6bfe, 0x8fa3ff, 0xe0e7ff, 0x8a4a35, 0xd97757, 0xf3b67e, 0xfff1dd,
];
const GREY: u16 = 1;
const WARM: u16 = 6;
const GOLD: u16 = 11;
const ROSE: u16 = 16;
const VIOLET: u16 = 21;
const TEAL: u16 = 26;
const GREEN: u16 = 31;
const BLUE: u16 = 36;
const RUST: u16 = 43;
const CLAY: u16 = 44;
const PEACH: u16 = 45;
const CREAM: u16 = 46;
const RAMP: &[u8] = b" .:-=+*#%@";

const LINES: f32 = 108.;
const TICKS: f64 = 8.;
/// How many pieces of surfaces are remembered, as a power of two.
const PIECES: u32 = 15;
/// How far we are from the cut, and the places we look from: we stay at one, then glide to the next.
const AWAY: f32 = 130.;
const PLACES: [(f32, f32); 4] = [(-12., 80.), (-52., 74.), (10., 88.), (52., 77.)];
const STAY: f64 = 48.;
const GLIDE: f64 = 13.;
/// Seconds for an evening, a night and a morning.
const DAY: f64 = 260.;
/// The house: half its width, how deep it is, the ground, the eaves and the ridge.
const WIDE: f32 = 58.;
const DEEP: f32 = 30.;
const GROUND: f32 = 24.;
const EAVES: f32 = 66.;
const RIDGE: f32 = 90.;
const SLOPE: f32 = (RIDGE - EAVES) / WIDE;
/// The height of the water in the cellar.
const SEA: f32 = 18.;

/// What a surface has on it. From GLOWS on, it moves, or shines by itself.
const PLAIN: u8 = 0;
const BOARDS: u8 = 1;
const TILES: u8 = 2;
const STRIPES: u8 = 3;
const BRICKS: u8 = 4;
const BOOKS: u8 = 5;
const LEAVES: u8 = 6;
const RUG: u8 = 7;
/// Nothing to see, but it has a shadow: where somebody stands.
const GHOST: u8 = 8;
const GLOWS: u8 = 10;
const PANE: u8 = 11;
const SCREEN: u8 = 12;
const LEDS: u8 = 13;
const OVEN: u8 = 14;
const WATER: u8 = 15;
const SURFACE: u8 = 16;
const PIPE: u8 = 17;

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Box,
    Ball,
    Tube,
}
use Shape::{Ball, Box as Block, Tube};

/// A thing: its shape, which fills a box given as x, y and z from and to, its hue, how light it is, and what's on it.
type Thing = (Shape, [f32; 6], u16, f32, u8);

struct Room {
    low: V,
    high: V,
    /// The lamp, how far it reaches, and another light: a fire, a screen or a window.
    lamp: (V, f32),
    other: (V, f32),
    wall: (u16, f32, u8),
    floor: (u16, f32, u8),
    /// The hue of a wall in the other light.
    tint: u16,
    things: &'static [Thing],
}

const KITCHEN: usize = 0;
const LIVING: usize = 1;
const GREENHOUSE: usize = 2;
const BEDROOM: usize = 3;
const STUDY: usize = 4;
const BATH: usize = 5;
const ATTIC: usize = 6;
const CELLAR: usize = 7;
const OUTSIDE: usize = 8;

/// In each room, y is from its floor.
const ROOMS: [Room; 9] = [
    Room {
        low: [-56., 24., 0.], high: [-20., 43., DEEP],
        lamp: ([-40., 14., 11.], 15.), other: ([-31., 3., 7.], 7.),
        wall: (GOLD, 0.62, PLAIN), floor: (GREY, 0.85, TILES), tint: ROSE,
        things: &[
            (Tube, [-40.1, -39.9, 15.5, 19., 10.9, 11.1], GREY, 0.5, PLAIN),
            (Ball, [-42.2, -37.8, 13., 16., 8.8, 13.2], GOLD, 1., GLOWS),
            // The counter at the back, with cupboards, a sink and a window.
            (Block, [-56., -28., 0., 6.6, 24., 30.], TEAL, 0.75, STRIPES),
            (Block, [-56., -28., 6.6, 7.3, 23.5, 30.], WARM, 1.1, PLAIN),
            (Block, [-56., -47., 11.5, 18., 26., 30.], TEAL, 0.75, STRIPES),
            (Block, [-44., -33., 9.5, 16.5, 29.6, 30.], TEAL, 1., PANE),
            (Block, [-44.8, -32.2, 8.9, 9.6, 28.6, 30.], GREY, 1.1, PLAIN),
            (Tube, [-54., -52., 7.3, 10., 26., 28.], ROSE, 1., PLAIN),
            (Tube, [-51.5, -50., 7.3, 9., 26., 27.5], GOLD, 1., PLAIN),
            (Tube, [-49.5, -48., 7.3, 9.6, 26., 27.5], GREY, 1.1, PLAIN),
            (Ball, [-46.5, -43.5, 7., 9.6, 25., 28.], ROSE, 0.8, PLAIN),
            // The fridge, with notes on it.
            (Block, [-27.5, -21., 0., 14.5, 22., 30.], GREY, 1.05, PLAIN),
            (Block, [-27.5, -21., 9., 9.3, 21.8, 30.], GREY, 0.4, PLAIN),
            (Block, [-26.6, -25., 10.5, 12., 21.7, 22.], GOLD, 1.1, PLAIN),
            (Block, [-24.5, -23., 11.2, 12.8, 21.7, 22.], ROSE, 1.1, PLAIN),
            (Block, [-26., -24.6, 5.4, 7., 21.7, 22.], TEAL, 1.1, PLAIN),
            // The stove, a pot and a pan.
            (Block, [-36., -26., 0., 6., 8., 17.], GREY, 0.7, PLAIN),
            (Block, [-36.3, -25.7, 6., 6.6, 7.7, 17.3], GREY, 1.1, PLAIN),
            (Block, [-34., -28., 1.4, 4.4, 7.8, 8.], GOLD, 1., OVEN),
            (Tube, [-35.4, -30.8, 6.6, 9.8, 10., 14.6], ROSE, 1., PLAIN),
            (Tube, [-29.8, -26.6, 6.6, 7.4, 11., 14.2], WARM, 0.7, PLAIN),
            // A small round table with a loaf and a cup.
            (Tube, [-55., -48.6, 4.6, 5.2, 5., 11.4], WARM, 1.1, PLAIN),
            (Tube, [-52.4, -51.2, 0., 4.6, 7.6, 8.8], WARM, 0.7, PLAIN),
            (Ball, [-54.2, -51.4, 5., 6.8, 7., 9.], GOLD, 1., PLAIN),
            (Tube, [-50.8, -49.6, 5.2, 6.6, 7., 8.2], GREY, 1.2, PLAIN),
            (Block, [-46.5, -39.5, 0., 6., 11., 15.], GREY, 0., GHOST),
        ],
    },
    Room {
        low: [-18.5, 24., 0.], high: [24., 43., DEEP],
        lamp: ([-16., 11.5, 17.], 13.), other: ([13., 3., 22.], 14.),
        wall: (ROSE, 0.6, STRIPES), floor: (WARM, 0.85, BOARDS), tint: WARM,
        things: &[
            // The fireplace, with a clock and two candles over it.
            (Block, [4., 8.4, 0., 10.5, 24., 30.], WARM, 0.85, BRICKS),
            (Block, [17.6, 22., 0., 10.5, 24., 30.], WARM, 0.85, BRICKS),
            (Block, [4., 22., 7.6, 19., 24.8, 30.], WARM, 0.85, BRICKS),
            (Block, [3., 23., 10.2, 11.2, 22.8, 30.], GREY, 1., PLAIN),
            (Block, [3.6, 22.4, 0., 0.7, 21., 24.], GREY, 0.7, PLAIN),
            (Tube, [9.4, 16.6, 0.5, 1.7, 26., 28.], WARM, 0.4, PLAIN),
            (Tube, [5.4, 6.2, 11.2, 13.4, 23.4, 24.2], GREY, 1.2, PLAIN),
            (Tube, [19.8, 20.6, 11.2, 12.8, 23.4, 24.2], GREY, 1.2, PLAIN),
            (Block, [10.4, 15.6, 11.2, 15.6, 23.4, 24.8], GOLD, 0.9, PLAIN),
            (Ball, [11.4, 14.6, 12., 15., 23., 24.], GREY, 1.3, PLAIN),
            // Books, and a picture of the sea.
            (Block, [-18.5, -8., 0., 15.5, 26., 30.], WARM, 0.9, BOOKS),
            (Block, [-5.4, 1.4, 7., 13.4, 29.4, 30.], GOLD, 0.9, PLAIN),
            (Block, [-4.6, 0.6, 7.8, 12.6, 29.2, 29.4], BLUE, 0.9, PLAIN),
            (Ball, [-3.6, -0.6, 8.8, 10.6, 28.9, 29.3], BLUE, 1.5, PLAIN),
            // The rug, the armchair and its lamp, a stool with tea, and wood for the fire.
            (Tube, [-13., 15., 0., 0.25, 4., 21.], ROSE, 1., RUG),
            (Block, [-13., -2.6, 0., 2.8, 11., 20.], TEAL, 0.95, PLAIN),
            (Block, [-13., -2.6, 2.8, 9.5, 17.8, 20.], TEAL, 0.95, PLAIN),
            (Block, [-13.6, -11.8, 0., 5., 10.6, 19.], TEAL, 1.05, PLAIN),
            (Block, [-3.8, -2., 0., 5., 10.6, 19.], TEAL, 1.05, PLAIN),
            (Tube, [-16.2, -15.8, 0., 11., 16.8, 17.2], GOLD, 0.6, PLAIN),
            (Tube, [-18., -14., 10.5, 13.6, 15., 19.], GOLD, 1., GLOWS),
            (Tube, [0.2, 3.4, 2.6, 3.2, 10.4, 13.6], WARM, 1.2, PLAIN),
            (Tube, [1.5, 2.1, 0., 2.6, 11.7, 12.3], WARM, 0.8, PLAIN),
            (Tube, [1.2, 2.4, 3.2, 4.5, 11.4, 12.6], GREY, 1.2, PLAIN),
            (Tube, [20., 23.6, 0., 4., 17., 20.6], WARM, 0.8, PLAIN),
            // DeepSeek's line to the rest of the house.
            (Tube, [2.3, 3.3, 0., 19., 28.2, 29.2], GOLD, 1., PIPE),
        ],
    },
    Room {
        low: [25.5, 24., 0.], high: [56., 43., DEEP],
        lamp: ([41., 15., 14.], 14.), other: ([41., 13., 27.], 12.),
        wall: (GREEN, 0.6, PLAIN), floor: (WARM, 0.7, TILES), tint: TEAL,
        things: &[
            (Block, [27., 54.5, 5., 18., 29.5, 30.], TEAL, 1., PANE),
            (Tube, [40.9, 41.1, 16.4, 19., 13.9, 14.1], GREY, 0.5, PLAIN),
            (Ball, [39.4, 42.6, 13.8, 17., 12.4, 15.6], GOLD, 1., GLOWS),
            // Beds and shelves.
            (Block, [25.5, 56., 0., 3.6, 24., 29.5], WARM, 0.95, BOARDS),
            (Block, [50., 56., 0., 3.6, 4., 24.], WARM, 0.95, BOARDS),
            (Block, [25.5, 29., 8., 8.6, 8., 24.], WARM, 1., PLAIN),
            (Ball, [26., 31.5, 3., 9., 24.5, 29.], GREEN, 0.95, LEAVES),
            (Ball, [31., 35., 3., 7., 25., 29.], ROSE, 1., LEAVES),
            (Tube, [37.2, 37.8, 3., 9., 26.5, 27.1], GREEN, 0.7, PLAIN),
            (Ball, [34.8, 40.2, 7.6, 12.6, 24.4, 29.2], GREEN, 1.05, LEAVES),
            (Ball, [40.6, 44.8, 3., 6.4, 25., 29.], GOLD, 1., LEAVES),
            (Tube, [47., 47.6, 3., 11., 26.5, 27.1], GREEN, 0.7, PLAIN),
            (Ball, [43.6, 51., 9., 15., 24., 29.4], GREEN, 0.95, LEAVES),
            (Ball, [51., 56., 3., 9.5, 18., 24.], GREEN, 1.05, LEAVES),
            (Ball, [51., 55.4, 3., 7., 12.5, 17.], VIOLET, 1.05, LEAVES),
            (Ball, [50.6, 55.8, 3., 8.4, 6., 11.5], GREEN, 0.95, LEAVES),
            (Tube, [26.2, 28.4, 8.6, 10.4, 10., 12.2], CLAY - 2, 1., PLAIN),
            (Ball, [25.6, 29.2, 10., 13., 9.2, 13.], TEAL, 1.1, LEAVES),
            (Tube, [26.2, 28.4, 8.6, 10.4, 17., 19.2], CLAY - 2, 1., PLAIN),
            (Ball, [25.8, 29., 10., 12.4, 16.4, 20.], ROSE, 1.1, LEAVES),
            // Hanging from the ceiling.
            (Tube, [33., 35.6, 13.6, 15.6, 7., 9.6], WARM, 1., PLAIN),
            (Ball, [31.8, 36.8, 9.6, 15., 6., 10.8], GREEN, 1.1, LEAVES),
            (Tube, [48., 50.4, 14., 16., 9., 11.4], WARM, 1., PLAIN),
            (Ball, [46.8, 51.6, 10.6, 15.6, 8., 12.4], GREEN, 1.05, LEAVES),
        ],
    },
    Room {
        low: [-56., 45., 0.], high: [-21., 64., DEEP],
        lamp: ([-33., 7.8, 15.], 12.), other: ([-38., 11., 25.], 12.),
        wall: (VIOLET, 0.75, STRIPES), floor: (WARM, 0.75, BOARDS), tint: VIOLET,
        things: &[
            // The bed.
            (Block, [-55.6, -54.4, 0., 9., 5., 19.], WARM, 1., PLAIN),
            (Block, [-37.4, -36.2, 0., 5.4, 5., 19.], WARM, 1., PLAIN),
            (Block, [-55., -37., 1., 3.8, 5.6, 18.4], WARM, 0.8, PLAIN),
            (Block, [-54.4, -37.4, 3.8, 5.2, 5.4, 18.6], ROSE, 1., RUG),
            (Ball, [-54.4, -49.6, 4.4, 8., 8., 18.], GREY, 1.1, PLAIN),
            // Its lamp, on a small table with a glass.
            (Block, [-35., -30.6, 0., 4.6, 13., 17.], WARM, 1., PLAIN),
            (Tube, [-33.2, -32.6, 4.6, 6.6, 14.8, 15.4], GOLD, 0.8, PLAIN),
            (Tube, [-34.6, -31.2, 6.4, 9.2, 13.4, 16.8], GOLD, 1., GLOWS),
            // The window, its curtains, and a chest of drawers.
            (Block, [-44., -32., 8., 16.5, 29.6, 30.], TEAL, 1., PANE),
            (Block, [-46.6, -43.6, 6., 17.6, 28.6, 29.6], ROSE, 0.9, STRIPES),
            (Block, [-32.4, -29.4, 6., 17.6, 28.6, 29.6], ROSE, 0.9, STRIPES),
            (Block, [-28., -21., 0., 8., 20., 29.], WARM, 1., DRAWERS),
            (Tube, [-26., -24.6, 8., 10.4, 24., 25.4], TEAL, 1., PLAIN),
            (Ball, [-27., -23.6, 10., 13., 23., 26.4], ROSE, 1., LEAVES),
            (Block, [-55.9, -55.6, 11., 16., 20., 27.], GOLD, 0.9, PLAIN),
            // Slippers, one for each foot.
            (Block, [-32., -30.8, 0., 0.9, 5., 7.2], ROSE, 1.1, PLAIN),
            (Block, [-30.2, -29., 0., 0.9, 5., 7.2], ROSE, 1.1, PLAIN),
            (Block, [-28.4, -27.2, 0., 0.9, 5., 7.2], ROSE, 1.1, PLAIN),
            (Block, [-26.6, -25.4, 0., 0.9, 5.6, 7.8], ROSE, 1.1, PLAIN),
        ],
    },
    Room {
        low: [-19.5, 45., 0.], high: [20., 64., DEEP],
        lamp: ([15.5, 14.5, 10.], 15.), other: ([-1., 11., 23.], 15.),
        wall: (GREY, 0.8, PLAIN), floor: (WARM, 0.75, BOARDS), tint: TEAL,
        things: &[
            (Tube, [15.4, 15.6, 15.4, 19., 9.9, 10.1], GREY, 0.5, PLAIN),
            (Ball, [13.8, 17.2, 13., 16., 8.3, 11.7], GOLD, 1., GLOWS),
            // The large screen on the wall.
            (Block, [-14., 11., 6.4, 17.4, 29., 30.], GREY, 0.4, PLAIN),
            (Block, [-13.4, 10.4, 7., 16.8, 28.8, 29.], TEAL, 1., SCREEN),
            // Racks of servers.
            (Block, [13.2, 20., 0., 15., 21., 30.], GREY, 0.5, PLAIN),
            (Block, [13.8, 19.4, 1., 14.4, 20.8, 21.], TEAL, 1., LEDS),
            // The desk, with cups, paper and a laptop.
            (Block, [-9.5, 10.5, 4.6, 5.2, 7.5, 14.], WARM, 1.15, PLAIN),
            (Block, [-9.2, -8.4, 0., 4.6, 8., 13.6], WARM, 0.8, PLAIN),
            (Block, [9.4, 10.2, 0., 4.6, 8., 13.6], WARM, 0.8, PLAIN),
            (Block, [3., 7.8, 5.2, 5.5, 9., 12.6], GREY, 0.9, PLAIN),
            (Block, [3., 7.8, 5.5, 8.6, 8.7, 9.], GREY, 0.8, PLAIN),
            (Ball, [4.9, 5.9, 6.6, 7.6, 8.5, 8.7], PEACH - 2, 1.5, PLAIN),
            (Tube, [-8.6, -7.4, 5.2, 6.8, 8.6, 9.8], ROSE, 1.1, PLAIN),
            (Tube, [-8.8, -7.6, 5.2, 6.8, 11., 12.2], TEAL, 1.1, PLAIN),
            (Tube, [8.6, 9.8, 5.2, 6.8, 11.4, 12.6], GOLD, 1.1, PLAIN),
            // Shelves, a plant that nobody waters, and boxes.
            (Block, [-19.5, -16., 0., 13., 15., 28.], WARM, 0.9, BOOKS),
            (Tube, [-15.4, -12.6, 0., 2.6, 22., 24.8], WARM, 1., PLAIN),
            (Ball, [-16., -12., 2.4, 6.4, 21.4, 25.4], GREEN, 0.7, LEAVES),
            (Block, [14., 18.6, 0., 3.4, 8., 13.], GOLD, 0.8, PLAIN),
            (Block, [14.8, 18., 3.4, 6., 8.8, 12.4], GOLD, 0.9, PLAIN),
            // The end of the whale's line.
            (Tube, [11.8, 12.8, 0., 10., 27., 28.], GOLD, 1., PIPE),
            (Ball, [10.9, 13.7, 9.2, 12., 25.4, 28.4], GOLD, 1.1, PIPE),
        ],
    },
    Room {
        low: [21.5, 45., 0.], high: [56., 64., DEEP],
        lamp: ([38., 15.5, 12.], 14.), other: ([36., 12., 26.], 11.),
        wall: (TEAL, 0.75, TILES), floor: (GREY, 0.9, TILES), tint: TEAL,
        things: &[
            (Ball, [36.2, 39.8, 15.4, 19., 10.2, 13.8], GOLD, 1., GLOWS),
            // The bath.
            (Block, [29., 50., 0.8, 6.4, 9., 10.], GREY, 1.15, PLAIN),
            (Block, [29., 50., 0.8, 6.4, 19., 20.], GREY, 1.15, PLAIN),
            (Block, [29., 30., 0.8, 6.4, 9., 20.], GREY, 1.15, PLAIN),
            (Block, [49., 50., 0.8, 6.4, 9., 20.], GREY, 1.15, PLAIN),
            (Block, [30., 49., 0.8, 5.5, 10., 19.], BLUE, 1., SURFACE),
            (Tube, [30.6, 32., 0., 1., 10., 11.4], GOLD, 1., PLAIN),
            (Tube, [47., 48.4, 0., 1., 10., 11.4], GOLD, 1., PLAIN),
            (Tube, [51.4, 52., 0., 14., 14., 14.6], GOLD, 0.9, PLAIN),
            (Block, [47., 52., 13.4, 14., 14., 14.6], GOLD, 0.9, PLAIN),
            // A window, a basin and its mirror, and a towel.
            (Block, [32., 42., 9.5, 16., 29.6, 30.], TEAL, 1., PANE),
            (Tube, [22.4, 27.6, 5.6, 7.6, 22., 28.], GREY, 1.15, PLAIN),
            (Tube, [24.2, 25.8, 0., 5.6, 24., 26.], GREY, 1., PLAIN),
            (Block, [22.6, 27.8, 9.6, 16., 29.4, 30.], TEAL, 1.3, PLAIN),
            (Block, [55.4, 56., 5., 11., 17., 24.], ROSE, 1., STRIPES),
            (Block, [30., 46., 0., 0.4, 2.5, 7.5], BLUE, 1.2, PLAIN),
        ],
    },
    Room {
        low: [-56., EAVES, 0.], high: [56., RIDGE, DEEP],
        lamp: ([0., 11., 7.], 20.), other: ([0., 11., 7.], 9.),
        wall: (WARM, 0.3, BOARDS), floor: (WARM, 0.8, BOARDS), tint: WARM,
        things: &[
            // Beams.
            (Block, [-36., 36., 7.6, 8.5, 21., 22.], WARM, 0.8, PLAIN),
            (Block, [-26.5, -25.5, 0., 13., 21., 22.], WARM, 0.8, PLAIN),
            (Block, [25.5, 26.5, 0., 13., 21., 22.], WARM, 0.8, PLAIN),
            // What is kept up here: boxes, an old computer, a trunk, a globe.
            (Block, [-22., -15., 0., 5., 15., 21.], GOLD, 0.85, PLAIN),
            (Block, [-22.2, -14.8, 2.4, 2.9, 14.8, 21.2], GOLD, 0.5, PLAIN),
            (Block, [-20.8, -16., 5., 8.6, 15.6, 20.], GOLD, 0.95, PLAIN),
            (Block, [-35., -28., 0., 4.2, 14., 20.], WARM, 1., PLAIN),
            (Block, [-34., -29., 4.2, 7.6, 15., 19.], GOLD, 0.8, PLAIN),
            (Block, [24., 31., 0., 1.4, 9., 16.], GREY, 0.9, PLAIN),
            (Block, [24.6, 30.4, 1.4, 6.6, 9.6, 15.], GREY, 1., PLAIN),
            (Block, [25.2, 29.8, 2.2, 5.9, 9.4, 9.6], TEAL, 1., LEDS),
            (Block, [33.5, 41., 0., 3.2, 12., 18.], ROSE, 0.9, DRAWERS),
            (Tube, [18., 19., 0., 2.4, 21., 22.], GOLD, 0.8, PLAIN),
            (Ball, [16., 21., 2., 7., 19., 24.], BLUE, 1.3, LEAVES),
            (Block, [7.4, 15.4, 0., 2.6, 10., 15.], WARM, 1.1, DRAWERS),
            // The bucket under the leak.
            (Tube, [-12.4, -8.6, 0., 3.2, 6., 9.8], GREY, 1.1, PLAIN),
        ],
    },
    Room {
        low: [-56., 2., 0.], high: [56., 22., DEEP],
        lamp: ([-44., 17.5, 9.], 13.), other: ([14., 16., 16.], 36.),
        wall: (BLUE, 0.8, BRICKS), floor: (BLUE, 1., PLAIN), tint: BLUE,
        things: &[
            // A landing with stairs up, a lamp, and a ring to hold on to.
            (Block, [-56., -35., 0., 16.2, 4., 20.], WARM, 0.8, BOARDS),
            (Block, [-56., -53., 16.2, 20., 4., 9.], WARM, 0.8, PLAIN),
            (Block, [-53., -50.6, 16.2, 18.4, 4., 9.], WARM, 0.9, PLAIN),
            (Block, [-50.6, -48.2, 16.2, 17.2, 4., 9.], WARM, 1., PLAIN),
            (Tube, [-44.1, -43.9, 18.4, 20., 8.9, 9.1], GREY, 0.5, PLAIN),
            (Ball, [-45.2, -42.8, 16.9, 18.8, 7.8, 10.2], GOLD, 1., GLOWS),
            (Tube, [-39., -37., 16.2, 18., 6., 8.], WARM, 1.1, PLAIN),
            // On the bottom: rocks, a chest, an old rack that still runs, and weeds.
            (Ball, [-34., -20., -3., 3.4, 12., 24.], BLUE, 0.9, PLAIN),
            (Ball, [44., 58., -3., 6., 16., 30.], BLUE, 0.9, PLAIN),
            (Ball, [20., 28., -2., 2., 4., 11.], BLUE, 0.9, PLAIN),
            (Block, [-13., -6.4, 0., 8.6, 22., 28.], BLUE, 0.7, PLAIN),
            (Block, [-12.4, -7., 0.8, 8., 21.8, 22.], TEAL, 1., LEDS),
            (Block, [34., 40., 0., 2.6, 6., 10.], GOLD, 0.8, DRAWERS),
            (Ball, [34.4, 39.6, 1.6, 4., 6.4, 9.6], GOLD, 1.2, PLAIN),
            (Tube, [2.3, 3.3, 9., 20., 28.2, 29.2], GOLD, 1., PIPE),
            (Ball, [0.8, 4.8, 6.4, 10., 26.4, 29.6], GOLD, 1.1, PIPE),
        ],
    },
    Room {
        low: [-400., GROUND, 0.], high: [400., 400., 400.],
        lamp: ([-71., 21., 13.], 21.), other: ([0., 20., -6.], 60.),
        wall: (GREY, 1., PLAIN), floor: (GREEN, 0.7, PLAIN), tint: GREEN,
        things: &[
            (Tube, [-71.5, -70.5, 0., 21., 12.5, 13.5], GREY, 0.7, PLAIN),
            (Tube, [-72.6, -69.4, 0., 1.4, 11.4, 14.6], GREY, 0.7, PLAIN),
            (Ball, [-73., -69., 19.6, 23.4, 11., 15.], GOLD, 1., GLOWS),
            (Block, [-73.4, -68.6, 23.2, 24., 10.6, 15.4], GREY, 0.8, PLAIN),
            // Trees, near and far.
            (Tube, [-96., -92.6, 0., 24., 34., 37.4], WARM, 0.7, PLAIN),
            (Ball, [-112., -78., 15., 41., 20., 50.], GREEN, 0.8, LEAVES),
            (Ball, [-102., -82., 31., 51., 26., 46.], GREEN, 0.9, LEAVES),
            (Tube, [86., 88.4, 0., 18., 30., 32.4], WARM, 0.7, PLAIN),
            (Ball, [74., 101., 10., 32., 20., 43.], GREEN, 0.8, LEAVES),
            (Ball, [79., 95., 24., 42., 24., 39.], GREEN, 0.9, LEAVES),
            (Ball, [96., 134., 0., 38., 70., 100.], GREEN, 0.6, LEAVES),
            (Ball, [-170., -126., 0., 44., 80., 110.], GREEN, 0.6, LEAVES),
            // A post box, a stone wall, and a bench in the rain.
            (Tube, [63.6, 64.4, 0., 6., 6., 6.8], WARM, 0.8, PLAIN),
            (Block, [62.2, 65.8, 5.6, 8.4, 4.4, 8.6], ROSE, 1., PLAIN),
            (Block, [-400., -58., 0., 4.4, 52., 54.], GREY, 0.7, BRICKS),
            (Block, [58., 400., 0., 4.4, 52., 54.], GREY, 0.7, BRICKS),
            (Block, [70., 82., 3., 3.7, 14., 18.], WARM, 1., PLAIN),
            (Block, [70., 82., 5., 8., 17.6, 18.2], WARM, 1., PLAIN),
            (Block, [71., 71.8, 0., 3., 14.4, 17.6], WARM, 0.7, PLAIN),
            (Block, [80.2, 81., 0., 3., 14.4, 17.6], WARM, 0.7, PLAIN),
            (Block, [30., 37., 40., 69., 10., 17.], WARM, 0.8, BRICKS),
        ],
    },
];
const DRAWERS: u8 = 9;

/// Who speaks. The whale also thinks aloud.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Who {
    Cook,
    Reader,
    Gardener,
    Sleeper,
    Debugger,
    Keeper,
    Whale,
    Thought,
}
use Who::{Cook, Debugger, Gardener, Keeper, Reader, Sleeper, Thought, Whale};

type Line = (Who, &'static str);

/// Short scenes, one after another. In those marked, a small whale has come up through the pipes and is in the bath.
const SCENES: [(bool, &[Line]); 18] = [
    (false, &[(Cook, "Soup of the day: yesterday's soup.")]),
    (false, &[(Thought, "the bug is on line 42."), (Thought, "wait. let me count again."), (Whale, "Line 41."), (Debugger, "Thank you, cellar.")]),
    (false, &[(Keeper, "We keep old context up here. And the sun.")]),
    (false, &[(Reader, "Rain outside, fire inside. Correct order.")]),
    (true, &[(Gardener, "Why is it raining in here?"), (Thought, "the small one is gone."), (Whale, "It's in your bath. It's distilled.")]),
    (false, &[(Sleeper, "zzz... looks good to me... zzz")]),
    (false, &[(Thought, "I smell soup."), (Thought, "wait. can I smell?"), (Whale, "Is it soup?"), (Cook, "It's always soup.")]),
    (false, &[(Debugger, "One test left. It's been one test since noon.")]),
    (false, &[(Keeper, "The roof leaks. One token at a time.")]),
    (false, &[(Whale, "Who left the light on?"), (Debugger, "Me. On Tuesday.")]),
    (false, &[(Gardener, "I talk to them. They never ask for a summary.")]),
    (false, &[(Thought, "there are seven of them upstairs."), (Thought, "no. six."), (Whale, "Good night, six crabs."), (Sleeper, "zzz... not a crab... zzz")]),
    (false, &[(Reader, "Chapter three. The crab did it. Hmm.")]),
    (false, &[(Cook, "I declined the cookies. Then I ate them.")]),
    (true, &[(Thought, "should I go upstairs?"), (Thought, "I have no legs. therefore: the pipes."), (Whale, "I sent the small one."), (Debugger, "It's in the bath again.")]),
    (false, &[(Sleeper, "zzz... five more tokens... zzz")]),
    (false, &[(Debugger, "It works on my floor.")]),
    (false, &[(Reader, "Is it deep, down there?"), (Thought, "how deep is deep?"), (Whale, "It's in the name.")]),
];
const LINE: f32 = 4.8;
const PAUSE: f32 = 9.;

/// What is on the large screen, a line every few seconds.
const TERMINAL: [&str; 15] = [
    "> make the last test pass", "", "* Pondering...", "  Read house.rs", "  Read house.rs again", "  Edit house.rs  +1 -1", "  cargo test",
    "  6 passed, 1 failed", "", "* Noodling...", "  ask cellar  \"which line?\"", "  Edit house.rs  +0 -1", "  cargo test", "  7 passed. oh.", "",
];

/// What the ray of a cell met, and how much of each light is there.
#[derive(Clone, Copy)]
struct Spot {
    /// How far behind the cut it is.
    far: f32,
    base: f32,
    lamp: f32,
    other: f32,
    own: f32,
    hue: u16,
    room: u8,
    skin: u8,
}

const NOTHING: Spot = Spot { far: f32::MAX, base: 0., lamp: 0., other: 0., own: 0., hue: 0, room: OUTSIDE as u8, skin: PLAIN };

/// The cells in which each thing of a room can be seen: columns and rows, from and to.
type Frames = Vec<[usize; 4]>;
/// A piece of a surface, and how much of the two lights gets there.
type Piece = (u64, f32, f32);

/// Somebody, at its feet, and where it looks: 0 is towards us.
struct Walker {
    at: V,
    yaw: f32,
    room: usize,
    parts: Vec<Thing>,
}

pub struct Art {
    pub cw: i32,
    pub ch: i32,
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<u16>,
    spots: Vec<Spot>,
    /// Pieces of surfaces, and how much of the two lights gets there.
    shadows: Vec<Piece>,
    /// How far away what is drawn in each cell is.
    far: Vec<f32>,
    /// Cells for a length of one at the cut, and the cell of x and y 0.
    scale: f32,
    zero: (f32, f32),
    eye: (f32, f32),
    /// How much of its lamp and of its other light each room has now.
    lamps: [(f32, f32); 9],
    /// How light it is outside.
    day: f32,
    clock: f64,
    tick: i64,
}

fn turn(p: V, a: f32) -> V {
    let (sin, cos) = a.sin_cos();
    [p[0] * cos + p[2] * sin, p[1], p[2] * cos - p[0] * sin]
}

/// Where a ray goes into a thing, and the way out of its surface there.
fn enter(shape: Shape, b: &[f32; 6], o: V, d: V) -> Option<(f32, V)> {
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
    if shape == Block {
        return (near > 0.).then_some((near, normal));
    }
    let half: V = std::array::from_fn(|k| (b[2 * k + 1] - b[2 * k]) / 2.);
    let (mut p, mut v): (V, V) = (std::array::from_fn(|k| (o[k] - b[2 * k] - half[k]) / half[k]), std::array::from_fn(|k| d[k] / half[k]));
    if shape == Tube {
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
fn meet<'a>(things: impl Iterator<Item = &'a Thing>, o: V, d: V) -> Option<(f32, V, &'a Thing)> {
    let mut best: Option<(f32, V, &Thing)> = None;
    for thing in things {
        if let Some((t, normal)) = enter(thing.0, &thing.1, o, d) && best.as_ref().is_none_or(|b| t < b.0) {
            best = Some((t, normal, thing));
        }
    }
    best
}

/// What is painted on a surface: its hue, and how light it is there.
fn paint(skin: u8, hue: u16, tone: f32, p: V, n: V) -> (u16, f32) {
    // Across and along the surface.
    let (a, b) = if n[1].abs() > 0.7 { (p[0], p[2]) } else if n[0].abs() > 0.7 { (p[2], p[1]) } else { (p[0], p[1]) };
    let line = |v: f32, every: f32, thick: f32| v.rem_euclid(every) < thick;
    match skin {
        BOARDS => (hue, tone * if line(b, 3.2, 0.5) { 0.62 } else { 0.9 + 0.2 * hash((b / 3.2).floor() as i64, ((a + (b / 3.2).floor() * 7.) / 13.).floor() as i64) }),
        TILES => (hue, tone * if ((a / 4.).floor() + (b / 4.).floor()).rem_euclid(2.) < 1. { 0.72 } else { 1. }),
        STRIPES => (hue, tone * if line(a, 4., 0.9) { 0.72 } else { 1. }),
        BRICKS => {
            let row = (b / 2.2).floor();
            (hue, tone * if line(b, 2.2, 0.45) { 0.6 } else { 0.8 + 0.35 * hash(row as i64, ((a + row.rem_euclid(2.) * 2.5) / 5.).floor() as i64) })
        }
        BOOKS => {
            let (shelf, place) = ((b / 3.9).floor(), (a / 0.95).floor());
            let own = hash(place as i64, shelf as i64);
            if line(b, 3.9, 0.7) || n[1] > 0.7 { (hue, tone) } else if b.rem_euclid(3.9) > 2.6 + own * 1.4 { (hue, 0.25) } else { ([ROSE, TEAL, GOLD, VIOLET, GREY, WARM][(own * 6.) as usize], 0.75 + 0.4 * hash(place as i64, 77)) }
        }
        LEAVES => (hue, tone * (0.5 + 0.95 * noise(a * 1.1 + p[2] * 0.4, b * 1.1))),
        RUG => {
            let ring = (p[0].rem_euclid(6.) - 3.).abs() + (p[2].rem_euclid(6.) - 3.).abs();
            if ring < 1.6 { (GOLD, tone) } else { (hue, tone * if ring < 2.6 { 0.7 } else { 1. }) }
        }
        DRAWERS => (hue, tone * if line(b, 2.6, 0.4) { 0.55 } else { 1. }),
        _ => (hue, tone),
    }
}

fn hit(far: f32, normal: V, t: &Thing) -> (f32, V, u16, f32, u8) {
    (far, normal, t.2, t.3, t.4)
}

/// What a place under the grass beside the cellar looks like. It's cut too.
fn soil(x: f32, y: f32) -> (u16, f32) {
    let down = GROUND - y;
    let layer = down + 3. * noise(x / 14., 3.);
    let stone = noise(x / 3.1 + 40., y / 2.3);
    if down < 1.1 { (GREEN, 0.22) } else if stone > 0.8 { (GREY, 0.15) } else { (WARM, (0.13 - 0.002 * down) * if layer.rem_euclid(7.) < 1.2 { 0.55 } else { 0.8 + 0.4 * noise(x * 0.9, y * 1.1) }) }
}

impl Art {
    pub fn new(width: i32, height: i32, bar: i32, seed: u64) -> Self {
        let (cw, ch, cols, rows) = art::fine_grid(width, height, LINES, 10);
        let mut rng = Rng(seed | 1);
        let floor = ((height - bar) / ch) as f32;
        let mut art = Self {
            cw,
            ch,
            cols,
            rows,
            cells: vec![cell(b' ', 0); cols * rows],
            spots: vec![NOTHING; cols * rows],
            shadows: vec![(0, 0., 0.); 1 << PIECES],
            far: vec![f32::MAX; cols * rows],
            scale: (floor * 2. / (RIDGE + 4.)).min(cols as f32 * 0.68 / (2. * WIDE)),
            zero: (cols as f32 * 0.52, floor),
            eye: PLACES[0],
            lamps: [(0., 0.); 9],
            day: 0.,
            clock: f64::from(rng.next()) * (STAY - 10.),
            tick: -1,
        };
        art.trace();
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
        let turn = self.clock / (STAY + GLIDE);
        let k = smooth(((turn.fract() * (STAY + GLIDE) - STAY) / GLIDE) as f32);
        let (a, b) = (PLACES[turn as usize % PLACES.len()], PLACES[(turn as usize + 1) % PLACES.len()]);
        let eye = (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k);
        // Nothing shifts by more than a few cells a second, so every other time is enough.
        if eye != self.eye && tick % 2 == 0 {
            self.eye = eye;
            self.trace();
        }
        self.switch();
        self.light();
        self.rain();
        for who in self.walkers() {
            self.stand(&who);
        }
        self.whale();
        self.star();
        self.fire();
        self.small();
        self.words();
    }

    /// The angle something turning at `speed` has reached. Kept small, so it stays exact for weeks.
    fn phase(&self, speed: f64) -> f32 {
        (self.clock * speed % std::f64::consts::TAU) as f32
    }

    /// The cell where a place is seen.
    fn seen(&self, p: V) -> (f32, f32) {
        let k = AWAY / (AWAY + p[2]);
        let (x, y) = (self.eye.0 + (p[0] - self.eye.0) * k, self.eye.1 + (p[1] - self.eye.1) * k);
        (self.zero.0 + x * self.scale, self.zero.1 - y * self.scale * 0.5)
    }

    /// The ray of a cell: where it goes through the cut, and its way. Its length ahead is one, so it has gone as far as z.
    fn ray(&self, col: usize, row: usize) -> (V, V) {
        let (x, y) = ((col as f32 + 0.5 - self.zero.0) / self.scale, (self.zero.1 - row as f32 - 0.5) * 2. / self.scale);
        ([x, y, 0.], [(x - self.eye.0) / AWAY, (y - self.eye.1) / AWAY, 1.])
    }

    /// The cells in which a box can be seen: columns and rows, from and to.
    fn frame(&self, b: &[f32; 6], at: V, yaw: f32) -> [usize; 4] {
        let mut f = [f32::MAX, f32::MIN, f32::MAX, f32::MIN];
        for i in 0..8 {
            let p = turn([b[i & 1], b[2 + (i >> 1 & 1)], b[4 + (i >> 2)]], yaw);
            let (x, y) = self.seen(std::array::from_fn(|k| p[k] + at[k]));
            f = [f[0].min(x), f[1].max(x), f[2].min(y), f[3].max(y)];
        }
        let cell = |v: f32, most: usize| (v.max(0.) as usize).min(most);
        [cell(f[0], self.cols), cell(f[1] + 1., self.cols), cell(f[2], self.rows), cell(f[3] + 1., self.rows)]
    }

    /// Finds out what every cell shows from here.
    fn trace(&mut self) {
        let frames: Vec<Frames> = ROOMS.iter().map(|r| r.things.iter().map(|t| if t.4 == GHOST { [0; 4] } else { self.frame(&t.1, [0., r.low[1], 0.], 0.) }).collect()).collect();
        for row in 0..self.rows {
            for col in 0..self.cols {
                let i = row * self.cols + col;
                // The cut stays where it is.
                if self.spots[i].far == 0. {
                    continue;
                }
                let (o, d) = self.ray(col, row);
                let mut spot = look(o, d, (col, row), &frames, &mut self.shadows);
                spot.own = hash(col as i64, row as i64 + 900);
                self.spots[i] = spot;
            }
        }
        // What is right behind the edge of something is darker, so that things stand out.
        for i in self.cols..self.spots.len() {
            let least = [i - 1, i - self.cols, i + 1, i + self.cols].iter().filter_map(|&j| self.spots.get(j)).map(|s| if s.skin == GLOWS { 99. } else { s.far }).fold(99., f32::min);
            let s = &mut self.spots[i];
            if s.room != OUTSIDE as u8 && s.skin < GLOWS && s.far > least + 1.4 && least > 0. {
                (s.base, s.lamp, s.other) = (s.base * 0.45, s.lamp * 0.45, s.other * 0.45);
            }
        }
    }

    /// Which lamps are on now.
    fn switch(&mut self) {
        let t = (self.clock / DAY).fract() as f32;
        self.day = smooth((t - 0.8) / 0.12) + 1. - smooth((t - 0.1) / 0.16);
        // On from one time to another, over midnight too.
        let on = |from: f32, to: f32| {
            let k = (t - from).rem_euclid(1.);
            let long = (to - from).rem_euclid(1.);
            smooth(k * 400.) * smooth((long - k) * 400.)
        };
        let fire = 0.8 + 0.25 * noise(self.phase(0.7) * 9., 1.) + 0.12 * noise(self.phase(0.7) * 31., 5.);
        let sky = 0.1 + 0.2 * self.day;
        let splash = f32::from(u8::from(self.scene().0));
        self.lamps = [
            (on(0.78, 0.45), 0.5 * fire),
            (on(0.9, 0.52), fire),
            (on(0.82, 0.36), sky * 1.3),
            (on(0.04, 0.27), sky),
            (on(0.7, 0.62), 0.5 + 0.08 * noise(self.phase(0.5) * 9., 9.)),
            (on(0.84, 0.16).max(splash), sky),
            (0.92 + 0.08 * self.phase(0.9).sin(), 0.5),
            (0.9, 0.62 + 0.1 * self.day),
            (1., 0.05 + 0.12 * self.day),
        ];
    }

    /// Lights everything that stands still.
    fn light(&mut self) {
        let (sway, slow) = (self.phase(0.9), self.phase(0.55));
        for i in 0..self.cells.len() {
            let s = self.spots[i];
            self.far[i] = s.far;
            if s.hue == 0 {
                self.cells[i] = cell(b' ', 0);
                continue;
            }
            let (on, other) = self.lamps[usize::from(s.room)];
            let (lamp, glow) = (s.lamp * on, s.other * other);
            let k = s.base * if s.far == 0. { 0.8 } else { 0.75 + 0.35 * self.day } + lamp + glow;
            if s.skin < GLOWS {
                let hue = if glow > lamp && s.hue == ROOMS[usize::from(s.room)].wall.0 { ROOMS[usize::from(s.room)].tint } else { s.hue };
                self.cells[i] = tone(hue, k, s.own);
                continue;
            }
            let (row, col) = (i / self.cols, i % self.cols);
            let (o, d) = self.ray(col, row);
            let p = along(o, d, s.far);
            self.cells[i] = match s.skin {
                GLOWS => if on > 0.4 { cell(RAMP[7 + (s.own * 2.) as usize], if s.own > 0.3 { CREAM } else { GOLD + 4 }) } else { tone(s.hue, 0.25, s.own) },
                PANE => {
                    // Bars, and drops that run down.
                    let (a, b) = (p[0].rem_euclid(5.), (p[1] - 3.).rem_euclid(6.));
                    let run = hash(col as i64, (row as i64 * 2 - self.tick / 3).div_euclid(9));
                    if a < 0.5 || b < 0.7 { tone(GREY, 0.3 + lamp * 0.5, s.own) } else if run > 0.86 { cell(b'|', TEAL + 1 + u16::from(self.day > 0.5)) } else { tone(BLUE, 0.12 + 0.24 * self.day, s.own) }
                }
                SCREEN => self.screen(p),
                LEDS => {
                    let (a, b) = ((p[0] / 0.95).floor() as i64, (p[1] / 1.9).floor() as i64);
                    let (own, now) = (hash(a * 31 + b, 3), hash(a * 77 + b * 13, self.tick / 5 + a));
                    if own > 0.45 { tone(GREY, 0.22, s.own) } else if now > 0.35 { cell(b"=-o"[(own * 6.) as usize % 3], [TEAL + 3, TEAL + 2, GOLD + 3, CLAY, BLUE + 5][(own * 11.) as usize % 5]) } else { cell(b'.', TEAL + 1) }
                }
                OVEN => tone(GOLD, 0.35 + other * 0.8, s.own),
                WATER => {
                    // Light that dances on what is under water.
                    let wave = (p[0] * 0.42 + 1.7 * (p[2] * 0.31 + sway).sin() + 2. * slow.sin()).sin() * (p[2] * 0.5 - p[0] * 0.17 + 1.3 * (p[1] * 0.4 - sway).sin()).sin();
                    let web = (1. - wave.abs() * 2.6).max(0.);
                    tone(s.hue, k * (0.8 + 0.5 * web), s.own)
                }
                SURFACE => {
                    let wave = (p[0] * 0.9 + 1.6 * (p[2] * 0.8 + sway).sin() + slow).sin() * (p[2] * 1.4 - sway * 2.).sin();
                    let level = k * 0.8 + 0.28 * wave;
                    cell(b"..--~~=="[(level * 9.).clamp(0., 7.) as usize], BLUE + 2 + (level * 5.).clamp(0., 4.) as u16)
                }
                _ => {
                    // The line: what the whale says goes up as light.
                    let (_, line, t) = self.scene();
                    let up = 4. + t * 24.;
                    let bright = line.is_some_and(|l| l.0 == Whale) && (p[1] - up).abs() < 4.;
                    if bright { cell(b'#', BLUE + 5) } else { tone(s.hue, k, s.own) }
                }
            };
        }
        for (text, x, y) in [("{ }", -84., 13.), ("404", 78., 8.), ("@", -70., 6.), ("TODO", 96., 15.), ("//", -104., 7.), ("v0.1", 66., 4.)] {
            let (x, y) = self.seen([x, y, 0.]);
            put(&mut self.cells, self.cols, text.as_bytes(), x as i32, y as i32, GREY + 2);
        }
    }

    /// The large screen in the study.
    fn screen(&self, p: V) -> u16 {
        let k = AWAY / (AWAY + p[2]) * self.scale;
        let (x, y) = (((p[0] + 13.4) * k) as usize, ((61.8 - p[1]) * k * 0.5) as usize);
        let high = ((9.8 * k * 0.5) as usize).max(2) - 1;
        // It goes on and on: the last line is being written, those before it move up.
        let n = TERMINAL.len();
        let t = (self.clock / 2.6 % n as f64) as f32;
        if x == 0 || y >= high {
            return cell(b' ', TEAL);
        }
        let line = (t as usize + 8 * n + 1 + y - high.min(8 * n)) % n;
        let (text, typed) = (TERMINAL[line].as_bytes(), if y + 1 == high { (t.fract() * 60.) as usize } else { 99 });
        match text.get(x - 1) {
            Some(&c) if x - 1 < typed => cell(c, match (text.first(), line) { (Some(b'*'), _) => CLAY, (Some(b'>'), _) => CREAM, (_, 7) => ROSE + 3, (_, 13) => GREEN + 4, _ => TEAL + 3 }),
            _ => cell(b' ', TEAL),
        }
    }

    /// Draws one character at a distance, behind what is nearer.
    fn dot(&mut self, char: u8, (x, y): (f32, f32), far: f32, color: u16) {
        let (x, y) = (x.floor(), y.floor());
        if x >= 0. && y >= 0. && x < self.cols as f32 && y < self.rows as f32 {
            let i = y as usize * self.cols + x as usize;
            if self.far[i] > far {
                self.cells[i] = cell(char, color);
            }
        }
    }

    /// Rain, which falls behind the cut, so beside the house and over it, but not into it.
    fn rain(&mut self) {
        let heavy = 0.65 + 0.35 * self.phase(0.03).sin();
        for i in 0..(230. * heavy) as i64 {
            let near = hash(i, 1);
            let z = 1. + 70. * near * near;
            let t = self.clock * f64::from(1.05 + 0.5 * hash(i, 2)) + f64::from(hash(i, 3));
            let (k, go) = (t.fract() as f32, t as i64);
            let y = 125. - k * 101.;
            let x = -125. + 250. * hash(i, go) - 4. * k;
            let roof = RIDGE - SLOPE * x.abs() + 1.;
            if x.abs() < WIDE + 1.5 && z < DEEP && y < roof + 3. {
                if y > roof - 6. {
                    self.dot(b"'.,"[(i % 3) as usize], self.seen([x, roof + 0.8, 0.]), 0., GREY + 2);
                }
                continue;
            }
            // Close to the lamp it shines.
            let lit = glow((x + 71.).powi(2) + (y - 43.).powi(2) + (z - 13.).powi(2), 17.);
            let color = if lit > 0.3 { GOLD + 2 } else if z < 25. { GREY + 2 } else { GREY + 1 };
            if y < GROUND + 7. {
                self.dot(b'.', self.seen([x, GROUND + 0.4, z]), z, GREY + 2);
                continue;
            }
            let at = self.seen([x, y, z]);
            self.dot(b'|', at, z, color);
            if z < 25. {
                self.dot(b'|', (at.0, at.1 - 1.), z, color - 1);
            }
        }
    }

    /// Everybody in the house, and now and then the tail of a small whale in the bath.
    fn walkers(&self) -> Vec<Walker> {
        let speaks = self.scene().1.map(|l| l.0);
        // They turn a little, each at other times.
        let idle = |i: i64, every: f64| {
            let t = self.clock / every + i as f64 * 0.37;
            let way = |p: i64| hash(p, i) - 0.5;
            way(t as i64 - 1) + (way(t as i64) - way(t as i64 - 1)) * smooth(t.fract() as f32 * 6.)
        };
        let beat = |speed: f64| self.phase(speed).sin();
        let mut all = Vec::new();
        let mut add = |who: Who, room: usize, at: V, yaw: f32, arms: (f32, f32), step: Option<f32>, asleep: bool, more: &[Thing]| {
            let blink = asleep || (self.clock + who as i64 as f64 * 1.7) % 4.3 < 0.17;
            let mut parts = vec![
                (Block, [-3.5, 3.5, 1.1, 5.4, -1.9, 1.9], CLAY, 1., PLAIN),
                (Block, [-4.7, -3.5, 2.3 + arms.0, 3.5 + arms.0, -0.9, 0.9], CLAY, 1., PLAIN),
                (Block, [3.5, 4.7, 2.3 + arms.1, 3.5 + arms.1, -0.9, 0.9], CLAY, 1., PLAIN),
            ];
            for (i, x) in [-2.9, -1.5, 0.7, 2.1].into_iter().enumerate() {
                let up = step.map_or(0., |s| 0.5 * (s + i as f32 * FRAC_PI_2 * 2.).sin().max(0.));
                parts.push((Block, [x, x + 0.8, up, 1.2, -0.8, 0.8], CLAY, 1., PLAIN));
            }
            for x in [-2.5, 1.4] {
                let (low, high) = if blink { (3.7, 4.) } else { (3.2, 4.5) };
                parts.push((Block, [x, x + 1.1, low, high, -2.1, -1.8], 0, 0., PLAIN));
            }
            parts.extend_from_slice(more);
            for part in &mut parts {
                part.1 = part.1.map(|c| c * 1.15);
            }
            // Whoever speaks hops a little.
            let hop = if speaks == Some(who) && !asleep { 0.5 * self.phase(5.).sin().max(0.) } else { 0. };
            all.push(Walker { at: [at[0], at[1] + hop, at[2]], yaw, room, parts });
        };
        let stir = self.phase(2.2);
        add(Cook, KITCHEN, [-42., 24., 12.], -0.75 + 0.5 * idle(1, 11.), (0.2, 1. + 0.4 * stir.sin()), None, false, &[
            (Block, [-2.3, 2.3, 5.4, 6.6, -1.6, 1.6], GREY, 1.4, PLAIN),
            (Ball, [-3.1, 3.1, 6., 9., -2.3, 2.3], GREY, 1.5, PLAIN),
            (Block, [4.7, 5.1, 3.4 + 0.5 * stir.cos(), 7.4 + 0.4 * stir.sin(), -0.3, 0.3], WARM, 1.2, PLAIN),
        ]);
        add(Reader, LIVING, [-7.8, 27., 14.2], -0.3 + 0.3 * idle(2, 14.), (0.5, 0.5), None, false, &[
            (Block, [-2.2, 2.2, 0.9, 2.9 + 0.1 * beat(0.3), -3.6, -3.2], ROSE, 1.2, PLAIN),
            (Block, [-0.1, 0.1, 0.9, 3., -3.7, -3.1], GREY, 1.3, PLAIN),
        ]);
        // The gardener goes from one bed to another.
        let t = (self.clock % 34.) as f32;
        let k = smooth(t / 5.) - smooth((t - 17.) / 5.);
        let goes = t < 5. || (17. ..22.).contains(&t);
        let yaw = if goes { if t < 5. { -1.2 } else { 1.2 } } else if t < 17. { -0.8 } else { 0.7 };
        add(Gardener, GREENHOUSE, [37.5 + 7. * k, 24., 13. - 2. * k], yaw, (0.3, 0.9 + 0.2 * beat(1.5)), goes.then(|| self.phase(9.)), false, &[
            (Tube, [-4.6, 4.6, 5.5, 5.9, -2.2, 3.], GOLD, 1.1, PLAIN),
            (Ball, [-2.5, 2.5, 4.6, 8.2, -1.6, 2.2], GOLD, 1.2, PLAIN),
            (Tube, [4.6, 6.8, 2.2, 4.4, -1., 1.], TEAL, 1.2, PLAIN),
            (Block, [6.6, 8.6, 3.6, 4., -0.3, 0.3], TEAL, 1.2, PLAIN),
        ]);
        let breath = 0.22 * beat(1.3);
        add(Sleeper, BEDROOM, [-47., 47.6 + breath, 11.], 0.1, (-0.4, -0.4), None, true, &[
            (Block, [-2.9, 2.9, 5.4, 6.4, -1.7, 1.7], VIOLET, 1.4, PLAIN),
            (Block, [-1.2, 2.9, 6.4, 7.4, -1.2, 1.2], VIOLET, 1.3, PLAIN),
            (Block, [1.6, 4., 7.2, 8., -0.8, 0.8], VIOLET, 1.2, PLAIN),
            (Ball, [3.5, 5.1, 6.2, 7.8, -0.8, 0.8], GREY, 1.5, PLAIN),
            (Block, [-5.2, 7.6, 0., 2.9, -3.2, 2.4], ROSE, 1.05, RUG),
        ]);
        let typing = self.tick / 2 % 7 < 5;
        let tap = |i: i64| if typing && (self.tick + i) % 2 == 0 { 0.5 } else { 0. };
        add(Debugger, STUDY, [-2.6, 46.8, 17.], if idle(5, 13.) > 0.28 { 2.6 } else { -0.3 }, (tap(0), tap(1)), None, false, &[
            (Block, [-4.2, -3.5, 2.8, 5., -1.1, 1.1], GREY, 1.1, PLAIN),
            (Block, [3.5, 4.2, 2.8, 5., -1.1, 1.1], GREY, 1.1, PLAIN),
            (Block, [-4., 4., 5.4, 6., -0.6, 0.6], GREY, 1.1, PLAIN),
            (Tube, [-2.6, 2.6, -1.5, 0., -2.2, 2.2], TEAL, 0.9, PLAIN),
        ]);
        add(Keeper, ATTIC, [11.4, 68.6, 12.4], 0.35 + 0.5 * idle(6, 12.), (0.1, 0.1), None, false, &[
            (Block, [-3.7, 3.7, 1.1, 2.1, -2.1, 2.1], TEAL, 1.1, PLAIN),
            (Block, [1.6, 2.8, -0.6, 1.1, -2.3, -1.9], TEAL, 1., PLAIN),
        ]);
        let (splash, _, t) = self.scene();
        if splash {
            let all_of_it = SCENES[self.part().0].1.len() as f32 * LINE;
            let up = 8. * (smooth(t / 1.2) - smooth((t - all_of_it + 1.5) / 1.5)) - 8.;
            let wag = 0.5 * beat(2.1);
            all.push(Walker { at: [39., 50.5 + up, 14.5], yaw: 0.25 * beat(0.9), room: BATH, parts: vec![
                (Ball, [-1.4, 1.4, -7., 5.6, -1.1, 1.1], BLUE, 1., PLAIN),
                (Ball, [-5.2, 0.4, 4.2 + wag, 6.8 + wag, -0.9, 0.9], BLUE, 1.1, PLAIN),
                (Ball, [-0.4, 5.2, 4.2 - wag, 6.8 - wag, -0.9, 0.9], BLUE, 1.1, PLAIN),
            ] });
        }
        all
    }

    /// Draws somebody.
    fn stand(&mut self, who: &Walker) {
        let all = who.parts.iter().fold([f32::MAX, f32::MIN, f32::MAX, f32::MIN, f32::MAX, f32::MIN], |a, p| std::array::from_fn(|k| if k % 2 == 0 { a[k].min(p.1[k]) } else { a[k].max(p.1[k]) }));
        let [left, right, top, low] = self.frame(&all, who.at, who.yaw);
        let room = &ROOMS[who.room];
        let (on, other) = self.lamps[who.room];
        for row in top..low {
            for col in left..right {
                let i = row * self.cols + col;
                let (o, d) = self.ray(col, row);
                let from = turn(std::array::from_fn(|k| o[k] - who.at[k]), -who.yaw);
                let Some((far, normal, part)) = meet(who.parts.iter(), from, turn(d, -who.yaw)) else { continue };
                // It is under water below the edge of the bath.
                if far >= self.far[i] || who.room == BATH && o[1] + d[1] * far < 50.4 {
                    continue;
                }
                self.far[i] = far;
                let (p, n) = (along(o, d, far), turn(normal, who.yaw));
                let light = 0.2 + 0.25 * (0.4 - n[2] * 0.6).max(0.) + 0.9 * on * reach(room, room.lamp, p, n) + 0.8 * other * reach(room, room.other, p, n);
                self.cells[i] = match part.2 {
                    0 => cell(b' ', 0),
                    CLAY => {
                        let k = light * (0.8 + 0.3 * n[1].max(0.));
                        cell(RAMP[(4.6 + k * 4.4).clamp(4., 9.) as usize], if k < 0.3 { RUST } else if k < 0.95 { CLAY } else { PEACH })
                    }
                    hue => {
                        let local = along(from, turn(d, -who.yaw), far);
                        let (hue, k) = paint(part.4, hue, part.3, local, normal);
                        tone(hue, light * k + if hue == BLUE { 0.25 } else { 0. }, self.spots[i].own)
                    }
                };
            }
        }
    }

    /// Where the whale is, and the way it swims.
    fn swims(&self) -> (V, f32) {
        let a = self.phase(0.062);
        ([11. + 25. * a.cos(), 7.4 + 0.5 * self.phase(0.31).sin(), 15. + 5. * a.sin()], (-5. * a.cos()).atan2(-25. * a.sin()))
    }

    /// DeepSeek's whale: rays go on by as much as is surely free, until they touch it.
    fn whale(&mut self) {
        let (at, yaw) = self.swims();
        let beat = self.phase(1.15);
        let [left, right, top, low] = self.frame(&[-20., 16., -6.5, 8., -9.5, 9.5], at, -yaw);
        // As far as it reaches towards us.
        let deep = 19. * yaw.sin().abs() + 9. * yaw.cos().abs();
        for row in top..low {
            for col in left..right {
                let i = row * self.cols + col;
                let (o, d) = self.ray(col, row);
                // Through the surface from above it isn't seen.
                if usize::from(self.spots[i].room) != CELLAR || o[1] > SEA {
                    continue;
                }
                let (from, way) = (turn(std::array::from_fn(|k| o[k] - at[k]), yaw), turn(d, yaw));
                let long = dot(way, way).sqrt();
                let most = self.far[i].min(at[2] + deep);
                let (mut t, mut free) = ((at[2] - deep).max(0.), 9.);
                for _ in 0..40 {
                    free = body(along(from, way, t), beat);
                    if free < 0.06 || t > most {
                        break;
                    }
                    t += free * 0.75 / long;
                }
                if free > 0.25 || t >= most {
                    continue;
                }
                let p = along(from, way, t);
                let n = unit(std::array::from_fn(|k| {
                    let (mut a, mut b) = (p, p);
                    a[k] += 0.15;
                    b[k] -= 0.15;
                    body(a, beat) - body(b, beat)
                }));
                self.far[i] = t;
                let front = -dot(n, way) / long;
                let web = ((p[0] * 0.7 + beat).sin() * (p[2] * 0.9 - beat).sin()).abs();
                let mut k = 0.3 + 0.45 * n[1].max(0.) + 0.3 * front + if n[1] > 0.3 && web < 0.2 { 0.16 } else { 0. };
                // A pale belly with folds, a mouth line and an eye.
                let side = (p[1] - spine(0.2, beat)).atan2(p[2].abs().max(0.1));
                let belly = side < -0.3 && p[0] > -6.;
                let eye = (p[0] - 9.2).hypot((p[1] + 0.3) * 1.1);
                let color = if eye < 0.75 && p[2].abs() > 2. {
                    self.cells[i] = if self.clock % 5.7 < 0.2 { cell(b'-', BLUE + 1) } else { cell(b' ', 0) };
                    continue;
                } else if eye < 1.3 && p[2].abs() > 2. {
                    k = 0.85;
                    BLUE + 6
                } else if belly {
                    k = 0.45 + 0.4 * front * if (side * 9.).sin() > 0.3 { 0.7 } else { 1. };
                    BLUE + if k > 0.6 { 6 } else { 5 }
                } else {
                    BLUE + 2 + (k * 3.6).clamp(0., 3.) as u16
                };
                self.cells[i] = cell(RAMP[(2.5 + k * 6.5).clamp(3., 9.) as usize], color);
            }
        }
        for i in 0..7 {
            // Bubbles from its back.
            let k = ((self.clock * 0.16 + i as f64 / 7.) % 1.) as f32;
            let p = [at[0] + yaw.cos() * 10. + (k * 9. + i as f32).sin(), at[1] + 4. + k * 7., at[2] - yaw.sin() * 10.];
            if p[1] < SEA {
                self.dot(if k > 0.5 { b'o' } else { b'.' }, self.seen(p), p[2] - 5., BLUE + 5);
            }
        }
    }

    /// The Claude spark, which is the lamp of the attic.
    fn star(&mut self) {
        let at = [0., EAVES + 12.5 + 0.5 * self.phase(0.4).sin(), 15.];
        let (cx, cy) = self.seen(at);
        let wide = 7. * self.scale * AWAY / (AWAY + at[2]);
        let (spin, breath) = (self.phase(0.1), 1. + 0.03 * self.phase(1.1).sin());
        for dy in -(wide * 0.6) as i32..=(wide * 0.6) as i32 {
            for dx in -(wide * 1.2) as i32..=(wide * 1.2) as i32 {
                let (x, y) = (dx as f32 / wide, dy as f32 * 2. / wide);
                if spark(x, y, spin, breath).0 < 0.035 {
                    let hot = 1.2 - 0.72 * x.hypot(y);
                    let color = if hot > 0.72 { CREAM } else if hot > 0.55 { PEACH } else { CLAY };
                    self.dot(BODY[(hot * 5.).clamp(0., 5.) as usize], (cx + dx as f32, cy + dy as f32), at[2], color);
                }
            }
        }
    }

    /// The fire in the living room.
    fn fire(&mut self) {
        let (left, low) = self.seen([8.6, GROUND + 0.8, 26.]);
        let (right, high) = self.seen([17.4, GROUND + 7.4, 26.]);
        let up = self.clock * 2.6;
        for row in high.max(0.) as i32..=low as i32 {
            for col in left.max(0.) as i32..=right as i32 {
                let (x, y) = ((col as f32 - left) / (right - left) * 2. - 1., (low - row as f32) / (low - high).max(1.));
                let flame = 1.5 - y * 1.2 - x * x * 0.7 - 0.95 * noise(x * 3. + 50., y * 3.2 - (up % 4096.) as f32);
                if flame > 0. {
                    let color = if flame > 0.55 { CREAM } else if flame > 0.3 { PEACH } else if flame > 0.12 { CLAY } else { RUST };
                    self.dot(b".:*%#@"[(flame * 8.).clamp(0., 5.) as usize], (col as f32, row as f32), 25.9, color);
                }
            }
        }
    }

    /// Small things that move: steam, smoke, letters of a sleeper, drops, weeds, and candles.
    fn small(&mut self) {
        let time = self.clock;
        let go = |speed: f64, i: i64, n: i64| ((time * speed + i as f64 / n as f64) % 1.) as f32;
        for i in 0..9 {
            let k = go(0.22, i, 9);
            let p = [-33. + 1.5 * (i as f32 * 2. + k * 5.).sin(), 34. + 8. * k, 12.];
            self.dot(if k < 0.4 { b'~' } else if k < 0.7 { b'-' } else { b'.' }, self.seen(p), 9., GREY + if k < 0.5 { 3 } else { 2 });
            let p = [33.5 + 15. * k * k + (i as f32 + k * 4.).sin(), 93.5 + 9. * k, 13.];
            self.dot(if k < 0.4 { b'o' } else { b'~' }, self.seen(p), 9., GREY + if k < 0.6 { 2 } else { 1 });
        }
        for i in 0..3 {
            let k = go(0.15, i, 3);
            self.dot(if k < 0.5 { b'z' } else { b'Z' }, self.seen([-43. + 6. * k + (k * 7.).sin(), 55.5 + 7. * k, 10.]), 4., VIOLET + if k > 0.8 { 2 } else { 4 });
        }
        for x in [5.8, 20.2] {
            self.dot(if self.tick / 3 % 3 == 0 { b'\'' } else { b'*' }, self.seen([x, 37.8 - if x > 9. { 0.7 } else { 0. }, 23.8]), 23., GOLD + 4);
        }
        // The roof leaks into a bucket.
        let k = (time / 3.4).fract() as f32;
        if k < 0.25 {
            self.dot(b'\'', self.seen([-10.5, 85. - 256. * k * k, 7.9]), 7., BLUE + 5);
        } else if k < 0.32 {
            self.dot(b'^', self.seen([-10.5, 70.4, 7.9]), 5., BLUE + 5);
        }
        // The watering can.
        let t = (time % 34.) as f32;
        if (6. ..16.).contains(&t) || t > 23. {
            let (x, z) = if t < 17. { (49.6, 3.6) } else { (28.4, 6.2) };
            for i in 0..6 {
                let k = go(0.9, i, 6);
                self.dot(b'\'', self.seen([x + if t < 17. { k * 1.5 } else { -k * 1.5 } + 0.4 * (i % 3) as f32, 29. - 4. * k * k, z]), z, BLUE + 5);
            }
        }
        if self.scene().0 {
            // It comes through the ceiling.
            for i in 0..16 {
                let k = go(0.8, i, 16);
                self.dot(if k > 0.93 { b'.' } else { b'|' }, self.seen([31. + 17. * hash(i, 7), 43. - 18. * k * k, 4. + 12. * hash(i, 8)]), 3. + 12. * hash(i, 8), BLUE + 5);
                let a = k * 3.1;
                self.dot(b"'.o"[(i % 3) as usize], self.seen([39. + (i as f32 - 8.) * 1.1 * k, 51. + 6. * a.sin(), 10.]), 9., BLUE + 6);
            }
        }
        // Weeds sway on the bottom of the cellar.
        for i in 0..15i64 {
            let (x, z) = (-32. + 86. * hash(i, 11), 3. + 24. * hash(i, 12));
            for j in 0..(5. + 9. * hash(i, 13)) as i64 {
                let y = j as f32 * 0.85;
                let sway = (self.phase(0.5) + y * 0.45 + i as f32).sin() * y * 0.14;
                let p = [x + sway, 2.4 + y, z];
                let at = self.seen(p);
                // Only in the water, not before it.
                if self.spots.get(at.1.max(0.) as usize * self.cols + at.0.max(0.) as usize).is_some_and(|s| usize::from(s.room) == CELLAR) {
                    self.dot(if j % 2 == 0 { b'(' } else { b')' }, at, z, TEAL + if z < 12. { 2 } else { 1 });
                }
            }
        }
    }

    /// Which scene is on, which of its lines, and for how long it has been on.
    fn part(&self) -> (usize, usize, f32) {
        let long = |s: &(bool, &[Line])| s.1.len() as f32 * LINE + PAUSE;
        let whole: f32 = SCENES.iter().map(long).sum();
        let mut t = (self.clock % f64::from(whole)) as f32;
        for (i, scene) in SCENES.iter().enumerate() {
            if t < long(scene) {
                return (i, (t / LINE) as usize, t);
            }
            t -= long(scene);
        }
        (0, 99, 0.)
    }

    /// If the tail is out, the line that is spoken, and for how long: the scene if the tail is out, else the line.
    fn scene(&self) -> (bool, Option<&'static Line>, f32) {
        let (i, line, t) = self.part();
        let (tail, lines) = SCENES[i];
        let tail = tail && t < lines.len() as f32 * LINE;
        (tail, lines.get(line), if tail { t } else { t % LINE })
    }

    /// Draws what is said, over the one who says it.
    fn words(&mut self) {
        let (i, line, t) = self.part();
        let (Some(&(who, text)), t) = (SCENES[i].1.get(line), t % LINE) else { return };
        let (place, color) = match who {
            Cook => ([-41., 36.6, 9.], CREAM),
            Reader => ([-6., 37., 9.], CREAM),
            Gardener => ([40., 37., 9.], CREAM),
            Sleeper => ([-42., 59.5, 9.], VIOLET + 4),
            Debugger => ([-1., 47., 3.], CREAM),
            Keeper => ([25., 78., 9.], CREAM),
            Whale | Thought => ([self.swims().0[0].clamp(-14., 36.), 20.2, 1.], if who == Whale { BLUE + 6 } else { BLUE + 4 }),
        };
        let n = ((t * 22.) as usize).min(text.len());
        if t > LINE - 0.35 || n == 0 {
            return;
        }
        let (x, y) = self.seen(place);
        let x = (x as i32 - text.len() as i32 / 2).clamp(1, (self.cols as i32 - text.len() as i32 - 1).max(1));
        // A dark ground, so that it can be read over anything.
        let blank = [b' '; 64];
        for row in -1..=1 {
            put(&mut self.cells, self.cols, &blank[..text.len() + 4 - 2 * usize::from(row != 0)], x - 2 + i32::from(row != 0), y as i32 + row, 0);
        }
        put(&mut self.cells, self.cols, &text.as_bytes()[..n], x, y as i32, color);
    }
}

/// The character and colour for so much light.
fn tone(hue: u16, k: f32, own: f32) -> u16 {
    let k = 1.2 * k / (0.45 + k);
    let steps = if hue == BLUE { 6. } else { 4. };
    cell(RAMP[(0.9 + k * 7.6 + own * 0.9).clamp(1., 9.) as usize], hue + (k * (steps + 0.4) + own * 0.3 - 0.1).clamp(0., steps) as u16)
}

/// How much light of a lamp comes to a place, if nothing is between.
fn reach(room: &Room, (lamp, size): (V, f32), p: V, n: V) -> f32 {
    let to = [lamp[0] - p[0], lamp[1] + room.low[1] - p[1], lamp[2] - p[2]];
    let d2 = dot(to, to);
    (0.22 + 0.78 * (dot(to, n) / d2.sqrt().max(0.01)).max(0.)) * 1.9 / (1. + d2 / (size * size) * 1.1)
}

/// What is on a ray that goes through the cut at `o`.
fn look(o: V, d: V, at: (usize, usize), frames: &[Frames], shadows: &mut [Piece]) -> Spot {
    let (x, y) = (o[0], o[1]);
    let under = RIDGE - SLOPE * x.abs() - y;
    let house = x.abs() < WIDE && under > 0. || x.abs() < WIDE + 2.5 && (0. ..2.4).contains(&under);
    let inside = (0..OUTSIDE).find(|&i| {
        let r = &ROOMS[i];
        x > r.low[0] && x < r.high[0] && y > r.low[1] && y < r.high[1] && (i != ATTIC || under > 2.4)
    });
    let cut = |hue: u16, base: f32| Spot { far: 0., base, hue, ..NOTHING };
    let Some(room) = inside else {
        if house && y >= 0. {
            // The cut through walls and floors.
            return cut(if y < GROUND - 1.9 { GREY } else { WARM }, if y > EAVES && under < 2.4 { 0.42 } else if y < GROUND - 1.9 { 0.13 } else { 0.27 });
        }
        if y < GROUND {
            let (hue, k) = soil(x, y);
            return cut(hue, k);
        }
        return beyond(o, d, at, frames, shadows);
    };
    within(room, o, d, at, frames, shadows)
}

/// The garden, and what lies behind it.
fn beyond(o: V, d: V, at: (usize, usize), frames: &[Frames], shadows: &mut [Piece]) -> Spot {
    let spot = within(OUTSIDE, o, d, at, frames, shadows);
    if spot.hue != 0 {
        return spot;
    }
    // Hills with a few lit windows, and clouds.
    let p = along(o, d, 260.);
    let hill = 44. + 34. * noise(p[0] / 70. + 5., 2.) + 5. * noise(p[0] / 11., 7.);
    if p[1] < hill {
        let window = hash((p[0] / 1.6).floor() as i64, (p[1] / 3.2).floor() as i64);
        let town = noise(p[0] / 26., 31.) > 0.55 && p[1] > hill - 16.;
        return if town && window > 0.9 { Spot { far: 260., base: 0.42, hue: GOLD, ..NOTHING } } else { Spot { far: 260., base: 0.09, hue: TEAL, ..NOTHING } };
    }
    let k = cloud(o[0] / 46. + 3., o[1] / 17.);
    if k > 0.52 { Spot { far: 400., base: (k - 0.5) * 0.7, hue: GREY, ..NOTHING } } else { NOTHING }
}

/// What a ray meets in a room, and how the lamps light it.
fn within(number: usize, o: V, d: V, (col, row): (usize, usize), frames: &[Frames], shadows: &mut [Piece]) -> Spot {
    let room = &ROOMS[number];
    let low = room.low[1];
    let base = [o[0], o[1] - low, 0.];
    // The walls, the floor and the ceiling, from inside.
    let (mut far, mut normal) = (room.high[2], [0., 0., -1.]);
    for k in 0..2 {
        let wall = if d[k] > 0. { room.high[k] } else { room.low[k] };
        let t = (wall - o[k]) / if d[k].abs() < 1e-6 { 1e-6 } else { d[k] };
        if t > 0. && t < far {
            far = t;
            normal = [0.; 3];
            normal[k] = -d[k].signum();
        }
    }
    if number == ATTIC {
        for side in [-1f32, 1.] {
            // The roof from below: y + SLOPE * |x| = RIDGE.
            let t = (RIDGE - 2. - o[1] - SLOPE * side * o[0]) / (d[1] + SLOPE * side * d[0]);
            if t > 0. && t < far {
                (far, normal) = (t, unit([-SLOPE * side, -1., 0.]));
            }
        }
    }
    let ground = normal[1] > 0.5;
    let (hue, tone, skin) = if ground { room.floor } else if normal[1] < -0.9 { (GREY, 0.45, PLAIN) } else { (room.wall.0, room.wall.1 * 0.62, room.wall.2) };
    let mut found = (far, normal, hue, tone, skin);
    if let Some((t, n, thing)) = meet(room.things.iter().zip(&frames[number]).filter(|(_, f)| f[0] <= col && col < f[1] && f[2] <= row && row < f[3]).map(|(t, _)| t), base, d) && t < far {
        found = hit(t, n, thing);
    }
    let wet = number == CELLAR && o[1] < SEA;
    if number == CELLAR && !wet {
        let t = (SEA - o[1]) / d[1].min(-1e-6);
        if t < found.0 {
            found = (t, [0., 1., 0.], BLUE, 1., SURFACE);
        }
    }
    if number == OUTSIDE {
        for side in [-1f32, 1.] {
            // The roof from above, when we look at it from the other side.
            let t = (RIDGE - o[1] - SLOPE * side * o[0]) / (d[1] + SLOPE * side * d[0]);
            let p = along(o, d, t);
            if t > 0. && t < found.0.min(DEEP) && p[0] * side > 0. && p[0].abs() < WIDE + 2.5 {
                found = (t, unit([SLOPE * side, 1., 0.]), WARM, 0.8, BRICKS);
            }
        }
        if found.0 >= 400. || found.1[2] == -1. && found.0 == room.high[2] || found.1[0] != 0. && found.0 == far {
            return NOTHING;
        }
    }
    let (far, n, hue, mut light, mut skin) = found;
    let p = along(o, d, far);
    let q = [p[0], p[1] - low, p[2]];
    let (hue, k) = paint(skin, hue, light, q, n);
    // Tops are lighter and sides darker, whatever the lamps do.
    light = k * (0.85 + 0.25 * n[1].max(0.) - 0.25 * n[0].abs());
    if number == OUTSIDE && n[1] > 0.9 && hue == GREEN {
        light *= 0.5 + 0.9 * noise(p[0] * 0.8, p[2] * 0.5);
    }
    // Corners are darker.
    let mut open = 1.;
    if number != OUTSIDE {
        for k in 0..3 {
            if n[k].abs() < 0.5 {
                open *= 1. - 0.5 * (-(p[k] - room.low[k]).max(0.) / 2.4).exp() * if k == 2 { 0. } else { 1. };
                open *= 1. - 0.5 * (-(room.high[k] - p[k]).max(0.) / 2.4).exp();
            }
        }
    }
    let from = along(q, n, 0.05);
    // What a lamp reaches stays the same when we move, so it's remembered for each small piece of a surface.
    let piece = from.map(|c| ((c * 1.5).floor() as i64 & 0xfff) as u64);
    let side = (n[0].abs() > 0.7) as u64 + 2 * (n[1].abs() > 0.7) as u64;
    let key = 1 + side + 4 * number as u64 + 64 * (piece[0] + 4096 * (piece[1] + 4096 * piece[2]));
    let old = &mut shadows[(key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - PIECES)) as usize];
    if old.0 != key {
        let free = |lamp: V| {
            let to: V = std::array::from_fn(|k| lamp[k] - from[k]);
            if room.things.iter().any(|t| t.4 != GLOWS && t.4 != PANE && enter(t.0, &t.1, from, to).is_some_and(|(t, _)| t < 0.97)) { 0.28 } else { 1. }
        };
        *old = (key, free(room.lamp.0), free(room.other.0));
    }
    let (mut lamp, mut other) = (reach(room, room.lamp, p, n) * light * open * old.1, reach(room, room.other, p, n) * light * open * old.2 * 0.9);
    let mut base = light * open * (0.24 + 0.1 * n[1].max(0.) - 0.05 * n[2].min(0.));
    if number == OUTSIDE {
        // The night takes what is far away.
        let fade = (-far / 95.).exp();
        (lamp, other, base) = (lamp * 0.6, other * fade * 0.4, base * fade * 0.35);
    }
    if wet {
        // Water takes the light, the deeper the more, and turns everything blue.
        let fade = (-far / 30.).exp() * (0.55 + 0.45 * p[1] / SEA);
        (lamp, other, base) = (lamp * 0.15 * fade, other * (0.05 + 0.2 * fade), base * 0.3);
        if skin < GLOWS {
            skin = WATER;
        }
    }
    let hue = if wet && skin == WATER && !matches!(hue, GOLD | TEAL) { BLUE } else { hue };
    Spot { far, base, lamp, other, own: 0., hue, room: number as u8, skin }
}

/// The height of the whale's spine, from its head (0) to its tail (1). The tail is up, as in the logo, and beats.
fn spine(u: f32, beat: f32) -> f32 {
    let u = u.clamp(0., 1.1);
    3.6 * u.powi(3) + 1.3 * u * u * (beat - 2.6 * u).sin()
}

/// How far a place is at least from the whale, whose head is towards x.
fn body(p: V, beat: f32) -> f32 {
    let u = (14. - p[0]) / 27.;
    let v = u.clamp(0.015, 1.);
    let girth = 5. * if v < 0.34 { (1. - ((0.34 - v) / 0.34).powi(2)).sqrt() } else { (1. - ((v - 0.34) / 0.66).powf(1.5)) * 0.9 + 0.1 };
    let y = p[1] - spine(v, beat);
    let long = (u - v) * 27.;
    let trunk = ((y * if y < 0. { 1.08 } else { 1. }).hypot(p[2]).max(0.001) - girth).max(0.).hypot(long) + (y.hypot(p[2]) - girth).min(0.);
    let egg = |c: V, r: V| {
        let q: V = std::array::from_fn(|k| (p[k] - c[k]) / r[k]);
        (dot(q, q).sqrt() - 1.) * r[0].min(r[1]).min(r[2])
    };
    let (side, tail) = (p[2].signum(), spine(1.03, beat));
    // Flukes that go out and back, and fins.
    let back = (p[2].abs() - 2.) * 0.55;
    let fluke = egg([-14.6 - back, tail + 0.25 * p[2].abs(), side * 3.2], [2.1, 0.75, 4.2]);
    let fin = egg([3.4 - (p[2].abs() - 5.) * 0.5, -2.6 - 0.35 * (p[2].abs() - 4.) + 0.3 * beat.sin(), side * 5.6], [1.9, 0.6, 3.2]);
    trunk.min(fluke).min(fin)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_house_stays_in_range() {
        for (w, h) in [(1920, 1080), (1366, 768), (100, 100), (3840, 2160)] {
            let mut art = Art::new(w, h, 48, 42);
            let (mut scenes, mut tail) = ([false; SCENES.len()], false);
            let mut lamps = [[false; 2]; 9];
            for i in 0..if w == 1366 { 1_700 } else { 300 } {
                art.step(0.25);
                assert!(art.cells.iter().all(|&c| (32..127).contains(&(c & 127)) && usize::from(c >> 7) < COLORS.len()), "{i}");
                assert!(art.spots.iter().all(|s| s.base + s.lamp + s.other < 9. && s.far >= 0.), "{i}");
                // The whale stays in its cellar.
                let at = art.swims().0;
                assert!(at[0] > -16. && at[0] < 38., "{at:?}");
                scenes[art.part().0] = true;
                tail |= art.scene().0;
                for (seen, now) in lamps.iter_mut().zip(art.lamps) {
                    seen[usize::from(now.0 > 0.5)] = true;
                }
            }
            if w == 1366 {
                assert!(scenes.iter().all(|&s| s) && tail, "{scenes:?}");
                assert!(lamps[..ATTIC].iter().all(|l| *l == [true; 2]), "{lamps:?}");
            }
        }
    }

    /// What is said has to fit into its room, and into the ground drawn for it.
    #[test]
    fn lines_are_short() {
        assert!(SCENES.iter().flat_map(|s| s.1).all(|l| l.1.len() <= 48 && l.1.is_ascii()));
    }
}
