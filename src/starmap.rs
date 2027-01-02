//! The Star Map: the real sky, which turns from one constellation to the next. Each draws itself, gets a body as on old
//! maps, and moves for a while; its stars stay where they are. Below it Clawd sits at a fire with a small whale in a tub,
//! and they talk about it. On the ground x is to the right, y up and z away from us; in the sky z is to the pole.
//!
//! `stars.txt` has the stars brighter than 5.3: right ascension and declination in degrees (J1991.25), magnitude, and B-V.
//! They come from the Hipparcos catalogue (ESA 1997, ESA SP-1200).

use crate::art::{self, Rng, SOLID, Shape, Thing, V, along, cell, dot, hash, meet, noise, put, say, smooth, spark, stroke, tone, turn, unit};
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
/// From dark to light: the Milky Way, and the bodies of the constellations.
const SKY: &[u8; 10] = b" ..'::;;*#";
const INK: &[u8; 10] = b" .:-=+*#%@";

const LINES: f32 = 108.;
const TICKS: f64 = 8.;
/// How high our eye is, and where we look straight ahead, from 0 to 1 down the display.
const EYE: f32 = 9.;
const LEVEL: f32 = 0.77;
/// Where the middle of a constellation is, from 0 to 1, and the spark.
const PLACE: (f32, f32) = (0.64, 0.35);
const MOON: (f32, f32) = (0.28, 0.17);

/// A constellation takes so long. When its stars are there, its lines, its body, its name and what one says about it;
/// from when to when it moves, when it's gone, and when the sky turns to the next.
const TURN: f64 = 70.;
const DRAWN: [f32; 5] = [1., 4., 10., 13., 16.];
const MOVES: (f32, f32) = (18., 50.);
const GONE: f32 = 55.;
const LEAVES: f32 = 61.;
const LINE: f32 = 5.;

/// A limb from one point to another, and how thick it is at both, in degrees; or a box with two corners; or a hole.
const LIMB: u8 = 0;
const BOX: u8 = 1;
const HOLE: u8 = 2;
/// How a limb moves: not at all, its end swings, or it walks.
const STILL: u8 = 0;
const SWING: u8 = 1;
const WALK: u8 = 2;
/// The magnitude of a point where there is no star.
const NONE: f32 = 9.;

/// What it is, from which point to which, how thick, how it moves, and its hue, if it isn't that of all.
type Limb = (u8, [u8; 2], [f32; 2], u8, u16);

struct Figure {
    name: &'static str,
    what: &'static str,
    fact: &'static str,
    hue: u16,
    /// Right ascension and declination in degrees, and the magnitude.
    points: &'static [(f32, f32, f32)],
    lines: &'static [(u8, u8)],
    parts: &'static [Limb],
    named: &'static [(u8, &'static str)],
    /// What Clawd says, the whale, and Clawd again.
    talk: [&'static str; 3],
}

/// What a part is, both its ends in cells (half rows going down) and its widths there, and its hue.
type Part = (u8, [f32; 6], u16);

