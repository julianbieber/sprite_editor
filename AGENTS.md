# AGENTS.md

This file provides guidance to coding agents when working with code in this repository.

## What this is

A Bevy 0.20 desktop editor for sprite atlases: one image split into square tiles,
edited pixel by pixel with a colour palette. Single binary crate, no workspace.

The supported workflow is: open a file from a CLI argument, select a palette
colour, click to paint pixels, edit the palette (as a hand-edited list, or as a
set of generated Oklab ramps — a button switches), add tiles on the right, scroll
a wide atlas, name each tile in the box above it, save, and export every tile as
its own `<base>-<name>.png`.
**Undo/redo is deliberately not wired up** — `src/history.rs` is tested and
compiles but nothing calls it (`#[allow(dead_code)]` on the module declaration).
Note that palette edits are therefore not recorded into it either. Zoom and a
file picker are out of scope so far, as is reordering by dragging a swatch —
the arrow buttons do it instead.

Design specs live outside the repo, one `.hmml` per plugin except `tile_labels`:
`~/fun_repos/hobby-mimisbrunnr/notes/bevy_sprite_editor/initial_editor/fixup/`.
This file is also the project spec and `VALIDATION.md` the manual test sheet;
both are kept current, but `src/` wins if they disagree.

## Core Requirements

### Atlas Structure
- **Tile dimensions:** Square, configurable at startup with `--tile-size`
  (default: 8x8 pixels)
- **Initial atlas:** 1 tile
- **Tile growth:** Adding a tile appends one fully transparent tile column on the
  right (grows atlas width by 1 tile)
- **Pixel display:** Each atlas pixel is drawn at `--scale` screen pixels
  (default 32), so an 8x8 tile is 256x256 on screen
- **Storage:** Pixels are row-major over the **whole atlas image**
  (`index = y * width_in_pixels + x`). Tiles are a view concept only.
- **Scrolling:** Horizontal only, by whole tiles, clamped to the atlas bounds

### Colour Palette
- **Capacity:** Unlimited colours
- **Visual representation:** Feathers buttons coloured from the palette, one per
  entry, in a left sidebar
- **Selection:** The active colour carries a white outline
- **Storage:** Palette saved with the atlas, in the JSON sidecar
- **Entry 0 is fully transparent,** so erasing needs no separate tool
- **Initial draw colour:** the first opaque entry (black)
- **Two ways to specify it,** switched by the button at the top of the sidebar
  (or `M`). There is still only one `Palette`; the button chooses what fills it.

#### `list` — the hand-edited palette
- **Editing:** four Feathers colour sliders under the swatches (R, G, B, A) set
  the *selected* entry; `<` and `>` move it one slot, `+` appends an opaque white
  entry and selects it, `-` drops the selected one. The last colour cannot be
  removed — something must stay selected to draw with, and the arrows clamp at
  the ends rather than disabling themselves.
- **Reordering does not repaint anything.** Pixels store colours, not palette
  indices, so a move changes the sidecar's order and nothing else.
- **Not yet implemented:** reordering by dragging a swatch

#### `oklab` — generated ramps
- **A ramp** fixes two of Oklab's three values and sweeps the third over a range
  in a fixed number of steps (2–24). Six numbers instead of a list.
- **Several are live at once,** three by default: a warm and a cool lightness
  ramp to shade with, and one hue sweep. Each gets its own row of swatches.
- **The edited ramp is the one the selected swatch came from,** so clicking a
  swatch in another ramp moves the editor to it. `L`/`a`/`b` choose which value
  sweeps (and reset the range into the new units), `+` duplicates the edited ramp
  and selects it, `-` drops it. The last ramp cannot be removed.
- **The palette is derived,** rewritten from the ramps on every change, so the
  `list` editors are refused here — an edit would be overwritten by the next
  regenerate. The hand-edited palette is parked whole and comes back with its
  selection intact when the mode is switched off.
- **Out-of-gamut colours lose chroma, not hue.** Oklab is wider than sRGB, and
  clipping each channel would collapse the far end of a chroma sweep onto one
  corner colour; the chroma is pulled toward neutral until the colour fits.
