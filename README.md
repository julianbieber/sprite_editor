# bevy_sprite_editor

A desktop editor for sprite atlases, built on Bevy 0.20: one PNG split into
square tiles, painted pixel by pixel from a colour palette. The palette is
either a hand-edited list or a set of generated Oklab ramps, and is saved next
to the image in a `.atlas.json` sidecar.

## Install

Pin the editor in a project with [mise](https://mise.jdx.dev), from the
project's directory:

```bash
mise use "cargo:https://github.com/julianbieber/sprite_editor@tag:v0.1"
```

Every merge to `main` that passes CI is tagged `v0.<n>`; pick the newest from
the repository's tags, or use `@branch:main` to follow `main` instead. This builds it with `cargo` (the first build compiles all of Bevy and takes a
few minutes) and records it in that project's `mise.toml`, so
`bevy_sprite_editor` is on the `PATH` inside the project.

Without mise: `cargo install --git https://github.com/julianbieber/sprite_editor`.

## Usage

```bash
bevy_sprite_editor sprites/hero        # opens hero.png + hero.atlas.json, or starts a new atlas saved there
bevy_sprite_editor --help              # all flags
```

| Input | Action |
|---|---|
| Left click / drag on canvas | Paint with the selected colour |
| Click a swatch | Select that colour |
| Click `palette: …` / `M` | Switch between list and Oklab ramps |
| `Space` | Add a tile on the right |
| `←` `→` / `A` `D` | Scroll one tile |
| `Ctrl+S` | Save |
| Type into the box above a tile | Name that tile |
| Click `export tiles` / `Ctrl+E` | Write each tile as `<file>-<name>.png` beside the atlas |

There is no undo yet.

## Development

```bash
cargo test
cargo run -- path/to/atlas
./tests/test_application.sh   # tests, release build and scripted screenshots
```

`AGENTS.md` is the project spec and the instructions for coding agents,
`VALIDATION.md` the manual test sheet.

## License

MIT — see `LICENSE`.