/// Each is close to the one before it. The stars are those of the catalogue, the points without one are ours.
const FIGURES: [Figure; 16] = [
    Figure {
        name: "URSA MAJOR", what: "the great bear", fact: "Its back and its tail are the Big Dipper.", hue: GOLD,
        points: &[(165.93, 61.75, 1.8), (165.46, 56.38, 2.3), (178.46, 53.69, 2.4), (183.86, 57.03, 3.3), (193.51, 55.96, 1.8), (200.98, 54.93, 2.2), (206.89, 49.31, 1.9), (142.88, 63.06, 3.6), (127.57, 60.72, 3.4), (147.75, 59.04, 3.8), (143.22, 51.68, 3.2), (135.91, 47.16, 3.6), (176.51, 47.78, 3.7), (167.42, 44.5, 3.), (155.58, 41.5, 3.1), (169.62, 33.09, 3.5), (134.25, 65.6, NONE), (130.8, 61.6, NONE), (139.5, 59.8, NONE)],
        lines: &[(0, 1), (1, 2), (2, 3), (3, 0), (3, 4), (4, 5), (5, 6), (0, 7), (7, 8), (8, 9), (9, 1), (9, 10), (10, 11), (2, 12), (12, 13), (13, 14), (12, 15)],
        parts: &[(LIMB, [2, 18], [6., 5.], STILL, 0), (LIMB, [3, 7], [4., 3.6], STILL, 0), (LIMB, [18, 8], [4.6, 2.4], STILL, 0), (LIMB, [16, 16], [1.3, 1.3], STILL, 0), (LIMB, [3, 4], [1.8, 1.5], STILL, 0), (LIMB, [4, 5], [1.5, 1.2], STILL, 0), (LIMB, [5, 6], [1.2, 0.7], SWING, 0), (LIMB, [9, 10], [2.8, 2.], STILL, 0), (LIMB, [10, 11], [2., 1.3], WALK, 0), (LIMB, [2, 12], [3.6, 2.8], STILL, 0), (LIMB, [12, 13], [2.6, 1.9], STILL, 0), (LIMB, [13, 14], [1.8, 1.2], WALK, 0), (LIMB, [12, 15], [2.2, 1.2], WALK, 0), (HOLE, [17, 17], [0.7, 0.7], STILL, 0)],
        named: &[(0, "Dubhe"), (5, "Mizar")],
        talk: ["That is a very long tail.", "real bears have no long tail.", "This one does."],
    },
    Figure {
        name: "BOOTES", what: "the herdsman", fact: "Follow the bear's tail. It points to Arcturus.", hue: TEAL,
        points: &[(213.92, 19.19, -0.1), (221.25, 27.07, 2.4), (228.88, 33.32, 3.5), (225.49, 40.39, 3.5), (218.02, 38.31, 3.), (217.96, 30.37, 3.6), (208.67, 18.4, 2.7), (220.29, 13.73, 3.8), (241.5, 37., NONE)],
        lines: &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 0), (0, 6), (0, 7)],
        parts: &[(LIMB, [5, 4], [2.4, 2.8], STILL, 0), (LIMB, [1, 2], [2.4, 2.8], STILL, 0), (LIMB, [0, 1], [2.4, 2.6], STILL, 0), (LIMB, [0, 5], [2.4, 2.6], STILL, 0), (LIMB, [2, 4], [2.8, 2.8], STILL, 0), (LIMB, [3, 3], [2.5, 2.5], STILL, 0), (LIMB, [0, 6], [1.6, 1.], SWING, 0), (LIMB, [0, 7], [1.6, 1.], SWING, 0), (LIMB, [2, 8], [1.3, 0.7], SWING, 0)],
        named: &[(0, "Arcturus")],
        talk: ["It's a kite.", "it is a man with a herd.", "He flies it well."],
    },
    Figure {
        name: "SCORPIUS", what: "the scorpion", fact: "Antares, its heart, is some 700 suns wide.", hue: CLAY,
        points: &[(247.35, -26.43, 1.1), (241.36, -19.81, 2.6), (240.08, -22.62, 2.3), (239.71, -26.11, 2.9), (245.30, -25.59, 2.9), (248.97, -28.22, 2.8), (252.54, -34.29, 2.3), (252.97, -38.05, 3.), (253.65, -42.36, 3.6), (258.04, -43.24, 3.3), (264.33, -43., 1.9), (266.90, -40.13, 3.), (265.62, -39.03, 2.4), (263.40, -37.1, 1.6), (262.69, -37.3, 2.7), (231.75, -16.2, NONE), (230.25, -27.5, NONE), (243.75, -32.5, NONE), (255.75, -25.3, NONE), (246.75, -36.5, NONE), (258.75, -31.5, NONE)],
        lines: &[(1, 2), (2, 3), (2, 4), (4, 0), (0, 5), (5, 6), (6, 7), (7, 8), (8, 9), (9, 10), (10, 11), (11, 12), (12, 13), (13, 14)],
        parts: &[(LIMB, [5, 17], [0.7, 0.3], WALK, 0), (LIMB, [5, 18], [0.7, 0.3], WALK, 0), (LIMB, [6, 19], [0.7, 0.3], WALK, 0), (LIMB, [6, 20], [0.7, 0.3], WALK, 0), (LIMB, [2, 0], [2.9, 2.5], STILL, 0), (LIMB, [0, 5], [2.5, 2.2], STILL, 0), (LIMB, [5, 6], [2.2, 1.9], STILL, 0), (LIMB, [6, 7], [1.9, 1.7], STILL, 0), (LIMB, [7, 8], [1.7, 1.5], STILL, 0), (LIMB, [8, 9], [1.5, 1.4], STILL, 0), (LIMB, [9, 10], [1.4, 1.3], STILL, 0), (LIMB, [10, 11], [1.3, 1.2], STILL, 0), (LIMB, [11, 12], [1.2, 1.], STILL, 0), (LIMB, [12, 13], [1., 0.3], STILL, GOLD), (LIMB, [1, 15], [1.1, 1.], SWING, 0), (LIMB, [3, 16], [1.1, 1.], SWING, 0)],
        named: &[(0, "Antares"), (13, "Shaula")],
        talk: ["Friendly?", "it follows orion and never meets him.", "So, a coworker."],
    },
    Figure {
        name: "SAGITTARIUS", what: "the archer, or a teapot", fact: "The middle of our galaxy is just off its spout.", hue: TEAL,
        points: &[(276.04, -34.38, 1.8), (283.82, -26.3, 2.), (285.65, -29.88, 2.6), (275.25, -29.83, 2.7), (276.99, -25.42, 2.8), (281.41, -26.99, 3.2), (286.74, -27.67, 3.3), (271.45, -30.42, 3.), (278.4, -30.4, NONE), (282.3, -29.6, NONE), (270.3, -26.3, NONE), (270.9, -22.2, NONE)],
        lines: &[(7, 3), (7, 0), (3, 0), (0, 2), (2, 6), (6, 1), (1, 5), (5, 3), (5, 4), (4, 3), (5, 2)],
        parts: &[(LIMB, [1, 6], [0.8, 0.8], STILL, 0), (LIMB, [6, 2], [0.8, 0.8], STILL, 0), (LIMB, [5, 1], [0.8, 0.8], STILL, 0), (LIMB, [3, 7], [1.5, 0.8], STILL, 0), (LIMB, [8, 9], [3.3, 2.9], STILL, 0), (LIMB, [3, 5], [1.1, 1.1], STILL, 0), (LIMB, [4, 4], [1., 1.], STILL, 0), (LIMB, [0, 2], [0.9, 0.9], STILL, 0), (LIMB, [7, 10], [0.5, 0.8], SWING, SLATE), (LIMB, [10, 11], [0.8, 0.3], SWING, SLATE)],
        named: &[(0, "Kaus Australis"), (1, "Nunki")],
        talk: ["That's a teapot.", "officially, it is an archer.", "Officially, tea."],
    },
    Figure {
        name: "AQUILA", what: "the eagle", fact: "Altair turns so fast that it bulges.", hue: GOLD,
        points: &[(297.69, 8.87, 0.8), (296.56, 10.61, 2.7), (298.83, 6.41, 3.7), (286.35, 13.86, 3.), (284.91, 15.07, 4.), (291.37, 3.11, 3.4), (286.56, -4.88, 3.4), (302.83, -0.82, 3.2), (298.12, 1.01, 3.9), (301.5, 12., NONE), (303.6, 13.6, NONE)],
        lines: &[(1, 0), (0, 2), (1, 3), (3, 4), (0, 5), (5, 6), (2, 8), (8, 7)],
        parts: &[(LIMB, [0, 5], [2.1, 1.9], STILL, 0), (LIMB, [5, 6], [1.9, 1.5], STILL, 0), (LIMB, [1, 3], [2., 1.1], SWING, 0), (LIMB, [3, 4], [1.1, 0.4], SWING, 0), (LIMB, [0, 8], [2., 1.5], SWING, 0), (LIMB, [8, 7], [1.5, 0.5], SWING, 0), (LIMB, [0, 9], [1.6, 1.2], STILL, 0), (LIMB, [9, 10], [0.8, 0.2], STILL, CLAY)],
        named: &[(0, "Altair")],
        talk: ["How far is it?", "17 light years. that is close.", "Not on foot."],
    },
    Figure {
        name: "CYGNUS", what: "the swan", fact: "Albireo, its beak, is two stars: one gold, one blue.", hue: SLATE,
        points: &[(310.36, 45.28, 1.2), (305.56, 40.26, 2.2), (311.55, 33.97, 2.5), (318.23, 30.23, 3.2), (296.24, 45.13, 2.9), (292.43, 51.73, 3.8), (289.28, 53.37, 3.8), (299.08, 35.08, 3.9), (292.68, 27.96, 3.), (291., 25.6, NONE)],
        lines: &[(0, 1), (1, 7), (7, 8), (1, 2), (2, 3), (1, 4), (4, 5), (5, 6)],
        parts: &[(LIMB, [0, 1], [1.2, 2.1], STILL, 0), (LIMB, [1, 7], [2.1, 1.1], STILL, 0), (LIMB, [7, 8], [1., 0.8], STILL, 0), (LIMB, [8, 8], [1.2, 1.2], STILL, 0), (LIMB, [8, 9], [0.7, 0.2], STILL, GOLD), (LIMB, [1, 2], [2., 1.5], SWING, 0), (LIMB, [2, 3], [1.5, 0.4], SWING, 0), (LIMB, [1, 4], [2., 1.5], SWING, 0), (LIMB, [4, 5], [1.5, 1.], SWING, 0), (LIMB, [5, 6], [1., 0.4], SWING, 0)],
        named: &[(0, "Deneb"), (8, "Albireo")],
        talk: ["Where is it going?", "south, down the milky way.", "No luggage. Respect."],
    },
    Figure {
        name: "CASSIOPEIA", what: "the queen", fact: "She bragged, so she hangs upside down half the night.", hue: ROSE,
        points: &[(2.29, 59.15, 2.3), (10.13, 56.54, 2.2), (14.18, 60.72, 2.1), (21.45, 60.24, 2.7), (28.60, 63.67, 3.4), (9.24, 53.9, 3.7), (8.25, 51.6, NONE), (1.5, 56.2, NONE), (0.75, 62.3, NONE)],
        lines: &[(0, 1), (1, 2), (2, 3), (3, 4)],
        parts: &[(LIMB, [7, 8], [0.6, 0.6], STILL, ROCK), (LIMB, [8, 2], [0.6, 0.6], STILL, ROCK), (LIMB, [5, 2], [1.3, 1.7], STILL, 0), (LIMB, [2, 3], [1.5, 1.2], STILL, 0), (LIMB, [3, 4], [1.2, 0.6], SWING, 0), (LIMB, [5, 5], [1.4, 1.4], STILL, 0), (LIMB, [5, 6], [1.1, 0.5], STILL, GOLD), (LIMB, [1, 0], [0.9, 0.5], SWING, 0)],
        named: &[(1, "Schedar"), (0, "Caph")],
        talk: ["It's a W.", "wait twelve hours. it is an M.", "I like both."],
    },
    Figure {
        name: "PEGASUS", what: "the winged horse", fact: "Its body is a great square with almost no stars in it.", hue: VIOLET,
        points: &[(346.19, 15.21, 2.5), (345.94, 28.08, 2.4), (3.31, 15.18, 2.8), (2.10, 29.09, 2.1), (326.05, 9.88, 2.4), (340.37, 10.83, 3.4), (332.55, 6.2, 3.5), (340.75, 30.22, 2.9), (342.50, 24.6, 3.5), (331.75, 25.35, 3.8), (326.16, 25.65, 4.1), (349.5, 20.5, NONE), (359.25, 22., NONE), (323.25, 8., NONE), (331.5, 31.5, NONE), (8.25, 9., NONE), (354., 16., NONE)],
        lines: &[(0, 1), (1, 3), (3, 2), (2, 0), (0, 5), (5, 6), (6, 4), (1, 7), (1, 8), (8, 9), (9, 10)],
        parts: &[(LIMB, [11, 12], [6.2, 5.5], STILL, 0), (LIMB, [0, 5], [3.4, 2.4], STILL, 0), (LIMB, [5, 6], [2.4, 2.1], STILL, 0), (LIMB, [6, 4], [2.1, 1.1], STILL, 0), (LIMB, [6, 13], [0.8, 0.3], SWING, 0), (LIMB, [1, 7], [2., 1.2], STILL, 0), (LIMB, [7, 14], [1.2, 0.7], WALK, 0), (LIMB, [1, 8], [2., 1.5], STILL, 0), (LIMB, [8, 9], [1.5, 1.1], STILL, 0), (LIMB, [9, 10], [1.1, 0.7], WALK, 0), (LIMB, [16, 15], [3., 0.8], SWING, SLATE), (LIMB, [16, 2], [2.6, 0.6], SWING, SLATE)],
        named: &[(0, "Markab"), (4, "Enif")],
        talk: ["Why is it upside down?", "it always flies that way.", "Commitment."],
    },
    Figure {
        name: "CETUS", what: "the whale", fact: "Mira, in its neck, fades out and returns each 11 months.", hue: BLUE,
        points: &[(45.57, 4.09, 2.5), (40.83, 3.24, 3.5), (39.87, 0.33, 4.1), (41.23, 10.11, 4.3), (37.04, 8.46, 4.3), (44.93, 8.91, 4.7), (34.84, -2.98, 3.), (27.87, -10.33, 3.7), (21.01, -8.18, 3.6), (17.15, -10.18, 3.5), (26.02, -15.94, 3.5), (10.90, -17.99, 2.), (4.86, -8.82, 3.6), (42.45, 6.9, NONE), (26.25, -19.5, NONE)],
        lines: &[(0, 1), (1, 4), (4, 3), (3, 5), (5, 0), (1, 2), (2, 6), (6, 7), (7, 8), (8, 9), (9, 12), (9, 11), (11, 10), (10, 7)],
        parts: &[(LIMB, [4, 1], [3.4, 3.], STILL, 0), (LIMB, [3, 0], [2.6, 2.6], STILL, 0), (LIMB, [2, 6], [3.4, 4.4], STILL, 0), (LIMB, [6, 7], [4.4, 4.6], STILL, 0), (LIMB, [7, 9], [4.6, 2.6], STILL, 0), (LIMB, [9, 12], [2.2, 0.8], SWING, 0), (LIMB, [9, 11], [2.2, 0.8], SWING, 0), (LIMB, [7, 14], [2.2, 0.7], SWING, 0), (HOLE, [13, 13], [0.8, 0.8], STILL, 0)],
        named: &[(0, "Menkar"), (11, "Diphda"), (6, "Mira")],
        talk: ["That's a whale. A real one.", "finally. family.", "It has your eyes."],
    },
    Figure {
        name: "PERSEUS", what: "the hero", fact: "Algol goes dim each 2.9 days. Another star passes it.", hue: CLAY,
        points: &[(51.08, 49.86, 1.8), (47.04, 40.96, 2.1), (46.20, 53.51, 2.9), (42.67, 55.9, 3.8), (55.73, 47.79, 3.), (59.46, 40.01, 2.9), (59.74, 35.79, 4.), (58.53, 31.88, 2.8), (47.37, 44.86, 3.8), (46.29, 38.84, 3.3), (56.25, 55.5, NONE), (66.75, 60.5, NONE), (42.75, 43., NONE), (42., 40., NONE), (49.5, 37.5, NONE)],
        lines: &[(3, 2), (2, 0), (0, 4), (4, 5), (5, 6), (6, 7), (0, 8), (8, 1), (1, 9)],
        parts: &[(LIMB, [1, 12], [0.7, 0.3], SWING, LEAF), (LIMB, [1, 13], [0.7, 0.3], SWING, LEAF), (LIMB, [1, 14], [0.7, 0.3], SWING, LEAF), (LIMB, [1, 9], [0.7, 0.3], SWING, LEAF), (LIMB, [2, 0], [2.2, 2.2], STILL, 0), (LIMB, [0, 4], [2.2, 1.9], STILL, 0), (LIMB, [3, 3], [1.8, 1.8], STILL, 0), (LIMB, [4, 5], [1.7, 1.4], STILL, 0), (LIMB, [5, 6], [1.4, 1.1], STILL, 0), (LIMB, [6, 7], [1.1, 0.8], STILL, 0), (LIMB, [0, 8], [1.3, 0.9], STILL, 0), (LIMB, [8, 1], [0.9, 0.8], STILL, 0), (LIMB, [1, 1], [1.8, 1.8], STILL, LEAF), (LIMB, [2, 10], [1.2, 0.9], SWING, 0), (LIMB, [10, 11], [0.6, 0.3], SWING, SLATE)],
        named: &[(0, "Mirfak"), (1, "Algol")],
        talk: ["He carries a head.", "medusa. do not look at her.", "I looked. Only stars."],
    },
    Figure {
        name: "TAURUS", what: "the bull", fact: "The Pleiades on its back are younger than dinosaurs.", hue: ROCK,
        points: &[(68.98, 16.51, 0.9), (67.17, 15.87, 3.4), (64.95, 15.63, 3.6), (65.73, 17.54, 3.8), (67.15, 19.18, 3.5), (81.57, 28.61, 1.6), (84.41, 21.14, 3.), (60.17, 12.49, 3.4), (51.79, 9.73, 3.7), (56.87, 24.11, 2.9), (57.29, 24.05, 3.6), (56.22, 24.11, 3.7), (56.46, 24.37, 3.9), (56.58, 23.95, 4.1), (65.7, 17.3, NONE), (56.25, 17., NONE), (48., 17.5, NONE), (53.25, 10., NONE), (52.5, 4.5, NONE), (69.3, 18.3, NONE)],
        lines: &[(0, 1), (1, 2), (2, 3), (3, 4), (0, 6), (4, 5), (2, 7), (7, 8)],
        parts: &[(LIMB, [14, 15], [4., 6.2], STILL, 0), (LIMB, [15, 16], [6.2, 5.5], STILL, 0), (LIMB, [2, 7], [3., 2.2], STILL, 0), (LIMB, [7, 8], [2.1, 1.1], WALK, 0), (LIMB, [17, 18], [2.1, 1.], WALK, 0), (LIMB, [14, 0], [3.2, 1.9], STILL, 0), (LIMB, [4, 5], [1.3, 0.3], STILL, GOLD), (LIMB, [0, 6], [1.3, 0.3], STILL, GOLD), (HOLE, [19, 19], [0.6, 0.6], STILL, 0)],
        named: &[(0, "Aldebaran"), (5, "Elnath"), (9, "Pleiades")],
        talk: ["What is that small cloud?", "the pleiades. seven sisters.", "I count six. I won't ask."],
    },
    Figure {
        name: "ORION", what: "the hunter", fact: "Betelgeuse will explode soon. Soon is 100,000 years.", hue: BLUE,
        points: &[(88.79, 7.41, 0.5), (81.28, 6.35, 1.6), (83.78, 9.93, 3.4), (85.19, -1.94, 1.7), (84.05, -1.2, 1.7), (83.00, -0.3, 2.2), (78.63, -8.2, 0.2), (86.94, -9.67, 2.1), (72.46, 6.96, 3.2), (73.72, 10.15, 4.6), (73.56, 2.44, 3.7), (90.60, 9.65, 4.1), (92.98, 14.21, 4.5), (90.98, 20.14, 4.6), (83.86, -5.91, 2.8), (72.65, 8.9, 4.3), (72.80, 5.61, 3.7), (84., 12., NONE), (84.75, 3., NONE)],
        lines: &[(0, 2), (2, 1), (0, 3), (1, 5), (3, 4), (4, 5), (3, 7), (5, 6), (0, 11), (11, 12), (12, 13), (1, 8), (8, 15), (15, 9), (8, 16), (16, 10)],
        parts: &[(LIMB, [0, 1], [2.4, 2.2], STILL, 0), (LIMB, [0, 3], [2.8, 2.], STILL, 0), (LIMB, [1, 5], [2.4, 2.], STILL, 0), (LIMB, [18, 4], [3., 2.4], STILL, 0), (LIMB, [17, 17], [1.8, 1.8], STILL, 0), (LIMB, [3, 7], [1.9, 1.1], STILL, 0), (LIMB, [5, 6], [1.9, 1.1], STILL, 0), (LIMB, [3, 5], [0.9, 0.9], STILL, GOLD), (LIMB, [4, 14], [0.7, 0.4], STILL, SLATE), (LIMB, [0, 11], [1.5, 1.1], STILL, 0), (LIMB, [11, 12], [1.1, 0.9], STILL, 0), (LIMB, [12, 13], [0.9, 1.6], SWING, CLAY), (LIMB, [1, 8], [1.3, 0.8], STILL, 0), (LIMB, [9, 15], [1., 1.], STILL, ROCK), (LIMB, [15, 16], [1., 1.], STILL, ROCK), (LIMB, [16, 10], [1., 1.], STILL, ROCK)],
        named: &[(0, "Betelgeuse"), (6, "Rigel")],
        talk: ["That's Orion!", "you know this one.", "Everyone knows this one."],
    },
    Figure {
        name: "CANIS MAJOR", what: "the big dog", fact: "Sirius is the brightest star of the night sky.", hue: SLATE,
        points: &[(101.29, -16.71, -1.4), (95.67, -17.96, 2.), (104.66, -28.97, 1.5), (107.10, -26.39, 1.8), (111.02, -29.3, 2.5), (95.08, -30.06, 3.), (105.76, -23.83, 3.), (105.94, -15.63, 4.1), (104.03, -17.05, 4.4), (103.55, -12.04, 4.1), (100.8, -13.6, NONE), (99., -13.2, NONE), (106.8, -12.8, NONE)],
        lines: &[(0, 1), (0, 6), (6, 3), (3, 4), (3, 2), (2, 5), (0, 8), (8, 7), (7, 9), (9, 8)],
        parts: &[(LIMB, [0, 6], [2.8, 2.5], STILL, 0), (LIMB, [6, 3], [2.5, 2.2], STILL, 0), (LIMB, [3, 2], [2.1, 1.7], STILL, 0), (LIMB, [2, 5], [1.3, 0.6], WALK, 0), (LIMB, [0, 1], [1.6, 0.8], WALK, 0), (LIMB, [3, 4], [1., 0.4], SWING, 0), (LIMB, [0, 8], [2.4, 2.1], STILL, 0), (LIMB, [8, 10], [2., 1.], STILL, 0), (LIMB, [7, 12], [1.1, 0.4], SWING, 0), (HOLE, [9, 9], [0.01, 0.01], STILL, 0)],
        named: &[(0, "Sirius"), (2, "Adhara")],
        talk: ["Good dog.", "it always follows orion.", "Good dog!"],
    },
    Figure {
        name: "GEMINI", what: "the twins", fact: "Castor is six stars that look like one.", hue: GOLD,
        points: &[(113.65, 31.89, 1.6), (116.33, 28.03, 1.2), (99.43, 16.4, 1.9), (110.03, 21.98, 3.5), (100.98, 25.13, 3.1), (107.78, 30.25, 4.4), (103.20, 33.96, 3.6), (95.74, 22.51, 2.9), (93.72, 22.51, 3.3), (106.03, 20.57, 4.), (109.52, 16.54, 3.6), (101.32, 12.9, 3.4), (116.11, 24.4, 3.6), (113.98, 26.9, 4.1), (97.24, 20.21, 4.1), (111.43, 27.8, 3.8)],
        lines: &[(0, 5), (5, 4), (4, 7), (7, 8), (4, 14), (5, 6), (1, 13), (13, 3), (3, 9), (9, 2), (3, 10), (10, 11), (13, 12), (13, 15), (15, 5)],
        parts: &[(LIMB, [5, 15], [0.8, 0.7], STILL, 0), (LIMB, [15, 13], [0.7, 0.8], STILL, 0), (LIMB, [0, 5], [1.1, 1.7], STILL, 0), (LIMB, [5, 4], [1.8, 1.5], STILL, 0), (LIMB, [4, 7], [1.4, 0.9], STILL, 0), (LIMB, [7, 8], [0.9, 0.6], STILL, 0), (LIMB, [4, 14], [1.3, 0.6], STILL, 0), (LIMB, [5, 6], [0.9, 0.5], SWING, 0), (LIMB, [0, 0], [1.5, 1.5], STILL, 0), (LIMB, [1, 13], [1.1, 1.7], STILL, TEAL), (LIMB, [13, 3], [1.8, 1.5], STILL, TEAL), (LIMB, [3, 9], [1.4, 1.1], STILL, TEAL), (LIMB, [9, 2], [1.1, 0.6], STILL, TEAL), (LIMB, [3, 10], [1.3, 0.9], STILL, TEAL), (LIMB, [10, 11], [0.9, 0.6], STILL, TEAL), (LIMB, [13, 12], [0.9, 0.5], SWING, TEAL), (LIMB, [1, 1], [1.5, 1.5], STILL, TEAL)],
        named: &[(0, "Castor"), (1, "Pollux")],
        talk: ["Twins.", "castor alone is six stars.", "Big family."],
    },
    Figure {
        name: "CANCER", what: "the crab", fact: "The faintest of the zodiac. Easy to overlook.", hue: CLAY,
        points: &[(134.62, 11.86, 4.3), (124.13, 9.19, 3.5), (131.17, 18.15, 3.9), (130.82, 21.47, 4.7), (131.67, 28.76, 4.), (136.95, 24., NONE), (124.95, 14.7, NONE), (136.5, 18.6, NONE), (139.8, 18.2, NONE), (125.4, 18.6, NONE), (122.1, 18.2, NONE), (135.3, 15., NONE), (135.3, 12.3, NONE), (133.35, 15., NONE), (133.35, 12.3, NONE), (128.55, 15., NONE), (128.55, 12.3, NONE), (126.6, 15., NONE), (126.6, 12.3, NONE), (134.1, 20.8, NONE), (127.8, 20.8, NONE)],
        lines: &[(4, 3), (3, 2), (2, 0), (2, 1)],
        parts: &[(BOX, [5, 6], [0., 0.], STILL, 0), (LIMB, [7, 8], [1., 1.], SWING, 0), (LIMB, [9, 10], [1., 1.], SWING, 0), (LIMB, [11, 12], [0.7, 0.7], WALK, 0), (LIMB, [13, 14], [0.7, 0.7], WALK, 0), (LIMB, [15, 16], [0.7, 0.7], WALK, 0), (LIMB, [17, 18], [0.7, 0.7], WALK, 0), (HOLE, [19, 19], [0.95, 0.95], STILL, 0), (HOLE, [20, 20], [0.95, 0.95], STILL, 0)],
        named: &[(1, "Altarf"), (0, "Acubens")],
        talk: ["Finally. Me.", "it is a crab.", "Close enough."],
    },
    Figure {
        name: "LEO", what: "the lion", fact: "Its head is a question mark, the wrong way round.", hue: GOLD,
        points: &[(152.09, 11.97, 1.4), (151.83, 16.76, 3.5), (154.99, 19.84, 2.), (154.17, 23.42, 3.4), (148.19, 26.01, 3.9), (146.46, 23.77, 3.), (168.53, 20.52, 2.6), (168.56, 15.43, 3.3), (177.27, 14.57, 2.1), (150., 22.3, NONE), (145.8, 22.6, NONE), (149.25, 5.6, NONE), (156.75, 11.5, NONE), (156., 4.8, NONE), (170.25, 6.6, NONE), (165., 7.5, NONE), (181.5, 18.2, NONE), (145.8, 23.6, NONE), (142.8, 21.4, NONE)],
        lines: &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (2, 6), (6, 8), (8, 7), (7, 0), (6, 7)],
        parts: &[(LIMB, [2, 6], [3.6, 3.1], STILL, 0), (LIMB, [1, 7], [3.6, 3.], STILL, 0), (LIMB, [0, 11], [1.7, 0.9], WALK, 0), (LIMB, [12, 13], [1.7, 0.9], WALK, 0), (LIMB, [7, 14], [2., 1.], WALK, 0), (LIMB, [7, 15], [1.9, 0.9], WALK, 0), (LIMB, [6, 8], [0.8, 0.5], STILL, 0), (LIMB, [8, 16], [0.5, 1.], SWING, CLAY), (LIMB, [9, 9], [4., 4.], STILL, CLAY), (LIMB, [10, 10], [2.3, 2.3], STILL, 0), (LIMB, [10, 18], [1.3, 0.9], STILL, 0), (HOLE, [17, 17], [0.6, 0.6], STILL, 0)],
        named: &[(0, "Regulus"), (8, "Denebola")],
        talk: ["Is it asleep?", "it has lain there for 4000 years.", "So, a cat."],
    },
];