- **The ramps go in the sidecar,** so a document reopens in the mode it was
  saved in, on the same ramp, with the same sweep in the sliders. The colours
  they produced are written too, and the hand-edited palette is written parked
  behind them — nothing is lost either way round.

### Drawing
- **Granularity:** Pixel-by-pixel
- **Tools:** Single-pixel pencil. Holding the button and dragging paints a
  continuous line, at most once per pixel entered.
- **Colour source:** the selected palette colour

### Undo/Redo
- **Not wired up.** `src/history.rs` implements and tests a 100-deep action
  stack, but nothing calls it. Reattaching it is a separate task.

### File I/O
- **Format:** PNG + JSON (separate files), format version `1.0`
- **PNG:** the atlas image, same dimensions and pixel order as the document
- **JSON** (`<base>.atlas.json`): version, tile size, atlas dimensions in tiles,
  the palette that was being drawn with, and a `generated` block holding the
  Oklab ramps plus — when they were in charge — the hand-edited palette they
  displaced. `generated` is optional and the version stays `1.0`: the field is
  purely additive, so files written before it still load and builds that predate
  it still read files that have it. `tile_names` is the same: one string per
  tile column, empty for an unnamed tile, padded or cut to the column count on
  load, and absent in older files (every tile unnamed).
- **The ramps are the specification.** On load the generated palette is rebuilt
  from them rather than read back out of the stored colours, so hand-editing the
  JSON's ramps works. Values outside the editor's own limits are clamped on the
  way in, and a file with no ramps falls back to the built-in ones.
- **Opening:** the first positional CLI argument. `demo`, `demo.png` and
  `demo.atlas.json` all name the same document.
- **A missing sidecar is fine** — the PNG loads with the `--tile-size` fallback
  and the built-in palette.
- **An image whose size is not a whole multiple of the tile size is rejected**
  rather than silently padded.
- **Saving** with no path given writes `./untitled.png` + `./untitled.atlas.json`.
- **Exporting** (`export tiles`, `Ctrl+E`) writes each tile column as its own
  PNG beside the atlas, `<base>-<name>.png`, and touches neither the atlas nor
  its sidecar. A name is reduced to letters, digits, `-` and `_`; an unnamed
  tile exports as its column index (`<base>-3.png`); a name already used by an
  earlier tile gets `-2`, `-3`, …. Existing files are overwritten.

### UI Layout

```
+------------------+----------------------------------------------+
|  [export tiles]  | [name 0    ] [name 1    ] [name 2    ] ...   |
|  [palette: list] +----------------------------------------------+
|                  |   Atlas canvas                               |
|  Palette         |   (own camera + viewport, scrolls            |
|  swatches        |    horizontally, tile boundaries drawn)       |
|  (Feathers,      |                                              |
|   one wrapping   |                                              |
|   row per ramp)  |                                              |
|                  |                                              |
|  [<][>][+][-]    |         ... or, in `oklab` mode:  [L][a][b]  |
|  R G B A sliders |                                   [+][-]     |
|                  |                                   L a from   |
|                  |                                   to steps   |
+------------------+----------------------------------------------+
| file* | x,y tile N | #rrggbbaa [sel/count] | mode | WxH tiles   |
+----------------------------------------------------------------+
```

The mode segment is `list`, or `oklab [ramp/count] AXIS from..to xSTEPS` — so a
screenshot of a generated palette names the sweep that produced it.

The canvas camera's `viewport` is fitted each frame to the region the sidebar,
the name band and the status strip leave free, so canvas world space is
independent of the sidebar width. The name band holds one text box per tile,
each placed over its tile from `CanvasView`, so it scrolls with the atlas.

## Commands

```bash
cargo check --all-targets        # fast feedback
cargo test                       # 201 unit tests, in #[cfg(test)] mods inside src/*.rs
cargo test a_wide_atlas          # single test by name
cargo test palette::             # one module
cargo run -- art/demo            # open art/demo.png + art/demo.atlas.json
cargo run -- --help              # flags and script verbs

./tests/test_application.sh      # check + test + release build + four scripted screenshot runs
./tests/shot.sh OUT.png "SCRIPT" [-- EDITOR ARGS]
```

