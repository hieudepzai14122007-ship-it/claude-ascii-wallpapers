# Claude ASCII wallpapers

Live wallpapers for Windows made only of characters, on one theme: **ASCII and Claude**. Rust, plain
GDI, one small program per wallpaper. [frame-rust](https://github.com/aliumutidiz/frame-rust) puts the
window behind the desktop icons. [README.md](README.md) shows the ones there are.

The usual request here is "make another wallpaper", often from a phone, in a cloud session on Linux.
Everything needed for that is below. Answer in the language the user writes in.

## Making a wallpaper

Have one clear idea and build it; don't ask the user to choose between options unless they want to.
Then show them the picture. For a scene called `NAME`:

1. **`src/NAME.rs`**: copy the shape of `src/planet.rs`. It has to offer
   `COLORS: [u32; N]` (0xRRGGBB, the background first) and an `Art` with the public fields
   `cw, ch, cols, rows, cells`, plus `Art::new(width, height, bar, seed)` and `step(dt)`, which moves
   on by `dt` seconds and fills `cells`. Borrow from `src/art.rs`: `grid`, `put`, `cell`, `clawd`,
   `spark`, `stroke`, `Rng`, `THOUGHTS`, `say` (a line of speech), and for 3D `Thing`, `meet` and `crab` (Clawd as boxes).
2. **`src/lib.rs`**: `pub mod NAME;`
3. **`src/main.rs`**: a `use` line behind `feature = "NAME"`, and `NAME` in the `not(any(...))` above it.
4. **`Cargo.toml`**: `NAME = []` under `[features]`.
5. **`examples/preview.rs`**: a line in `main`, and the name in the message.
6. **`wallpapers/NAME/project.json`**: `title`, `description`, `"type": "application"`,
   `"file": "claude-NAME.exe"`, `"preview": "preview.png"`. The folder name must be the feature name;
   `build.ps1` goes by the folders.
7. **`wallpapers/NAME/preview.png`**: 960 wide, from the preview below, at a good moment.
8. **`README.md`**: a cell in the table with the picture.
9. A test like the ones at the end of each scene: several display sizes (100x100 too), long enough to
   go through every state, every cell in range.

## Checking it, without Windows

```sh
cargo test --release --lib                                   # every scene
cargo run --release --example preview -- NAME 40 > /tmp/a.svg   # after 40 seconds; a third number is the seed
rsvg-convert -w 960 /tmp/a.svg -o /tmp/a.png                 # apt install librsvg2-bin fonts-dejavu-core
rustup target add x86_64-pc-windows-msvc
cargo check --target x86_64-pc-windows-msvc --features NAME  # main.rs, which is Windows only
```

If there's no `rsvg-convert`, any browser can take a picture of the SVG. **Look at the pictures**, at
several moments and seeds, and fix what looks off, before calling it done. Then send the user one or
two of them.

The program can't be linked or run on Linux. CI builds every wallpaper on Windows and keeps them as
the `wallpapers` artifact of the run. How it looks behind the icons, and what it costs, can only be
seen on the user's PC: say so rather than claiming it was tried.

To get it on the PC, once the branch is merged, in the folder of this repo:

```powershell
git pull
powershell -ExecutionPolicy Bypass -File build.ps1 -Install
```

It then shows up in frame-rust and in the gallery of the user's [rbar](https://github.com/hieudepzai14122007-ship-it/rbar)
(Alt+E).

## What makes a good one

- **Calm and alive.** It sits behind icons all day: a dark background, most of the screen quiet, one
  strong subject. Slow movement, with a small surprise now and then (a catch on the line, a hop, a
  falling star).
- **Claude is in it.** The spark (12 uneven rays, `spark()`) as something in the scene: a moon, a sun,
  a storm. Clawd, the little crab-like block creature (`clawd()`), doing something. Short, dry, warm
  lines in Clawd's voice: "Is that storm... me?", "Empty. Classic."
- **Colours:** clay `d97757` and cream `f3e9dc` for what matters, on a near-black that isn't blue, plus
  a few muted ones the scene needs. Dim things are dim: at most one or two bright spots.
- **A new idea each time**, not a variation. Done: the spark itself, fishing at night, a bonsai through
  the seasons, a ringed planet, a lighthouse whose light makes the fog readable,
  and, off the theme because it was asked for, Limbus Company (Dante's clock and the bus);
  a circuit board where a wave goes through a diode, an op-amp and a transistor to a lamp;
  an endless library with Clawd on a ladder; a black hole that bends its ring of text;
  Clawd's submarine and DeepSeek's whale (`src/whale.rs`: a solid body from points on its skin);
  a city of files where Claude Code fixes a bug (`src/city.rs`: only a few houses have readable code);
  a railway that is a git graph, with pull requests as trains (`src/railway.rs`: boxes and lines in
  perspective, and a moving lamp on a still view);
  an observatory from the inside, where what is found lights the room (`src/observatory.rs`: traced once, its
  galaxies are real orbits; the first version, a dome from outside with a round picture, had "no depth");
  a floating island that turns (`src/island.rs`: a real 3D world of blocks, one ray per cell and one to each light;
  the air knows how far the next block is, so rays jump. Add to it by writing blocks in `World::new`;
  its characters are smaller, with `fine_grid`, which the user asked for to see the shapes better);
  a dollhouse without its front wall (`src/house.rs`: boxes, balls and tubes in tables, one per room. The cut stays still and
  only what is behind it shifts; rays are traced again only while we move, and shadows are remembered);
  a lake under northern lights, without a word, as "something more ambient" was asked for (`src/aurora.rs`: a curtain is a
  curve over the ground, and its folds add up by themselves. The sky is made of upright characters, the water of flat ones);
  a balloon over a sea of clouds (`src/clouds.rs`: hills from a tile of round puffs, walked over column by column, half of
  the columns in each step. The user wanted random words in it, as in the others: talk, banners, and clouds made of a word);
  glowing jellyfish in the deep sea (`src/deep.rs`: bells one can see through, as half balls met by a ray, and tentacles that
  are sentences hanging down. The floor is traced once, water and floor are lit twice a second. `tone` in `src/art.rs` is from here on shared);
  a journey through the solar system (`src/solar.rs`: an eye that flies between planets, which are balls met by a ray with a
  skin from noise. While it stays at one, hardly a cell changes, so it's the cheapest; it draws twice as often while it flies);
  the real sky over a campfire (`src/starmap.rs`: made-up constellations came first, and the user wanted real ones. Stars are from
  ESA's Hipparcos catalogue in `src/stars.txt`, a test holds the figures against it, and only points without a star may move).
  Not done, as a start: an aquarium, a clockwork, a city seen through rain.
- **Depth.** The user called a side-on scene "kinda flat". Use real perspective, layers from near to far,
  and light that falls on things. `src/circuit.rs` traces rays once and only lights them anew;
  `src/limbus.rs` has a street that moves, `src/library.rs` a hall.
- **Rich.** Another was "kinda too simple". Several things going on at different distances and speeds,
  with details worth finding.
- **But not cluttered.** The library was "hơi rối" with a book in every cell. Detail belongs close by; far things
  are blocks of one dim colour, and only the subject is bright.
- Leave the bottom 48 pixels at 1080p without anything important (`bar`, the taskbar), and the top left
  not too busy (icons).

## What the user cares about

- **Very little RAM and CPU.** These take about 3 MB and 2 to 6% of one core. That's why it's Rust and
  GDI. Don't move to HTML, a browser, video or GIF: measured here, the same picture took 55 to 60 MB as
  a web page, and as a GIF about 5 times the CPU (frame-rust plays GIFs in a browser).
- **Nothing on hover.** It was asked for to be removed. No mouse, no sound, no network.
- **Two displays**, each deciding for itself: `src/pace.rs` stops the one with a window on it while an
  app is in use, and slows the empty one to 10 frames a second. New scenes get this for free.

## Why the code is the way it is

- `step` gets the time since the last frame, up to 0.25 s, at 10 or 21 frames a second. Never count
  frames. A display can stand still for hours and go on.
- **Drawing is what costs.** `main.rs` keeps the cells on screen and sends only what changed: in bands of 8
  rows, the runs of columns with changes close to each other (`GAP`). So let still things be still: move slow
  things in whole cells, and recompute a background 5 or 6 times a second (`TIDE`, `TICKS`), not every frame.
  One call per cell was tried: 16 ms a frame.
- Angles that grow with time go through `phase()` (an `f64` clock, reduced first), so they stay exact
  for weeks.
- Characters must be printable ASCII (32 to 126): the glyph sheet has nothing else. A cell is
  `color << 7 | char`, and an empty cell is a space, not 0: `main.rs` stops on a 0.
- Cells are twice as high as wide. Lengths across are in cells; halve them going down.
- `WM_SIZE` gives the window its own layer (`WS_EX_LAYERED`) and `app.manifest` names Windows 10/11.
  Without both, it is invisible on the main display of Windows 11.
- No new dependencies; only `windows-sys`.

## Git

Commit to a branch and open a pull request, unless the user says otherwise. Don't commit `.exe` files.
Commit messages: one plain sentence, then why, if it isn't obvious.