/// What the stars write in between.
const WRITES: [&str; 18] = [
    "same sky, different tabs", "keep looking up", "the light is old, the hello is new", "nobody is late up here", "connect your own dots",
    "rest is part of the work", "we were here before the maps", "one small light is plenty", "good night, world", "no notifications tonight",
    "ask again, we have time", "it is fine not to know", "wish received", "some of us are satellites", "you are made of this, too",
    "there is no deadline up here", "shine at your own pace", "thank you for looking",
];
/// Clawd, when there is nothing to see.
const ALONE: [&str; 16] = [
    "Nice sky. Who maintains it?", "I'd like to report a beautiful night.", "The marshmallow is done. It's very done.",
    "So many dots. So few lines.", "I brought snacks. I ate the snacks.", "That one's a plane. Sorry. Carry on.",
    "If you squint, everything is a duck.", "It's quiet. Even my thoughts whisper.", "The stars don't refresh. I like that.",
    "I wished for more stars. Look.", "Five more minutes. Then five more.", "Is that one new, or am I?",
    "You warm enough in there?", "I lost count at all of them.", "The fire says crackle. I agree.", "My favourite is the one in the middle.",
];

/// The camp: Clawd, the fire, the tub, and the telescope.
const SEAT: V = [-23.4, 4.9, 62.];
const FIRE: V = [-14.3, 4.9, 60.];
const TUB: V = [-5.6, 4.9, 62.];
const SCOPE: V = [4., 4.9, 66.];
const SIZE: f32 = 0.82;
const WOOD: u8 = 1;
const WHALE: [Thing; 12] = [
    (Shape::Tube, [-3.5, 3.5, 0., 2.9, -3.5, 3.5], GOLD, 0.8, WOOD),
    (Shape::Tube, [-3.3, 3.3, 2.9, 3., -3.3, 3.3], TEAL, 1.1, 0),
    (Shape::Ball, [-2.8, 2.8, 1.6, 6.5, -2.7, 2.7], BLUE, 1., 0),
    (Shape::Ball, [-2.2, 2.2, 1.2, 4.3, -2.95, 0.], BLUE, 1.7, 0),
    (Shape::Box, [-1.7, -0.8, 4.2, 5.4, -2.95, -2.], 0, 0., 0),
    (Shape::Box, [0.8, 1.7, 4.2, 5.4, -2.95, -2.], 0, 0., 0),
    (Shape::Ball, [2.5, 3.5, 2.6, 6., 0., 1.], BLUE, 0.9, 0),
    (Shape::Ball, [2.2, 5.2, 5.6, 6.6, 0., 1.], BLUE, 1.1, 0),
    // It has a cap for the night.
    (Shape::Ball, [-1.7, 1.7, 5.5, 7.2, -1.7, 1.7], CLAY, 1.1, 0),
    (Shape::Ball, [-0.4, 2.2, 6.4, 7.8, -0.8, 0.8], CLAY, 1.1, 0),
    (Shape::Ball, [1.8, 2.8, 6.3, 7.3, -0.6, 0.6], SLATE, 1.8, 0),
    (Shape::Tube, [-3.6, 3.6, 2.2, 2.5, -3.6, 3.6], ROCK, 0.9, 0),
];
const TRIPOD: [Thing; 4] = [
    (Shape::Box, [-1.5, -1.2, 0., 4., -0.2, 0.2], ROCK, 0.9, 0),
    (Shape::Box, [1.2, 1.5, 0., 4., -0.2, 0.2], ROCK, 0.9, 0),
    (Shape::Box, [-0.15, 0.15, 0., 4.4, 0.6, 0.9], ROCK, 0.7, 0),
    (Shape::Ball, [-0.7, 0.7, 3.8, 5., -0.7, 0.7], GOLD, 1., 0),
];
const TUBE: [Thing; 3] = [
    (Shape::Tube, [-0.9, 0.9, -2.6, 4., -0.9, 0.9], SLATE, 1., 0),
    (Shape::Tube, [-1.15, 1.15, 3.4, 4.6, -1.15, 1.15], GOLD, 1., 0),
    (Shape::Tube, [-0.55, 0.55, -3.4, -2.6, -0.55, 0.55], GOLD, 1., 0),
];