The first build compiles all of Bevy and takes several minutes.

### Seeing a change

Do not ask the user to run the app to find out what a change looks like. The
editor screenshots itself:

```bash
./tests/shot.sh /tmp/shot.png "select 3; paint 2,3; paint 3,3; tile+; scroll+"
```

then `Read` the PNG. Script verbs: `select N`, `paint X,Y`, `tile+[N]`,
`scroll+[N]`, `scroll-[N]`, `color #rrggbb[aa]`, `color+`, `color-`, `move-`,
`move+`, `mode`, `axis L|a|b`, `ramp FIELD VALUE`, `ramp+`, `ramp-`, `save`,
`name N TEXT`, `export`, `wait [N]`; one step per frame. The `color`, `move`, `axis` and `ramp` verbs
stand in for the sidebar's sliders and buttons — a script has no pointer to drag
with — and act on the selected entry (or the ramp it came from), clamping at the
ends exactly as those widgets do. A ramp `FIELD` is `L`, `a`, `b`, `from`, `to`
or `steps`, spelled exactly as the sidebar captions it. The capture
uses Bevy's own `Screenshot` API, so no window manager, focus or `sleep` is
involved and the result is deterministic for a build. `--warmup-frames` (default
30) waits out the window manager's initial resize before the first step, and
`--settle-frames` (default 30) waits for the last edit to reach the screen.
`tests/shot.sh` falls back to `xvfb-run` when `DISPLAY` is unset.

The status strip is deliberately informative so a screenshot is
self-describing — file name, `*` when unsaved, hovered pixel, its tile, the
selected colour as hex, `[selected/count]` for the palette, the palette mode
(and, in `oklab`, which ramp of how many and what it sweeps), and the atlas size.
Read values off it rather than guessing.

### Command Line

```
bevy_sprite_editor [PATH] [options]

  PATH                  document base path; .png / .atlas.json suffixes stripped
  --tile-size N         tile size for a new document (default 8)
  --scale N             screen pixels per atlas pixel (default 32)
  --script "..."        dev harness action script
  --screenshot FILE     capture to FILE once the script finishes, then exit
  --warmup-frames N     frames to wait before the script starts (default 30)
  --settle-frames N     frames to wait before capturing (default 30)
  --help
```

## Architecture

Eight plugins, composed in `main.rs`. Two rules explain most of the layout:

**1. Input never mutates state.** `input.rs` and `dev_harness.rs` only emit
request messages (`PaintPixelRequested`, `SelectColorRequested`,
`AddTileRequested`, `ScrollRequested`, `SaveRequested`,
`SetPaletteColorRequested`, `AddPaletteColorRequested`,
`RemovePaletteColorRequested`, `MovePaletteColorRequested`,
`TogglePaletteModeRequested`, `SetRampRequested`, `AddRampRequested`,
`RemoveRampRequested`, `SetTileNameRequested`, `ExportTilesRequested`);
`document.rs` and
`file_io.rs` are the only places that apply them. This is what makes the
screenshot harness trustworthy — it drives the same messages a human does, so a
passing screenshot cannot hide broken interaction. If you add an interaction, add
a message; do not reach for `ResMut<AtlasDocument>` from an input system.

**2. One coordinate authority.** `canvas_view.rs` owns the only mapping between
screen and atlas space. Everything else asks it.

