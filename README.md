# Claude ASCII wallpapers

Twenty live wallpapers for Windows, made of nothing but characters. Written in Rust and drawn with
plain GDI: no browser, no video, no GPU code. Each one takes about 3 MB of memory.

They run in [frame-rust](https://github.com/aliumutidiz/frame-rust), which puts them behind the
desktop icons.

| | |
|---|---|
| ![A Claude spark made of characters](wallpapers/spark/preview.png) **Spark**: a turning Claude spark with thoughts drifting out of it, and Clawd wandering below. | ![Clawd in a boat at night](wallpapers/fishing/preview.png) **Clawd Fishing**: Clawd fishes for ideas at night. Sometimes it's a bug, or a sock. |
| ![A blooming bonsai](wallpapers/bonsai/preview.png) **Clawd's Bonsai**: a tree grows, blooms, turns, drops its leaves and is snowed on in five minutes, with a haiku for each season. No two are the same. | ![A planet with a ring](wallpapers/planet/preview.png) **Planet of Thoughts**: a turning planet whose great storm is the Claude spark, with thoughts in its ring. |
| ![A lighthouse in fog](wallpapers/lighthouse/preview.png) **Clawd's Lighthouse**: the fog is made of words, and you can only read them where the light falls. Each turn shows others. | ![A burning clock over a street](wallpapers/limbus/preview.png) **Turn Back the Clock**: Limbus Company fan art. Dante's clock shows your time, with a flame for each Sinner. When one goes out, the clock turns back. |
| ![A circuit board with a lamp](wallpapers/circuit/preview.png) **Small Signal**: a circuit at work. The diode halves the wave, the op-amp makes it bigger, the transistor lights the spark. Live graphs show each part at work, and Clawd explains. | ![A shaft of bookshelves around a bright spark](wallpapers/library/preview.png) **The Infinite Library**: shelves, balconies and bridges without end, lit by the spark. Clawd rolls past on a ladder and takes out a book now and then. |
| ![A black hole with a ring of glowing words](wallpapers/blackhole/preview.png) **Black Hole**: a ring of text bent by real gravity. Things like "one more tab" fall in and are torn apart, the spark passes behind and becomes an arc, and Clawd keeps a safe distance. | ![A large blue whale behind a small submarine](wallpapers/whale/preview.png) **Clawd and the Whale**: Claude meets DeepSeek, as fan art. The whale comes out of the dark, thinks aloud, says one short thing and swims past. Clawd answers. |
| ![A city at night with code in its windows](wallpapers/city/preview.png) **Codebase City**: every building is a file. Clawd gets a prompt in Claude Code, helpers hop over the roofs to the bug, and when the tests pass the city turns green. | ![A train with a bright spark for a lamp waits at a signal at night](wallpapers/railway/preview.png) **The Merge Line**: the tracks are a git graph, and a pull request is a train at a signal: open is green, merged is purple, closed is red. Forks come over the bridge, and Clawd works the levers from Claude Code. |
| ![Inside a dome with a large telescope, under an open roof](wallpapers/observatory/preview.png) **Clawd's Observatory**: inside the dome. It turns, and what the telescope finds next fills the open roof and lights the room: a nebula, two galaxies that meet, the Moon, a bug on the lens, or somebody who looks back. | ![An island of blocks with a house, a blossom tree and a mill, under a spark that is its sun](wallpapers/island/preview.png) **The Floating Island**: a solid little world that turns, with its own sun and moon. Clawd walks around on it, and not everything is on the side you see first. |
| ![A house in the rain with its front wall open, a crab-like creature in each room and a blue whale in the cellar](wallpapers/house/preview.png) **The Cutaway House**: a dollhouse in the rain. One Clawd cooks, one debugs, one sleeps, and DeepSeek's whale has the cellar, which is under water. They talk through a pipe. | ![Northern lights over snowy mountains, mirrored in a lake with a whale, and a crab-like creature on a pier](wallpapers/aurora/preview.png) **Aurora Lake**: the quiet one. The northern lights fold and change colour, and the lake mirrors them. Clawd sits on the pier with a lamp. Nobody says a word. |
| ![A balloon over a sea of clouds at sunset, with a blue whale swimming in them](wallpapers/clouds/preview.png) **Above the Clouds**: Clawd in a balloon, from sunset through a night with a moon to sunrise. It talks to itself and to DeepSeek's whale, a small plane pulls banners, and some clouds are made of a word. | ![A glowing jellyfish with the Claude spark inside, and Clawd on the sea floor with a bowl for a helmet](wallpapers/deep/preview.png) **The Deep**: jellyfish whose tentacles are sentences, letter by letter. Clawd watches from a rock, a fish writes spam on its lure, small lights gather into words, and an old server is still up. |
| ![Earth, Jupiter and the Claude spark as the sun, seen from Clawd's own small planet](wallpapers/solar/preview.png) **The Solar System**: a journey from planet to planet in eleven minutes, with the spark for a sun. Clawd walks on a planet of its own. Comets pull sentences, the stars have silly names, and DeepSeek's whale is a moon of Neptune. | ![Scorpius in the Milky Way, over Clawd and a small whale at a campfire](wallpapers/starmap/preview.png) **The Star Map**: sixteen real constellations at their real places, one after another. Each draws itself, gets a body as on old maps and moves a little, and Clawd and a small whale talk about it at the fire. The stars are those of ESA's Hipparcos catalogue. |

## Install

You need [Rust](https://rustup.rs) with the MSVC toolchain, and frame-rust.

```powershell
powershell -ExecutionPolicy Bypass -File build.ps1 -Install
```

This adds all of them to frame-rust's library. Without `-Install` it only builds them, into
`wallpapers`, and you can import a folder from there.

## When it moves

Each display decides for itself, twice a second:

| | Speed |
|---|---|
| You're on the desktop | about 21 frames a second |
| You're using an app, and this display has no window on it | about 10 frames a second |
| You're using an app, and this display has a window on it | stands still |

Turn off **Pause while an app is in use** in frame-rust, or it stops every display at once.

On a 1366x768 display, that took 2 to 6% of one core of a Ryzen 7 250 while moving.

## Change it

| File | What's in it |
|---|---|
| `src/art.rs` | Spark, and what the scenes share |
| `src/fishing.rs`, `src/bonsai.rs`, `src/planet.rs`, `src/lighthouse.rs`, `src/limbus.rs`, `src/circuit.rs`, `src/library.rs`, `src/blackhole.rs`, `src/whale.rs`, `src/city.rs`, `src/railway.rs`, `src/observatory.rs`, `src/island.rs`, `src/house.rs`, `src/aurora.rs`, `src/clouds.rs`, `src/deep.rs`, `src/solar.rs`, `src/starmap.rs` | The other scenes; words and colours are at the top of each |
| `src/pace.rs` | When it moves, and how fast |
| `src/main.rs` | The window and the drawing |

`cargo test` tests them all. The scenes don't need Windows: `cargo run --example preview -- planet 40`
prints a picture (SVG) of one, 40 seconds in. [CLAUDE.md](CLAUDE.md) says how to add another.

---

[MIT license](LICENSE). A fan project, not made or endorsed by Anthropic. Claude is a trademark of
Anthropic, and the license doesn't cover its name or logo. *Turn Back the Clock* is fan art
of Limbus Company, which belongs to Project Moon; they have nothing to do with it either.