pub struct Art {
    pub cw: i32,
    pub ch: i32,
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<u16>,
    /// The row at which we look straight ahead, and cells for a length of one at a distance of one.
    level: usize,
    focal: f32,
    /// The ways to the stars, their magnitudes, and hues.
    stars: Vec<(V, f32, u16)>,
    /// Where the sky looks: the ways to the right, up, and to the middle of the constellation.
    view: [V; 3],
    /// Cells for a radian of the sky.
    wide: f32,
    /// The sky, drawn once a second while it rests, and the ground, as the place and the way out of it in each cell.
    sky: Vec<u16>,
    ground: Vec<Option<(V, V)>>,
    /// A fixed random number for each cell.
    grain: Vec<f32>,
    /// Which constellation and which words come first.
    first: i64,
    clock: f64,
    tick: i64,
}

fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// The way to a place in the sky, from its right ascension and declination in degrees.
fn way(a: f32, d: f32) -> V {
    let ((sin, cos), (up, flat)) = (a.to_radians().sin_cos(), d.to_radians().sin_cos());
    [flat * cos, flat * sin, up]
}

/// How high the hill is: flat where the camp is, and it falls away behind it.
fn hill(x: f32, z: f32) -> f32 {
    let camp = smooth(1.4 - ((x + 12.) / 22.).powi(2) - ((z - 62.) / 9.).powi(2));
    let rough = 5. + 1.1 * (noise(x / 17. + 3., z / 13.) - 0.5) + 0.35 * noise(x / 3., z / 3.) + 2.3 * smooth((x.abs() - 24.) / 26.) - 0.009 * (z - 74.).max(0.).powi(2);
    rough * (1. - camp) + 4.9 * camp
}