| Module | Owns |
|---|---|
| `main.rs` | plugin + startup order, the two cameras, `CanvasCamera`/`UiCamera` markers |
| `cli.rs` | argv → `LaunchOptions` (hand-rolled; no clap) |
| `config.rs` | shared constants, colours and small helpers |
| `atlas.rs` | `AtlasDocument` — the pixel grid and one name per tile column |
| `palette.rs` | `Palette` and `PaletteMode`, plus `ColorData`/`PaletteData` serde mirrors |
| `oklab.rs` | `OklabRamp`/`OklabRamps`/`RampField` — the generated palette, and the gamut fit |
| `document.rs` | request messages and the systems that apply them; `DocumentPath` |
| `file_io.rs` | PNG + JSON codec (both palette specifications, tile names), startup load, save and per-tile export on request |
| `canvas_view.rs` | camera viewport fitting, scroll offset, cursor → pixel |
| `canvas_render.rs` | the atlas texture, sprite placement, tile grid |
| `ui_chrome.rs` | Feathers palette sidebar (export button, mode button, swatches, both editors) and status strip |
| `tile_labels.rs` | the name band: one Feathers text input per tile, placed and scrolled from `CanvasView` |
| `input.rs` | keys and mouse → requests |
| `dev_harness.rs` | script → requests → screenshot → exit |
| `history.rs` | undo/redo. Compiles, tested, **unwired** |

### Pixel storage is row-major over the whole image

`AtlasDocument.pixels` is indexed `y * width_in_pixels + x`. Tiles are purely a
*view* concept — they decide where grid lines go and nothing else. This makes the
texture upload and the PNG encode straight copies in both directions.

Consequences worth knowing: `add_tile_to_right` is a splice per row (not an
append), walking rows back to front so earlier insertion points stay valid;
`atlas.rs`'s tests cover exactly that, because it is the one place a silent
corruption could hide. An earlier layout was per-tile-contiguous while the PNG
encoder assumed row-major, which corrupted every atlas wider than one tile.

`set_pixel_at` returns whether anything changed, and `touch()` is the single
place `revision`/`unsaved` move. `revision` is what the renderer diffs against,
so a no-op paint must not bump it. A palette edit changes what a save writes but
no pixel, so it calls `mark_unsaved()` instead — bumping `revision` there would
re-upload the texture on every frame of a slider drag.

### Two cameras, and their order matters

- **Canvas camera** — `order: 0`, `RenderLayers::layer(CANVAS_LAYER)`, clears to
  the background, and its `viewport` is refitted every frame to the window region
  the chrome leaves free.
- **UI camera** — `order: 1`, `ClearColorConfig::None`, `IsDefaultUiCamera`, full
  window, draws bevy_ui over the top.

**Do not flip this order.** Putting the UI camera first and the canvas second
produces an entirely black window — that cost a debugging cycle. The canvas must
be on its own render layer or the full-window UI camera also draws the atlas
across the sidebar. Gizmos are confined to the same layer via
`GizmoConfig::render_layers`.

The viewport is the point of the whole arrangement: `viewport_to_world_2d`
divides by the viewport rect, so canvas world space owes nothing to
`SIDEBAR_WIDTH`. No placement formula outside `canvas_view.rs` should ever
mention it. `Camera.viewport` is in **physical** pixels (multiply by
`window.scale_factor()`); `CanvasView.rect_*` and everything bevy_ui are
**logical**.

### The coordinate contract

`CanvasView` exposes `atlas_left()`, `atlas_top()`, `pixel_scale`, plus
`pixel_world_min()` and `world_to_atlas()`. `canvas_render` places the sprite with
the first three; `track_hovered_pixel` inverts them. `placement_and_hit_testing_are_inverses`
in `canvas_view.rs` is the test that pins this — keep it passing and clicking
cannot drift from drawing. Atlas coordinates are top-left origin; Bevy 2D is
y-up and centre-origin, hence the flip in `atlas_top()`:

```
atlas_left = -rect_size.x / 2 - scroll_x
atlas_top  =  rect_size.y / 2
pixel (x, y) covers [atlas_left + x*scale, ...] x [atlas_top - (y+1)*scale, ...]
```

The canvas sprite is one entity with `Anchor::TOP_LEFT`, so its translation *is*
the atlas origin. Its texture is reuploaded only when `AtlasDocument.revision`
differs from `CanvasTexture.revision`.

### Two ways to specify the palette, one `Palette`

