# Didact

> A language for educational animations — in the spirit of 3Blue1Brown, accessible to everyone, embeddable anywhere.

*[Version française](README.md). The full documentation is in French; this page is a summary in English.*

**Status:** version 1.0.0 (stable language: a file valid in 1.0 stays valid in every 1.x) — 2D and 3D, LaTeX, interactive window, PNG, MP4, HTML and audio export, text-to-speech narration, web player (WebAssembly).

---

## What is Didact?

Didact lets you create educational animations by writing a simple text file. No Python code, no PowerPoint, no build step to MP4.

```
[config]
window : [16:9]
languages : [FR, EN]

[figures]

deffigure mes_axes =
    type   : axes
    origin : (10%, 50%)
    xrange : [0, 10]
    yrange : [-1, 1]

deffigure courbe_sin =
    type  : plot
    expr  : sin(x)
    axes  : mes_axes
    color : red

[timeline]

0.000 => {
    start   : [mes_axes, courbe_sin]
    comment : ["Voici la fonction sinus", "Here is the sine function"]
}

5.000 => {
    anim : [courbe_sin color(to=blue, 1s)]
}
```

The compiler reads this file and opens a window playing the animation, like matplotlib does with plots. Keywords are in English; comments (subtitles and narration) can be in as many languages as you like.

## Why Didact?

| Tool | Limitation |
|---|---|
| Manim | Python code required, not embeddable |
| PowerPoint | Closed, not versionable, not AI-friendly |
| LaTeX Beamer | Static, not animated |
| Canva / Prezi | Closed, not open source |
| **Didact** | Readable text, embeddable, open source, AI-friendly |

Didact files are short and checked before rendering (`--check` reports errors, figures leaving the frame and overlapping texts, also as JSON), which makes them a good target for AI assistants: give them [Readme/REFERENCE.md](Readme/REFERENCE.md) and [Readme/SPEC.md](Readme/SPEC.md).

## Install

Download a ready-to-use program from the [Releases](https://github.com/asomdev-cpu/Didact/releases) page (Linux, Windows, macOS), or build from source:

| Tool | Required? | For |
|---|---|---|
| [Rust](https://rustup.rs) | yes | building Didact |
| ALSA (`libasound2-dev`) + `pkg-config` | yes, **on Linux** | sound (`cpal` crate) |
| [ffmpeg](https://ffmpeg.org) | for `--export mp4` and `--export audio` | video and audio encoding |
| [Pocket TTS](https://github.com/kyutai-labs/pocket-tts) or another TTS program | for `--voice` | see `didact-voix.txt` |
| `wasm32-unknown-unknown` target + `wasm-bindgen-cli` | for the web player and `--export html` | see [Readme/WEB.md](Readme/WEB.md) |

```bash
cargo build
cargo run -- exemple.dct          # opens the window
cargo run -- exemple.dct --check  # checks the file without opening it
cargo test
```

Exports:

```bash
cargo run --release -- course.dct --export mp4            # video (needs ffmpeg)
cargo run --release -- course.dct --export mp4 --lang EN  # English subtitles → course_EN.mp4
cargo run --release -- course.dct --export html           # standalone web page
cargo run --release -- course.dct --voice                 # comments read aloud by a TTS voice
cargo run --release -- course.dct --export audio          # sound only, as MP3 ("podcast")
cargo run --release -- course.dct --review                # teaching review: pacing, reading speed, dead time
```

All options: `cargo run -- --help`.

## Documentation (in French)

| Document | For |
|---|---|
| [REFERENCE.md](Readme/REFERENCE.md) | Everyone (and AIs): the whole language on one page |
| [SPEC.md](Readme/SPEC.md) | Authors: the complete reference for writing `.dct` files |
| [ARCHITECTURE.md](Readme/ARCHITECTURE.md) | Developers: how the compiler works |
| [DECISIONS.md](Readme/DECISIONS.md) | Everyone: design log, status, roadmap |
| [PEDAGOGIE.md](Readme/PEDAGOGIE.md) | Everyone (and AIs): writing a video that actually teaches; `--review` checks pacing and reading speed |
| [WEB.md](Readme/WEB.md) | Embedding an animation in a web page (`<didact-player>`) |

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Issues and pull requests in English are welcome.

## License

MIT — see [LICENSE](LICENSE).