impl Art {
    pub fn new(width: i32, height: i32, _bar: i32, seed: u64) -> Self {
        let (cw, ch, cols, rows) = art::fine_grid(width, height, LINES, 10);
        let mut rng = Rng(seed | 1);
        let mut art = Self {
            cw,
            ch,
            cols,
            rows,
            cells: vec![cell(b' ', 0); cols * rows],
            level: (rows as f32 * LEVEL) as usize,
            // On a narrow display, less is seen at the sides.
            focal: (cols as f32 * 0.9).max(rows as f32 * 3.2),
            stars: include_str!("stars.txt").lines().filter_map(|l| {
                let v: Vec<f32> = l.split(' ').filter_map(|v| v.parse().ok()).collect();
                let &[a, d, light, color] = &v[..] else { return None };
                Some((way(a, d), light, if color < 0.1 { BLUE } else if color < 0.9 { SLATE } else if color < 1.4 { GOLD } else { CLAY }))
            }).collect(),
            view: [[0.; 3]; 3],
            wide: 1.,
            sky: Vec::new(),
            ground: Vec::new(),
            grain: (0..cols * rows).map(|_| rng.next()).collect(),
            first: (rng.next() * 1000.) as i64,
            clock: 4.,
            tick: -1,
        };
        art.ground = (art.level * cols..rows * cols).map(|i| art.trace(i % cols, i / cols)).collect();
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
        if self.sky.is_empty() || tick % TICKS as i64 == 0 || self.turn().1 > LEAVES {
            (self.view, self.wide) = self.look();
            self.heaven();
            self.hills();
            self.sky.clone_from(&self.cells);
        } else {
            self.cells.copy_from_slice(&self.sky);
        }
        self.falling();
        self.figure();
        self.writes();
        self.land();
        self.pines();
        self.camp();
        self.talk();
    }

    /// The angle something turning at `speed` has reached. Kept small, so it stays exact for weeks.
    fn phase(&self, speed: f64) -> f32 {
        (self.clock * speed % std::f64::consts::TAU) as f32
    }

    /// Which constellation it is, and the seconds since the last one went.
    fn turn(&self) -> (i64, f32) {
        ((self.clock / TURN) as i64, (self.clock % TURN) as f32)
    }