The mode button at the top of the sidebar switches between a hand-edited list and
Oklab ramps. It does **not** introduce a second palette. `oklab` mode rewrites
`Palette.colors` from `OklabRamps` and parks the hand-edited palette whole in
`PaletteMode::stashed`; switching back puts it straight back, selection and all.
Everything downstream — painting, the theme tokens, the swatches, the status
strip, `file_io` — is unaware there are two specifications.

That is what makes the feature cheap, and it buys exactly one obligation:
`apply_palette_edits` **refuses** in `oklab` mode, and drains the requests rather
than leaving them buffered. The colours are derived, so a hand edit would survive
until the next regenerate and then vanish — worse than never applying.

Two things about ramps are worth knowing before touching `oklab.rs`:

- **Out-of-gamut colours lose chroma, not channels.** Oklab is wider than sRGB
  and a chroma sweep runs off the end of it. Clipping each channel would make the
  last few swatches of a ramp identical; `to_srgba_in_gamut` binary-searches the
  chroma down to the gamut boundary instead, keeping hue and lightness.
- **The edited ramp is derived from the selection** (`ramps.ramp_of(selected)`),
  never stored. Clicking a swatch is therefore also how you choose which ramp the
  sliders act on, and there is no second index to keep in step. Every generated
  widget goes through `edited_ramp`.

The sidebar rebuilds on *shape*, not on change, and there are two shapes:
`BuiltSwatchRows` (a row length per ramp — the total is not enough, since two
ramps can trade steps) and `BuiltEditor` (mode, ramp index, and the ramp's axis,
because the axis decides which two values get sliders). Both are resources rather
than `Local`s so `build_chrome` can seed them from `Startup`.

**The sync systems run before the rebuild systems**, and that ordering is load
bearing. Both sides queue commands; a mode switch retunes the sliders it is about
to replace, so a rebuild-then-sync order writes to a despawned entity and panics.

The sidecar carries **both** specifications and which one was live: `palette` is
whatever was being drawn with, and the `generated` block holds the ramps plus,
when they were in charge, the parked hand-edited palette. The parked one's
presence is what records the mode — the same invariant `PaletteMode` keeps, so
the codec cannot encode a state the resource could not hold. The block is
optional and the format version stays `1.0`, because the field is additive in
both directions. On load the generated palette is **rebuilt from the ramps**
rather than read back out of the stored colours, so editing the JSON's ramps by
hand works and `Palette` matches `OklabRamps` from the first frame; anything
outside the editor's limits is clamped by `OklabRamps::sanitised`.

One consequence worth remembering: a ramp edit dirties the document *even in
`list` mode*, because the sidecar stores the ramps whichever mode is live.

### The palette sidebar goes through the Feathers theme

Swatch colours live in `UiTheme` as one `ThemeToken` per palette index
(`ColorPalette::{i}`), each assigned a same-named `SemanticToken` that holds the
colour — Feathers 0.20 resolves a token through that second level — generated at startup from the *loaded* palette by
`install_palette_theme`. There is no hardcoded colour list. The consequence is a
startup ordering constraint, declared in `main.rs` because no single plugin owns
it:

```
seed_document (PreStartup) → DocumentLoad (file_io) → ChromeBuild (ui_chrome)
```

A file's own palette must reach the theme before the swatches spawn. The same
derivation holds at runtime, and the palette is editable, so it costs two
different things:

- **Recolouring** rewrites that entry's token. Feathers repaints every
  `ThemeBackgroundColor` whenever `UiTheme` changes, so the swatch follows and no
  entity is touched. `sync_palette_theme` does this, guarded on
  `palette.is_changed()` — touching `UiTheme` every frame would repaint the whole
  tree every frame.
- **Adding or removing** changes how many tokens exist, which no repaint can
  express, so `rebuild_swatches` despawns the swatches and respawns them. It runs
  *after* the theme sync, since a new swatch reads its token on insert. Both are
  guarded on the palette's length actually changing.

Keeping Feathers here was a deliberate choice by the repo owner over plain
`Node` + `BackgroundColor`. Don't "simplify" it away.

### The chrome roots declare their z-order

