# Layout cards: architecture and extension guide

`L` = `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout`, `@` = `L/🏅️standards/🔖️1/🪆️subsets/✳️any`, `C` = `L/🔨️modules/🃏️card`.

## Idea

A card kind is one `CardEntry`: a static descriptor and `open(CardInput) -> Box<dyn CardJob>`. The job turns content, size and
an optional linked asset into one card-local `CardDrawing` (paths, RGBA images, clipped affine groups that fade by `alpha` as one unit; y down, origin top left).

- **Fast preview.** The host caches the drawing by (kind, content, asset hash, size, resolution step) and places it with one affine
  (`placement`). Dragging and turning change six numbers and never run the card. While resizing, the last drawing is scaled until
  the new one is ready; a job's `partial` drawing shows progress.
- **Exact export.** PDF, SVG, PNG, DXF and DWG all encode the same drawing through `flatten`. Vector stays vector.
- **Same picture.** `laws::check_case` compares preview and export on a reference raster.

## Document

`Frame` gains exactly one variant, so a new card kind never touches the schema:

```rust
Frame::Card { id, layer_id, bounds, locked, visible, card_kind: String, content: String, link_id: Option<String> }
```

- JSON tag `kind: "card"`; keys `id, layerId, bounds, locked, visible, cardKind, content, linkId`.
- `content` is the canonical text of `CardContent` (see `C/📝️content/🦀️.rs`, twin `C/🟦️.ts`). The schema crate depends on the
  contract crate only and checks syntax and canonicality; the editor checks fields against the registry.
- An unknown `cardKind` stays in the document, paints a neutral placeholder and gives a preflight error. It never becomes a Rect.
- One mutation `update-card-frame { frame id, content?, linkId? }`, modelled on `📑️update-text-frame`. Move, resize, rotate, flags,
  layer and delete reuse the frame mutations.

## Host work

| Part | Scope |
|---|---|
| B | `Frame::Card` through schema, validation, diff, retained diff, snapshot, SQLite, proto, GraphQL, grammars, JSON schemas, TS twins, mutation |
| C | Engine: card cache, canvas preview nodes with `transform`, export adapters for PDF/SVG/PNG/DXF/DWG, DXF/DWG commands, rotated images without PNG re-encode |
| D | Editor: catalogue from `entries()`, add-frame, inspector from the descriptor's fields, preflight, clipboard, labels, context menu, hub twin |

## Writing a card kind

The reference is `C/🧩️extensions/🔷️shape`. A kind owns only its folder `C/🧩️extensions/<emoji><kind>/`:

    🦀️.rs                         DESCRIPTOR, ENTRY and the job
    📦️packages/🦀️rust/Cargo.toml  crate semio-s-artifact-layout-card-<kind>
    🧫️fixtures/🔣️cases.json       flat JSON: case name -> content text
    🧪️tests/🦀️.rs                 check_entry, check_case per fixture, check_refused, closed-form checks
    🧪️tests/🟦️.ts                 comparison with a third-party library

Then three one-line registrations: `L/Cargo.toml` `members`, the registry's `Cargo.toml` dependency, and one row in
`C/📇️registry/🦀️.rs`. Re-read each file right before the edit; other sessions edit the same lists.

Rules:

1. Pure and deterministic: no clock, random, file, network or thread. Same input, same drawing.
2. `step` spends about `budget.units` units of work and always advances; the result must not depend on the turn size. Show a
   `partial` when it helps. Never panic on user content or asset bytes: return `Refused` or an issue, in English and German.
3. Prefer paths. Use `CardImage` only for truly sampled content, at `pixels_per_unit`, with a bounded pixel count.
4. Text goes through `CardServices::outline`; handle `None`.
5. Stay inside `size`, or clip with a group.
6. No external runtime libraries. Reuse framework crates only when their dependency tree is small; third-party libraries are test
   oracles only.
7. If the contract itself lacks something, do not fork it: say so to the coordinator with a concrete proposal.

Fast loop, without cargo (seconds, about 200 MB):

    T/card-tests.sh <emoji><kind>        # T = this ticket folder; writes one SVG per case when the test does

`SEMIO_CARD_SVG=<folder> bun test C/🧪️tests/🟦️.ts` then checks that librsvg and Skia render every written SVG alike. bun lives
in `~/Library/Caches/semio/runtimes/bun/*/bun`. Render an SVG to PNG with sharp and look at it before calling a kind done.