    fn shown(&self) -> &'static Figure {
        Self::at(self.turn().0 + self.first)
    }

    fn at(n: i64) -> &'static Figure {
        &FIGURES[(n % FIGURES.len() as i64) as usize]
    }

    /// Where the sky looks now, and how large it is.
    fn look(&self) -> ([V; 3], f32) {
        let (n, t) = self.turn();
        let middle = |n: i64, t: f32| {
            let mut sum = [0.; 3];
            for &(a, d, _) in Self::at(n + self.first).points {
                // It drifts a little, as the sky does.
                sum = along(sum, way(a + (t - 30.) * 0.05, d), 1.);
            }
            let ahead = unit(sum);
            // North is up, and east is at the left, as we look from the inside.
            let right = unit(cross(ahead, [0., 0., 1.]));
            let up = cross(right, ahead);
            // A tall one has to fit.
            let tall = Self::at(n + self.first).points.iter().map(|p| dot(up, way(p.0, p.1)).abs()).fold(0.25, f32::max);
            (ahead, 0.25 / tall)
        };
        let ((from, small), (to, next)) = (middle(n, t), middle(n + 1, t - TURN as f32));
        let s = smooth((t - LEAVES) / (TURN as f32 - LEAVES - 0.5));
        let angle = dot(from, to).clamp(-1., 1.).acos().max(1e-3);
        let ahead = unit(std::array::from_fn(|k| from[k] * ((1. - s) * angle).sin() + to[k] * (s * angle).sin()));
        let right = unit(cross(ahead, [0., 0., 1.]));
        let wide = (self.rows as f32 * 2.1).min(self.cols as f32 * 0.9) * (small + (next - small) * s);
        ([right, cross(right, ahead), ahead], wide)
    }

    /// The cell where a way into the sky is seen, in half rows, if it's before us.
    fn star(&self, v: V) -> Option<(f32, f32)> {
        let [x, y, z] = self.view.map(|a| dot(a, v));
        let k = 2. / (1. + z) * self.wide;
        (z > -0.2).then_some((PLACE.0 * self.cols as f32 + x * k, PLACE.1 * self.rows as f32 * 2. - y * k))
    }

    /// The cell where a place is seen.
    fn seen(&self, p: V) -> (f32, f32) {
        (self.cols as f32 * 0.5 + p[0] / p[2] * self.focal, self.level as f32 - p[1] / p[2] * self.focal * 0.5)
    }

    /// The same for a place on the ground.
    fn spot(&self, p: V) -> (f32, f32) {
        self.seen([p[0], p[1] - EYE, p[2]])
    }

    /// The way through a cell from our eye. Its length ahead is one.
    fn ray(&self, col: usize, row: usize) -> V {
        [(col as f32 + 0.5 - self.cols as f32 * 0.5) / self.focal, (self.level as f32 - row as f32 - 0.5) * 2. / self.focal, 1.]
    }

    /// Writes one character, if it's on the display.
    fn dot(&mut self, char: u8, x: f32, y: f32, color: u16) {
        if x >= 0. && y >= 0. && x < self.cols as f32 && y < self.rows as f32 {
            self.cells[y as usize * self.cols + x as usize] = cell(char, color);
        }
    }

    /// What is seen of the hill in a cell.
    fn trace(&self, col: usize, row: usize) -> Option<(V, V)> {
        let d = self.ray(col, row);
        let mut z = 22.;
        while z < 110. {
            let p = along([0., EYE, 0.], d, z);
            if p[1] < hill(p[0], z) {
                let e = 0.4;
                return Some((p, unit([hill(p[0] - e, z) - hill(p[0] + e, z), 2. * e, hill(p[0], z - e) - hill(p[0], z + e)])));
            }
            z += 0.25;
        }
        None
    }

    /// The Milky Way, the lines of a map, the stars, and the spark.
    fn heaven(&mut self) {
        // The pole of our galaxy, its middle, and the way at a right angle to both.
        let across = way(192.86, 27.13);
        let far = way(266.4, -28.94);
        let on = cross(across, far);
        let wide = self.wide * 2.;
        let moves = self.turn().1 > LEAVES;
        for row in 0..self.rows {
            for col in 0..self.cols {
                let i = row * self.cols + col;
                let (a, b) = ((col as f32 + 0.5 - PLACE.0 * self.cols as f32) / wide, (PLACE.1 * self.rows as f32 - row as f32 - 0.5) * 2. / wide);
                let q = a * a + b * b;
                let d: V = std::array::from_fn(|k| (self.view[0][k] * 2. * a + self.view[1][k] * 2. * b + self.view[2][k] * (1. - q)) / (1. + q));
                let high = dot(d, across);
                // It is wider and brighter at the middle of the galaxy.
                let near = dot(d, far);
                let band = (-high * high * (34. - 14. * near)).exp() * (0.8 + 0.25 * near);
                let k = if band < 0.06 || row > self.level + 12 { 0. } else {
                    let (x, y) = (near + 2., dot(d, on) + 2.);
                    let fine = if moves { 0.5 } else { noise(x * 31. + 80., y * 31. + high * 30. + 80.) };
                    let dust = noise(x * 13. + 40., y * 13. + high * 12. + 40.) * 0.6 + fine * 0.4;
                    let lane = smooth(((high + 0.05 * (noise(y * 5. + 9., x) - 0.5)).abs() - 0.07 * dust) / 0.03);
                    band * (0.1 + 1.25 * (noise(x * 5. + 20., y * 5. + 20.) * 0.4 + dust * 0.6).powi(2)) * (0.35 + 0.65 * lane)
                };
                self.cells[i] = if k > 0.02 { tone(SKY, if k > 0.26 + 0.1 * self.grain[i] { ROSE } else { VIOLET }, (k * 1.45).min(0.74), self.grain[i]) } else { cell(b' ', 0) };
            }
        }
        let mark = |art: &mut Self, v: V, c: u8, color: u16| {
            if let Some((x, y)) = art.star(v) {
                art.dot(c, x, y * 0.5, color);
            }
        };
        // Each 20 degrees up, and each two hours around.
        for a in 0..120 {
            for d in -3..=3 {
                mark(self, way(a as f32 * 3., d as f32 * 20.), b'.', SLATE + 1);
            }
        }
        for d in -26..=26 {
            for a in 0..12 {
                mark(self, way(a as f32 * 30., d as f32 * 3.), b'.', SLATE + 1);
            }
        }
        for i in 0..self.stars.len() {
            let (v, light, hue) = self.stars[i];
            let dim = if light < 3.5 && hash(i as i64, self.tick / 16) > 0.85 { 1. } else { 0. };
            let (c, shade) = match light + dim { m if m < 0.8 => (b'@', 6), m if m < 2. => (b'*', 6), m if m < 2.9 => (b'*', 5), m if m < 3.6 => (b'+', 5), m if m < 4.3 => (b'+', 4), m if m < 4.8 => (b'\'', 3), _ => (b'.', 3) };
            mark(self, v, c, hue + shade);
        }
        let (cx, cy) = (self.cols as f32 * MOON.0, self.rows as f32 * MOON.1);
        let size = self.cols as f32 / 32.;
        let breath = 1. + 0.04 * self.phase(0.5).sin();
        let turned = self.phase(0.01);
        let reach = (size * 2.6) as i32;
        for dy in -reach / 2..=reach / 2 {
            for dx in -reach..=reach {
                let (x, y) = (dx as f32 / size, dy as f32 * 2. / size);
                let (gap, r) = (spark(x, y, turned, breath).0, x.hypot(y));
                let (col, row) = ((cx as i32 + dx) as f32, (cy as i32 + dy) as f32);
                let own = hash(i64::from(dx), i64::from(dy));
                let k = if gap < 0.05 { 1.02 - 0.3 * r } else { 0.42 * (1. - r / 2.6).max(0.).powi(2) + 0.16 * (-gap * 5.).exp() };
                if k > 0.1 {
                    let c = tone(if gap < 0.05 { SOLID } else { SKY }, if gap < 0.05 && r < 0.6 { GOLD } else { CLAY }, k, own);
                    self.dot((c & 127) as u8, col, row, c >> 7);
                }
            }
        }
    }

    /// Mountains far away, with a light in one place.
    fn hills(&mut self) {
        for col in 0..self.cols {
            let x = (col as f32 - self.cols as f32 * 0.5) / self.focal;
            for (layer, tall, wide, hue) in [(0., 0.085, 3.1, VIOLET), (30., 0.05, 5.3, SLATE)] {
                let high = tall * (0.35 + noise(x * wide + 20. + layer, layer) * 0.9 + 0.25 * noise(x * wide * 4. + 20., layer + 7.)) * self.focal * 0.5;
                let top = (self.level as f32 + 3. - high) as usize;
                for row in top..self.rows {
                    let i = row * self.cols + col;
                    let k = if row == top { 0.3 } else { (0.17 - 0.012 * (row - top) as f32).max(0.) };
                    self.cells[i] = tone(SOLID, hue, k, self.grain[i]);
                }
            }
        }
        let (x, y) = (self.cols as f32 * 0.79, self.level as f32 + 1.);
        self.dot(b'#', x, y, GOLD + 4);
        self.dot(b'.', x + 1., y, GOLD + 2);
    }

    /// A falling star, now and then.
    fn falling(&mut self) {
        let (n, t) = ((self.clock / 17.) as i64, (self.clock % 17.) as f32 - 2.);
        if !(0. ..1.6).contains(&t) || hash(n, 1) < 0.25 {
            return;
        }
        let way = if hash(n, 2) < 0.5 { -1. } else { 1. };
        let (x, y) = (self.cols as f32 * (0.15 + 0.7 * hash(n, 3)), self.rows as f32 * (0.05 + 0.25 * hash(n, 4)));
        for s in 0..26 {
            let u = t * 42. - s as f32;
            if (0. ..46.).contains(&u) {
                let light = 6. - s as f32 * 0.24 - (u - 30.).max(0.) * 0.25;
                if light >= 1. {
                    self.dot(if s == 0 { b'*' } else if way > 0. { b'\\' } else { b'/' }, x + way * u, y + u * 0.33, GOLD + light as u16);
                }
            }
        }
    }

    /// The parts of the constellation as they are now. Its stars stay in their places; what has no star may move.
    fn parts(&self, figure: &Figure, places: &[(f32, f32)]) -> Vec<Part> {
        let t = self.turn().1 - MOVES.0;
        let life = smooth(t / 3.) * smooth((MOVES.1 - MOVES.0 - t) / 3.);
        let degree = self.wide * PI / 180.;
        figure.parts.iter().enumerate().map(|(i, &(what, ends, wide, moves, hue))| {
            let [from, mut to] = ends.map(|e| places[e as usize]);
            let beat = t * 1.9 + i as f32 * 1.9;
            let much = life * degree * if figure.points[ends[1] as usize].2 == NONE { 1.5 } else { 0.5 };
            match moves {
                SWING => to = (to.0 + much * (beat * 0.8).sin(), to.1 + much * (beat * 0.8 + 1.).cos()),
                WALK => to = (to.0 + much * (beat * 1.5).sin(), to.1 - much * (beat * 1.5).cos().max(0.)),
                _ => {}
            }
            // A box goes from its left upper corner to the right lower one.
            (what, [from.0, from.1, to.0, to.1, wide[0] * degree, wide[1] * degree], if hue == 0 { figure.hue } else { hue })
        }).collect()
    }

    /// A constellation: first its body, then its lines, its stars, and its names.
    fn figure(&mut self) {
        let (figure, t) = (self.shown(), self.turn().1);
        if t > GONE {
            return;
        }
        let Some(places) = figure.points.iter().map(|p| self.star(way(p.0, p.1))).collect::<Option<Vec<_>>>() else { return };
        let leaves = smooth((GONE - t) / 6.);
        let body = smooth((t - DRAWN[2]) / 6.) * smooth((GONE - 1.5 - t) / 5.);
        if body > 0.02 {
            let parts = self.parts(figure, &places);
            // The cells around all parts.
            let mut area = [f32::MAX, f32::MIN, f32::MAX, f32::MIN];
            for (_, p, _) in &parts {
                for (x, y, r) in [(p[0], p[1], p[4]), (p[2], p[3], p[5])] {
                    area = [area[0].min(x - r - 2.), area[1].max(x + r + 2.), area[2].min(y - r - 3.), area[3].max(y + r + 3.)];
                }
            }
            let cut = |v: f32, most: usize| (v.max(0.) as usize).min(most);
            for row in cut(area[2] * 0.5, self.rows)..cut(area[3] * 0.5, self.rows) {
                for col in cut(area[0], self.cols)..cut(area[1], self.cols) {
                    if let Some((light, hue)) = engrave(&parts, col as f32 + 0.5, row as f32 * 2. + 1.) {
                        let i = row * self.cols + col;
                        // What is nearly gone lets the sky through.
                        if light * body > 0.12 || body > 0.6 {
                            self.cells[i] = tone(INK, hue, light * body, self.grain[i]);
                        }
                    }
                }
            }
        }
        if leaves < 0.25 {
            return;
        }
        for (i, &(a, b)) in figure.lines.iter().enumerate() {
            let (from, to) = (places[a as usize], places[b as usize]);
            let long = (to.0 - from.0).hypot(to.1 - from.1);
            let drawn = smooth((t - DRAWN[1] - i as f32 * 0.3) / 1.2);
            let mark = stroke((to.1 - from.1).atan2(to.0 - from.0));
            for s in 2..((long - 1.) * drawn) as i32 {
                let k = s as f32 / long;
                self.dot(mark, from.0 + (to.0 - from.0) * k, (from.1 + (to.1 - from.1) * k) * 0.5, SLATE + (1.2 + 3.2 * leaves) as u16);
            }
        }
        for (i, (&(_, _, light), &(x, y))) in figure.points.iter().zip(&places).enumerate() {
            if light == NONE || t < DRAWN[0] + i as f32 * 0.2 {
                continue;
            }
            let hue = if light < 2.2 { GOLD } else { SLATE };
            self.dot(if light < 2.2 { b'@' } else { b'*' }, x, y * 0.5, hue + if hash(i as i64, self.tick / 5) > 0.9 { 4 } else { 6 });
            if light < 2.2 {
                self.dot(b'-', x - 1., y * 0.5, GOLD + 3);
                self.dot(b'-', x + 1., y * 0.5, GOLD + 3);
            }
        }
        let typed = |text: &str, from: f32, speed: f32| (((t - from) * speed).max(0.) as usize).min(text.len());
        for &(i, name) in figure.named {
            let (x, y) = places[i as usize];
            put(&mut self.cells, self.cols, &name.as_bytes()[..typed(name, DRAWN[3], 12.)], x as i32 + 3, (y * 0.5) as i32, GOLD + (1. + 4. * leaves) as u16);
        }
        let low = places.iter().map(|p| p.1 * 0.5).fold(0., f32::max);
        let (x, y) = ((self.cols as f32 * PLACE.0) as i32, (low as i32 + 4).min(self.level as i32 - 13));
        let name: String = figure.name.chars().flat_map(|c| [c, ' ']).collect();
        for (k, text, color) in [(0, &name[..], GOLD), (2, figure.what, SLATE), (4, figure.fact, SLATE)] {
            let n = typed(text, DRAWN[3] + k as f32 * 0.8, 20.);
            put(&mut self.cells, self.cols, &text.as_bytes()[..n], x - text.len() as i32 / 2, y + k, color + (1. + 4.4 * leaves) as u16);
        }
    }

    /// Stars come together, are a sentence, and go back.
    fn writes(&mut self) {
        let (n, t) = self.turn();
        let t = (t - 49.).rem_euclid(TURN as f32);
        if t > 21. {
            return;
        }
        let text = WRITES[((n * 5 + self.first) % WRITES.len() as i64) as usize].as_bytes();
        let (cx, cy) = (self.cols as f32 * 0.62, self.rows as f32 * 0.3);
        for (i, &c) in text.iter().enumerate().filter(|c| *c.1 != b' ') {
            let own = |k: i64| hash(i as i64 + n * 64, k);
            let here = smooth((t - 2. * own(91)) / 5.5) * smooth((21. - t - 2. * own(92)) / 5.);
            let dim = smooth(t / 2.) * smooth((21. - t) / 2.);
            let x = cx + (i as f32 - text.len() as f32 / 2.) * 2. + (1. - here) * (own(93) - 0.5) * self.cols as f32 * 0.6;
            let y = cy + (1. - here) * (own(94) - 0.5) * self.rows as f32 * 0.5;
            self.dot(if here > 0.93 { c } else if own(95) > 0.5 { b'*' } else { b'+' }, x, y, if i % 3 == 0 { GOLD } else { SLATE } + (1. + dim * (3. + 2.4 * here)) as u16);
        }
    }

    /// How bright the fire is.
    fn flicker(&self) -> f32 {
        // It changes three times a second, as all the ground changes with it.
        let t = self.tick / 3;
        0.82 + 0.3 * (hash(t, 7) - 0.5) + 0.08 * (t as f32 * 0.9 % TAU).sin()
    }

    /// The hill, in the light of the stars and the fire.
    fn land(&mut self) {
        let (fire, start) = ([FIRE[0], FIRE[1] + 2.4, FIRE[2]], self.level * self.cols);
        let light = self.flicker();
        for i in 0..self.ground.len() {
            let Some((p, n)) = self.ground[i] else { continue };
            let own = self.grain[start + i];
            let to: V = std::array::from_fn(|k| fire[k] - p[k]);
            let d2 = dot(to, to);
            let warm = 1.1 * light * (dot(n, unit(to)) + 0.45).max(0.) / (1. + d2 / 190.);
            let cold = 0.15 + 0.08 * n[1] + 0.06 * own;
            self.cells[start + i] = if own > 0.965 && warm < 0.5 { cell(if own > 0.985 { b'"' } else { b',' }, if warm > 0.15 { GOLD + 3 } else { LEAF + 3 }) } else {
                tone(SOLID, if warm > 0.12 + own * 0.1 { GOLD } else { LEAF }, (warm * 0.85 + cold).min(0.72), own)
            };
        }
    }

    /// Pines at both sides, close to us.
    fn pines(&mut self) {
        let wide = self.cols as f32;
        for (x, tall, foot) in [(0.012, 0.52, 0.98), (0.052, 0.3, 0.97), (0.985, 0.46, 0.98), (0.93, 0.3, 0.93), (0.885, 0.2, 0.9)] {
            let (x, rows, foot) = (x * wide, tall * self.rows as f32, foot * self.rows as f32);
            for r in 0..rows as i32 {
                let u = r as f32 / rows;
                // Branches in steps.
                let step = (r as f32 * 0.37).fract();
                let half = (0.6 + u * rows * 0.5 * (0.62 + 0.38 * step)) * 0.8;
                for dx in -(half as i32)..=half as i32 {
                    let own = hash(i64::from(dx) + (x * 7.) as i64 * 99, i64::from(r));
                    let edge = 1. - dx.abs() as f32 / (half + 1.);
                    // The fire reaches the side that looks at it.
                    let side = if (x < wide * 0.5) == (dx > 0) { 0.13 } else { 0. };
                    let k = 0.2 + 0.16 * own + side * u * (1. - edge * 0.5);
                    self.dot(if dx == 0 && u < 0.1 { b'|' } else if own < 0.2 { b'^' } else if own < 0.6 { if dx < 0 { b'/' } else { b'\\' } } else { b'#' }, x + dx as f32, foot - rows + r as f32, LEAF + (k * 9.) as u16);
                }
            }
        }
    }

    /// Draws solid things that stand at a place, leaning to the left by `lean` and turned by `yaw`.
    fn things(&mut self, parts: &[Thing], at: V, (lean, yaw): (f32, f32), size: f32, reach: f32, base: f32) {
        let (sin, cos) = lean.sin_cos();
        let fire = [FIRE[0], FIRE[1] + 2., FIRE[2] - 2.];
        let light = self.flicker();
        let own = |v: V| turn([v[0] * cos + v[1] * sin, v[1] * cos - v[0] * sin, v[2]], -yaw).map(|c| c / size);
        let eye = [-at[0], EYE - at[1], -at[2]];
        let o = own(eye);
        let (x, y) = self.spot(at);
        let k = reach * size / at[2] * self.focal;
        let cut = |v: f32, most: usize| (v.max(0.) as usize).min(most);
        for row in cut(y - k * 0.5, self.rows)..cut(y + k * 0.25, self.rows) {
            for col in cut(x - k, self.cols)..cut(x + k, self.cols) {
                let d = self.ray(col, row);
                let Some((t, n, part)) = meet(parts.iter(), o, own(d)) else { continue };
                let p = along([0., EYE, 0.], d, t);
                // The feet are behind the grass if the hill is before them.
                let i = row * self.cols + col;
                if i >= self.level * self.cols && self.ground[i - self.level * self.cols].is_some_and(|g| g.0[2] < t - 1.5) {
                    continue;
                }
                let n = turn(n, yaw);
                let n = [n[0] * cos - n[1] * sin, n[1] * cos + n[0] * sin, n[2]];
                let to: V = std::array::from_fn(|k| fire[k] - p[k]);
                let warm = light * (dot(n, unit(to)) + 0.2).max(0.) / (1. + dot(to, to) / 160.);
                let plank = if part.4 == WOOD && ((n[0].atan2(-n[2]) * 5.).rem_euclid(1.) < 0.16) { 0.5 } else { 1. };
                self.cells[i] = if part.2 == 0 { cell(b' ', 0) } else { tone(SOLID, part.2, ((base + 0.1 * n[1].max(0.) + 0.75 * warm) * part.3 * plank).clamp(0.14, 1.), self.grain[i]) };
            }
        }
    }

    /// The fire, and who sits there.
    fn camp(&mut self) {
        self.things(&TRIPOD, SCOPE, (0., 0.2), 0.8, 8., 0.2);
        self.things(&TUBE, [SCOPE[0], SCOPE[1] + 3.8, SCOPE[2]], (-0.75, 0.), 0.8, 7., 0.22);
        let (t, says) = (self.turn().1, self.says());
        let watches = (DRAWN[0]..GONE).contains(&t);
        // They look up to the right when there is something, and else into the fire or at each other.
        let yaw = (0..8).map(|back| {
            let s = (self.clock - f64::from(back) * 0.13).max(0.);
            if (DRAWN[0]..GONE).contains(&((s % TURN) as f32)) { -0.35 } else { [-0.6, -0.1, -0.4][((s / 5.) as usize) % 3] }
        }).sum::<f32>() / 8.;
        let points = if says.is_some_and(|s| !s.0) { 2.2 + 0.4 * self.phase(5.).sin() } else { 0.2 };
        let crab = art::crab(CLAY, (0.2, points), None, self.clock % 5.3 < 0.2);
        self.things(&crab, SEAT, (if watches { 0.2 } else { 0.05 }, yaw), SIZE, 10., 0.4);
        let bob = 0.18 * self.phase(0.9).sin();
        let blink = self.clock % 6.7 < 0.25;
        let whale: Vec<Thing> = WHALE.iter().enumerate().map(|(i, &(shape, mut b, hue, light, what))| {
            if (2..11).contains(&i) {
                b[2] += bob;
                b[3] += bob;
            }
            if blink && (i == 4 || i == 5) {
                b[3] = b[2] + 0.2;
            }
            (shape, b, hue, light, what)
        }).collect();
        self.things(&whale, TUB, (if watches { 0.1 } else { 0. }, if watches { -0.25 } else { 0.35 }), 0.84, 10., 0.48);
        self.flames();
        // A cup of something warm.
        let (x, y) = self.spot([SEAT[0] + 5., SEAT[1], SEAT[2] - 3.]);
        self.dot(b'[', x, y, SLATE + 4);
        self.dot(b'#', x + 1., y, SLATE + 5);
        self.dot(b']', x + 2., y, SLATE + 4);
        self.dot(if self.tick / 6 % 2 == 0 { b'(' } else { b')' }, x + 1., y - 1., SLATE + 2);
    }

    fn flames(&mut self) {
        let (x, y) = self.spot(FIRE);
        let (k, t) = (self.cols as f32 / 384., (self.clock * 2.2 % 4096.) as f32);
        for (dx, c) in (-6i32..=6).zip(b"=\\==#==#==/==") {
            self.dot(*c, x + dx as f32 * k, y, CLAY + 2 + (hash(i64::from(dx), self.tick / 4) * 2.4) as u16);
        }
        let wide = (9. * k) as i32;
        for dx in -wide..=wide {
            let u = dx as f32 / (wide as f32 + 1.);
            let high = 15. * k * (1. - u * u) * (0.3 + 1.1 * noise(dx as f32 * 0.5 + 40., t));
            for dy in 0..high as i32 {
                let v = dy as f32 / high + 0.35 * u.abs();
                let (c, hue) = match v { v if v < 0.3 => (b'@', GOLD + 6), v if v < 0.5 => (b'#', GOLD + 5), v if v < 0.72 => (b'*', CLAY + 5), v if v < 0.95 => (b'+', CLAY + 4), _ => (b'\'', CLAY + 3) };
                self.dot(c, x + dx as f32, y - 1. - dy as f32, hue);
            }
        }
        // Sparks that rise, and may well become stars.
        for i in 0..14i64 {
            let life = self.clock / f64::from(5. + 4. * hash(i, 21)) + f64::from(hash(i, 22));
            let (n, u) = (life as i64, (life % 1.) as f32);
            let sway = (u * 9. + i as f32).sin() * (1. + 5. * u) + (hash(i, n + 23) - 0.3) * 26. * u;
            if hash(i, n + 24) < 0.75 && u > 0.03 {
                self.dot(if u < 0.35 { b'*' } else { b'.' }, x + sway * k, y - 8. * k - u * self.rows as f32 * 0.42, if u < 0.5 { CLAY + 5 } else { CLAY + 3 } - u16::from(u > 0.8));
            }
        }
    }

    /// If it's the whale who talks, what is said, and for how long already.
    fn says(&self) -> Option<(bool, &'static str, f32)> {
        let (n, t) = self.turn();
        let s = t - 22.;
        let i = (s / (LINE + 0.6)).floor();
        if s >= 0. && i < 3. {
            let s = s - i * (LINE + 0.6);
            return (s < LINE).then_some((i == 1., self.shown().talk[i as usize], s));
        }
        let s = t - 59.;
        (0. ..LINE).contains(&s).then(|| (false, ALONE[((n * 3 + self.first) % ALONE.len() as i64) as usize], s))
    }

    fn talk(&mut self) {
        let Some((whale, text, t)) = self.says() else { return };
        let n = ((t * 22.) as usize).min(text.len());
        if n == 0 {
            return;
        }
        let (at, color) = if whale { ([TUB[0], TUB[1] + 7.6, TUB[2]], BLUE + 5) } else { ([SEAT[0], SEAT[1] + 6.4, SEAT[2]], GOLD + 6) };
        let (x, y) = self.spot(at);
        say(&mut self.cells, self.cols, text, n, x as i32 - text.len() as i32 / 2, y as i32, color);
    }
}

