//! Draws one moment of a scene as an SVG, on any system:
//! `cargo run --release --example preview -- <scene> [seconds] [seed] > scene.svg`

macro_rules! draw {
    ($scene:ident, $seconds:expr, $seed:expr) => { draw!($scene, $seconds, $seed, ($seconds * 20.) as usize + 1) };
    // In so many steps. One is enough if a scene only goes by its clock.
    ($scene:ident, $seconds:expr, $seed:expr, $steps:expr) => {{
        use claude_ascii::$scene::{Art, COLORS};
        let mut art = Art::new(1920, 1080, 48, $seed);
        for _ in 0..$steps {
            art.step(($seconds + 0.05) / $steps as f32);
        }
        svg(&art.cells, art.cols, art.cw, art.ch, &COLORS);
    }};
}

fn svg(cells: &[u16], cols: usize, cw: i32, ch: i32, colors: &[u32]) {
    let size = cw as f32 / 0.6; // most fixed-width fonts are 0.6 as wide as they are high
    println!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="1920" height="1080" viewBox="0 0 1920 1080">"#);
    println!(r##"<rect width="1920" height="1080" fill="#{:06x}"/>"##, colors[0]);
    println!(r#"<g font-family="Cascadia Mono, DejaVu Sans Mono, monospace" font-size="{size:.2}">"#);
    for (row, line) in cells.chunks(cols).enumerate() {
        let mut x = 0;
        // A run of one colour at a time, without its spaces: each cell has to keep its place.
        for run in line.chunk_by(|a, b| a >> 7 == b >> 7 && (a & 127 == 32) == (b & 127 == 32)) {
            if run[0] & 127 != 32 {
                let text: String = run.iter().map(|c| (c & 127) as u8 as char).collect();
                let text = text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
                println!(r##"<text x="{}" y="{}" textLength="{}" fill="#{:06x}">{text}</text>"##,
                    x * cw as usize, row as i32 * ch + ch * 3 / 4, run.len() * cw as usize, colors[(run[0] >> 7) as usize]);
            }
            x += run.len();
        }
    }
    println!("</g></svg>");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |i: usize, or: f32| args.get(i).and_then(|a| a.parse().ok()).unwrap_or(or);
    let (seconds, seed) = (number(1, 20.), number(2, 42.) as u64);
    match args.first().map(String::as_str) {
        Some("spark") => draw!(art, seconds, seed),
        Some("bonsai") => draw!(bonsai, seconds, seed),
        Some("circuit") => draw!(circuit, seconds, seed),
        Some("fishing") => draw!(fishing, seconds, seed),
        Some("blackhole") => draw!(blackhole, seconds, seed),
        Some("whale") => draw!(whale, seconds, seed),
        Some("city") => draw!(city, seconds, seed),
        Some("railway") => draw!(railway, seconds, seed),
        Some("observatory") => draw!(observatory, seconds, seed),
        Some("island") => draw!(island, seconds, seed),
        Some("house") => draw!(house, seconds, seed),
        Some("aurora") => draw!(aurora, seconds, seed, 1),
        Some("clouds") => draw!(clouds, seconds, seed, 1),
        Some("deep") => draw!(deep, seconds, seed, 1),
        Some("solar") => draw!(solar, seconds, seed, 1),
        Some("starmap") => draw!(starmap, seconds, seed, 1),
        Some("library") => draw!(library, seconds, seed),
        Some("lighthouse") => draw!(lighthouse, seconds, seed),
        Some("limbus") => draw!(limbus, seconds, seed),
        Some("planet") => draw!(planet, seconds, seed),
        _ => {
            eprintln!("which scene? spark, bonsai, circuit, fishing, blackhole, library, whale, city, railway, observatory, island, house, aurora, clouds, deep, solar, starmap, lighthouse, limbus or planet");
            std::process::exit(2);
        }
    }
}