The sidebar is full-height and the status strip is full-width, so they overlap in
the bottom-left corner. The strip wins — which is why the sidebar reserves
`STATUS_BAR_HEIGHT` of bottom padding — and both carry an explicit
`GlobalZIndex` (`SIDEBAR_Z` / `STATUS_STRIP_Z`) to say so. The name band in
`tile_labels.rs` is the third root and carries `TILE_NAME_BAND_Z`.

Leave them equal and it still *looks* right, until it doesn't: `ui_stack_system`
stable-sorts roots by `(GlobalZIndex, ZIndex)`, so equal keys fall back to query
iteration order, which is archetype order rather than spawn order. Adding two
buttons inside the sidebar flipped it once and hid the file name behind the
sidebar. If you add another chrome root, give it a z.

### The channel sliders are a view, not a store

The four `FeathersColorSlider`s under the swatches edit the *selected* entry.
They never hold the colour: dragging one emits `SetPaletteColorRequested` with
the **whole** colour it wants, and `sync_channel_sliders` writes the position
back from `Palette` — so even mid-drag the thumb shows what the palette accepted,
not what the pointer asked for. `SliderValue` is an immutable component, so that
write goes through `Commands::insert`, and both it and `SliderBaseColor` are only
written when they actually differ; an unconditional write would count as a change
and make Feathers rebuild every track gradient every frame.

They are RGBA rather than HSL deliberately: that is how a colour is stored and
how the status strip reports it, so the sliders and the hex cannot drift.

`on_channel_dragged`, `on_add_clicked` and `on_remove_clicked` are named
functions rather than closures inside the `bsn!` blocks so the tests can trigger
them on a bare entity — the harness has no pointer, so this is the only part of
the sidebar a screenshot cannot exercise. Note that `ValueChange<T>` is generic:
triggering one in a test with an untyped `0.5` infers `f64` and the `f32`
observer silently never fires.

### Rendering

- The atlas is **one** sprite entity showing a single RGBA8 texture the size of
  the atlas, scaled up with nearest-neighbour sampling
  (`ImagePlugin::default_nearest`). Entity count does not grow with the atlas.
- The texture is reuploaded only when `AtlasDocument.revision` changes.
- The sprite is anchored top-left, so its translation is the atlas origin.
- Tile boundaries are gizmo lines drawn at every multiple of `tile_size`,
  including the far edge of the last tile. A fainter pixel grid is drawn
  underneath when `--scale` is large enough to read.

### Data Models

```rust
struct AtlasDocument {          // Resource
    tile_size: u32,
    width_in_tiles: u32,
    height_in_tiles: u32,       // always 1 in this version
    pixels: Vec<Srgba>,         // row-major over the whole image
    tile_names: Vec<String>,    // one per tile column; empty is unnamed
    revision: u64,              // bumped per accepted mutation
    unsaved: bool,
}

struct Palette {                // Resource
    colors: Vec<Srgba>,
    selected: usize,            // always valid; there is always a draw colour
}

struct PaletteMode {            // Resource
    generated: bool,            // which specification owns `Palette`
    stashed: Option<Palette>,   // the hand-edited one, parked; Some iff generated
}

struct OklabRamp {
    axis: OklabAxis,            // Lightness | A | B — which value sweeps
    lightness: f32,             // all three stored; the swept one is ignored
    a: f32,
    b: f32,
    from: f32,                  // the sweep, in the swept axis' units;
    to: f32,                    //   from > to runs the ramp backwards
    steps: usize,               // clamped to 2..=24
}

struct OklabRamps {             // Resource
    ramps: Vec<OklabRamp>,      // colours concatenated in order *are* the palette
}

struct CanvasView {             // Resource
    scroll_x: f32,              // screen pixels
    pixel_scale: f32,
    rect_min: Vec2,             // canvas region, logical pixels
    rect_size: Vec2,
}
```

#### Edit requests (Bevy 0.20 "messages")