/// The body of a constellation at a place of its sheet, as on an old map: how light it is, and its hue.
fn engrave(parts: &[Part], x: f32, y: f32) -> Option<(f32, u16)> {
    let mut best: Option<(f32, u16)> = None;
    for &(what, p, hue) in parts {
        if what == BOX {
            let edge = (x - p[0]).min(p[2] - x).min((y - p[1]).min(p[3] - y));
            if edge > 0. {
                let lit = if y - p[1] < 3. || x - p[0] < 2. { 0.6 } else if p[3] - y < 3. || p[2] - x < 2. { 0.3 } else { 0.44 };
                best = Some((lit, hue));
            }
            continue;
        }
        let (dx, dy) = (p[2] - p[0], p[3] - p[1]);
        let k = (((x - p[0]) * dx + (y - p[1]) * dy) / (dx * dx + dy * dy).max(1e-3)).clamp(0., 1.);
        let r = p[4] + (p[5] - p[4]) * k;
        let (u, v) = ((x - p[0] - dx * k) / r, (y - p[1] - dy * k) / r);
        let d = u * u + v * v;
        if d < 1. {
            // Round, lit from above at the left, with a clear edge. Later parts lie over those before.
            let up = (1. - d).sqrt();
            let lit = (-0.5 * u - 0.62 * v + 0.6 * up).max(0.);
            best = if what == HOLE { Some((0., 0)) } else { Some((0.22 + 0.5 * lit + if d > 0.72 { 0.1 } else { 0. }, hue)) };
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_night_stays_in_range() {
        for (w, h) in [(1920, 1080), (1366, 768), (100, 100), (3840, 2160)] {
            let mut art = Art::new(w, h, 48, 42);
            let (mut names, mut words) = (std::collections::HashSet::new(), std::collections::HashSet::new());
            for i in 0..if w == 1366 { 4_600 } else { 280 } {
                art.step(0.25);
                assert!(art.cells.iter().all(|&c| (32..127).contains(&(c & 127)) && usize::from(c >> 7) < COLORS.len()), "{i}");
                names.insert(art.shown().name);
                words.extend(art.says().map(|s| s.1));
            }
            assert!(w != 1366 || names.len() == FIGURES.len() && words.len() > 55, "{} {}", names.len(), words.len());
        }
    }

    #[test]
    fn constellations_are_made_of_real_stars() {
        let art = Art::new(100, 100, 48, 42);
        for f in &FIGURES {
            // All but Mira, which is too dark most of the time.
            for p in f.points.iter().filter(|p| p.2 != NONE && p.0 != 34.84) {
                assert!(art.stars.iter().any(|s| dot(s.0, way(p.0, p.1)) > 0.999_999 && (s.1 - p.2).abs() < 0.2), "{} {p:?}", f.name);
            }
        }
    }

    #[test]
    fn lines_are_short() {
        assert!(ALONE.iter().chain(&WRITES).chain(FIGURES.iter().flat_map(|f| f.talk.iter().chain([&f.fact, &f.name]))).all(|t| t.is_ascii() && t.len() <= 56));
    }
}
