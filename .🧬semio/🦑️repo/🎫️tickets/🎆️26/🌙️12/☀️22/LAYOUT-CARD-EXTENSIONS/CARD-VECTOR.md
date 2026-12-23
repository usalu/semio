# Card kind `vector`

Folder: `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🔨️modules/🃏️card/🧩️extensions/📐️vector/`. Crate `semio-s-artifact-layout-card-vector`,
only dependency is the contract crate. Registered in `L/Cargo.toml` `members`, the registry `Cargo.toml` and the registry row.

## Behaviour

- Fields `source`, `fit` (contain, cover, stretch), `recolor`, `color`, `background`, `opacity`; media `image/svg+xml` (`.svg`).
- Typed source wins over the linked file. Neither gives an empty drawing (plus background) and the warning `vector.empty`.
- Recolor replaces every paint's RGB and multiplies its alpha by the colour's alpha. Opacity applies to drawing and background.
- Refused: `vector.not-svg`, `vector.syntax`, `vector.encoding`, `vector.compressed` (svgz), `vector.too-large` (asset over 8 MiB).
- Bounds: 20 000 elements, nesting 64, `use` depth 16, 50 000 visits, 400 000 segments, entity text 1 MiB (`vector.limit`).
- Beyond the brief: `symbol`, nested `svg`, `switch`, `a`, `tspan`, `hsl()`, `paint-order`, simple style sheet selectors
  (type, `.class`, `#id`), internal DTD entities, UTF-16 files.

## Reuse check

`stdio/svg` and `stdio/xml` have readers and path parsers, but their crates pull in the kernel, plugin, pack, schema and job
crates (about 40 dependencies). `flow/draw` geometry is the same. The kind therefore has its own reader and parsers.

## Tested (rustc nightly-2026-07-20 alone, bun 1.4.2, macOS arm64)

- `card-tests.sh 📐️vector`: contract 6/6, vector 11/11 (card laws on 25 fixtures with preview tolerance 0, warnings, closed forms,
  fields, text placement with box glyphs, refusals, hostile input including truncation of every fixture, progress and partials).
- `🧪️tests/🟦️.ts` with `SEMIO_CARD_SVG`: librsvg (sharp) renders the written SVG like the original for 22 fixtures
  (mean channel error < 0.004, share of clearly different channels < 0.004).
- `C/🧪️tests/🟦️.ts` with the same folder: 4/4 (librsvg and Skia agree on every written SVG).
- `cargo metadata --no-deps` on the Layout workspace lists the crate and the registry dependency.
- Timing, release: 10 000 stroked and filled paths (778 kB) in 13 ms, longest turn of 256 units 0.7 ms.

## Not tested

- No `cargo test` or clippy (no clippy driver in this toolchain; no cargo build to spare memory). The crate compiles with rustc
  with no warnings under `rust_2018_idioms`, `unused_qualifications`, `unused_lifetimes`, `future_incompatible`.
- The registry tests were not compiled: the `image` kind needs framework crates that rustc alone cannot provide.
- Host integration (editor, engine, exports) and real fonts from `CardServices::outline`.
- `text`, `substitutes` and `tint` fixtures are not compared with librsvg (box glyphs and deliberate substitutes).

## Where librsvg is not the reference

- It ignores `clip-path` on a `clipPath`; the card follows SVG and intersects (checked in Rust).
- With a root size in `pt` and no `viewBox` it scales user units; the card follows CSS (1 unit = 1 px).
- Its default font size is 12; the card uses the CSS 16.

## Limits

- Element `opacity` and the card's `opacity` are `CardNode::Group.alpha`; `tspan` opacity is still applied per run.
- Gradients, patterns, filters, masks, markers, blend modes, images, scripts, animation and external references are not drawn;
  each gives one warning. Bold and italic draw regular because `outline` takes only a family.