`PaintPixelRequested { x, y }`, `SelectColorRequested { index }`,
`AddTileRequested { tiles }`, `ScrollRequested { tiles }`, `SaveRequested`,
`SetPaletteColorRequested { index, color }`, `AddPaletteColorRequested { color }`,
`RemovePaletteColorRequested { index }`, `MovePaletteColorRequested { from, to }`,
`TogglePaletteModeRequested`, `SetRampRequested { index, ramp }`,
`AddRampRequested`, `RemoveRampRequested { index }`,
`SetTileNameRequested { tile, name }`, `ExportTilesRequested`.

Input systems only emit these; `document.rs` and `file_io.rs` are the only
places that apply them. The dev harness emits the same ones, which is what makes
a screenshot proof that the real path works.

### Outside `src/`

```
tests/shot.sh              # Screenshot the editor after a scripted run
tests/test_application.sh  # check + test + release + scripted screenshots
docs/mml/                  # Superseded pre-implementation notation, kept for reference
docs/work_log/
```

## Conventions

- Every module opens with `//!` docs and, `main.rs` aside, ends with
  `#[cfg(test)] mod tests`.
- `config.rs` is the home for shared constants and colours. Everything in it is
  used; `#[allow(dead_code)]` marks the few items that exist only for `history`
  or the tests, each with a reason. Keep it that way rather than adding a
  crate-level allow.
- Colours are `Srgba` end to end (f32 0.0–1.0); transparent is
  `config::transparent()`, and it is palette entry 0 so erasing needs no tool.
- Bevy 0.20 calls buffered events **messages**: `#[derive(Message)]`,
  `MessageWriter`/`MessageReader`, `app.add_message::<T>()`. `Event` is for
  observers (`On<Activate>`).

### Testing systems

`MinimalPlugins` does not flush message buffers, so
`Messages::<T>::iter_current_update_messages()` accumulates across
`app.update()` calls and assertions on it are misleading. Read messages with a
`MessageReader` in a recording system instead — see `Recorded`/`record` in
`input.rs`'s tests. That is also closer to how a real consumer reads them.

## Key bindings

| Input | Action |
|---|---|
| Left click / drag on canvas | Paint the hovered pixel with the selected colour |
| Left click a swatch | Select that colour |
| Wheel over the swatches | Scroll them, when the palette overflows the sidebar |
| Click `<` / `>` | Move the selected entry one slot; clamps at the ends |
| Drag an R/G/B/A slider | Set that channel of the selected colour |
| Click `+` | Append an opaque white entry and select it |
| Click `-` | Drop the selected entry (refused for the last one) |
| Click `palette: …` / `M` | Switch between the `list` and `oklab` specifications |
| Click `L` / `a` / `b` | Sweep that value in the edited ramp; resets its range |
| Drag a ramp slider | Set one of the edited ramp's six numbers |
| Click `+` / `-` (oklab) | Duplicate the edited ramp and select it / drop it |
| `Space` | Add a tile on the right |
| `Arrow Left` / `A` | Scroll one tile left |
| `Arrow Right` / `D` | Scroll one tile right |
| `Ctrl+S` | Save (to the CLI path, else `./untitled.png`) |
| Type into the box above a tile | Name that tile; plain-key shortcuts are off while a box has focus |
| `Enter` / `Escape` in a name box | Leave the box |
| Click `export tiles` / `Ctrl+E` | Write each tile as `<base>-<name>.png` beside the atlas |

Dragging emits at most one paint per pixel entered, and a whole drag is one
`revision` bump per frame.

Removing a tile, undo and redo have no binding yet.

## Implementation Status

### Working
1. Open a document from a CLI argument (PNG + optional JSON sidecar)
2. Save back to that path, or to `untitled` when none was given
3. Palette sidebar built from the loaded palette; click to select, RGBA sliders
   to recolour the selection, `<` / `>` to reorder, `+` / `-` to add and remove
4. Click and drag to paint pixels
5. Add a tile on the right (`Space`)
6. Scroll horizontally by whole tiles, clamped
7. Tile boundaries and an optional pixel grid
8. Status strip: file, unsaved marker, hovered pixel and tile, selected colour,
   palette mode and edited ramp, atlas size
9. Scripted dev harness with self-capture and exit
10. A second way to specify the palette: Oklab ramps, several at once, switched
    with the sidebar's mode button or `M`
11. Name each tile in the box above it, and export every tile as its own PNG

### Not implemented
1. Undo / redo — `history.rs` exists, tested, unwired, and palette edits are
   not recorded into it
2. Reordering by dragging a swatch — the arrow buttons do it instead
3. Removing a tile (`AtlasDocument::remove_tile_from_right` exists, unbound)
4. Multiple tile rows (`height_in_tiles` is always 1; the storage supports more)
5. Zoom at runtime (`--scale` is startup only)
6. A file picker; paths come from argv
7. A checkerboard behind transparent pixels — they show the flat background, and
   the transparent swatch reads as an empty slot in the sidebar
8. A transparent entry in a generated palette; erasing needs the `list` mode

## Decisions Made

- **Row-major pixel storage over the whole image.** Tile identity is a view
  concern. Makes texture upload and PNG encode straight copies. The previous
  per-tile-contiguous layout disagreed with the PNG encoder and corrupted any
  atlas wider than one tile.
- **All mutation flows through request messages.** Input never writes state, so
  the dev harness exercises the production path.
- **The canvas gets its own camera with a fitted viewport,** so canvas world
  space does not depend on the sidebar width.
- **One texture, not one sprite per pixel.**
- **Feathers for the palette sidebar,** with theme tokens generated per loaded
  palette colour rather than a hardcoded list. Recolouring rewrites a token and
  Feathers repaints the swatch; adding or removing changes how many tokens there
  are, so the swatches are respawned.
- **The channel sliders are RGBA, not HSL,** so what they show and what the
  status strip's hex reports cannot drift, and no colour-space round trip can
  lose a value.
- **The generated palette regenerates into `Palette`,** rather than living
  beside it. Painting, the swatches, the theme, the status strip and the save
  path all stay unaware that there are two specifications; the only code that
  knows is the applier that swaps them. The cost is that a hand edit has to be
  refused while the ramps are in charge.
- **Out-of-gamut Oklab loses chroma, not hue.** Clipping each sRGB channel is
  cheaper but makes the far end of a chroma sweep repeat one corner colour.
- **The edited ramp is derived from the selection,** not stored. Clicking a
  swatch is therefore also how you pick which ramp the sliders act on, and there
  is no second piece of state to keep in step.
- **The sidecar carries both specifications, and which one was live** — the
  presence of the parked palette says so, mirroring `PaletteMode`'s own
  invariant rather than adding a boolean that could contradict it. Saving in one
  mode does not cost you the other.
- **The sliders are a view of the palette,** never a second store: they emit a
  request and read their position back from `Palette`, even mid-drag.
- **Reordering is two arrow buttons, not drag-and-drop.** It reuses the existing
  `Palette::reorder_color`, goes through a request like everything else, and the
  dev harness can drive it — so it is screenshot-testable, which a drag is not.
- **The chrome roots declare their `GlobalZIndex`.** `ui_stack_system`
  stable-sorts roots by z, so equal keys fall back to archetype order; leaving
  them equal let an unrelated widget flip the sidebar over the status strip.
- **Scroll keys:** Arrow Left/Right *and* A/D.
- **Coordinate system:** top-left origin for atlas coordinates.
- **Colour representation:** `Srgba`, with `ColorData`/`PaletteData` mirrors for
  serde.

## Open Questions

- [ ] Should the atlas support multiple tile rows in the UI? (storage already does)
- [ ] Runtime zoom, and should `--scale` then become a starting value only?
- [ ] Where should undo/redo re-enter — a `history` resource fed by the same
      request messages?
- [ ] A checkerboard behind transparent pixels, and how to show the transparent
      swatch as something other than an empty slot

## Dependencies

```toml
[dependencies]
bevy = { version = "0.20", features = ["2d", "bevy_ui", "bevy_feathers"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
image = "0.25"

[dev-dependencies]
tempfile = "3.10"
```
