# 💄️ Layer effects, 2026-12-27

**State: one patch, Rust uncompiled, live source not edited, no cargo run.** 131 files.

- Patch: `features-style-2026-12-27.patch`, SHA-256 `e7fc37bf1cd4c4332a8d194eef0a4eec26a05d20cba4a13b31810e73cce3d7e1`.
- Stack: `port-rust-core`, `features-a`, `features-c`, (`port-rust-d2`), `features-b-2026-12-27.r2` (SHA-256 `2d0d01eefc5fe4129d47dea181eecdd049b138e2860f50f79c6d81c5f774fc91`), then this.
  `patch -F0 --dry-run` is clean with d2 absent, before b and before a. It does **not** apply on the older `features-b-2026-12-27.patch`.
- Shadow: `~/raster-features-style/{base2,new2}` (`rebase.sh` rebuilds both, `verify.sh` checks the stack).

```sh
cd /Users/ueli/Documents/semio && T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END"
for p in port-rust-core features-a-2026-12-27 features-c-2026-12-27 port-rust-d2 features-b-2026-12-27.r2 features-style-2026-12-27; do patch -p1 -F0 -E --no-backup-if-mismatch < "$T/$p.patch" || break; done
```

`-E` removes the unmounted `📌️panels/🔍️inspection/💄️style`, which moved to `📌️panels/💄️style`.

## Done

Drop shadow, inner shadow, outer glow, inner glow, colour overlay, gradient overlay, stroke (`outline`), on pixel and group layers.

| Area | What |
|---|---|
| Model, codecs | `style` on Pixel and Group; record, paged transform, SQLite (6 new tables, Rust and TS), text, grammar, JSON/GraphQL/proto/TS schemas |
| Mutation | `change-layer-style` mounted, binary tag 31, proto field 32, inverse in the cold path and the retained host; layer patch `layerStyle` |
| Commands | `editLayerStyle`, `toggleDropShadow`, `toggleOutline`, `copyLayerStyle`, `pasteLayerStyle`, `clearLayerStyle`; with no layer named they act on the selection |
| Copied style | config `copiedLayerStyle` (JSON text, local only), with its config mutation and inverse |
| Compositor | export edge, retained composite work (phase 8: merge down, merge layers, flatten, PNG and other exports), surface paint (React wasm and native) |
| React region preview | all effects; a gradient runs across the whole layer, not across a tile |
| UI | new "Layer Effects" / "Ebeneneffekte" panel: per-effect switch, members, copy, paste, clear; en and de |

A panel of its own is needed: a document holds 128 UI nodes and seven open effects take about 66.

## Missing or limited

- Effect planes are computed a line at a time, not by tile, and are not cached: every recomposite renders all styled layers again.
- The panel commits on change or blur. There is no preview while dragging, and the native surface does not restyle during a stroke (it does on commit).
- Copying a layer through the system clipboard does not carry its effects. Use copy and paste effects.
- No keyboard shortcuts.
- The styling pass's buffers are dropped on cancel, not retired through the funded close. Check the custody laws.
- The padded planes count against the image extent limit: a very large layer with a wide effect is refused (`raster.style.render-failed`).

## Risks at landing

- **All Rust is uncompiled** (75 changed `.rs` files parse with `rustfmt`).
- `Cargo.lock` files were edited by hand (raster workspace, root and 8 others that hold surface paint). Run `repo dependencies lock` if cargo disagrees.
- Source limits: `editor-commands` is at 261718 of 262144 bytes. `editor-commands-2` has 34 of 32 files: it was at 32 before `features-b.r2` added two (`import-cube`). This patch adds none there.
- Test counts are set for this stack: 73 retained tools, 106 command rows. Any other patch that adds a command must raise them.

## Files shared with parallel patches

Paths are under `✳️any/`.

- **Brush** (`~/raster-features-brush`, 21): `✏️editor/` config `🦀️.rs`, config unit `🟦️.ts`, config schemas (4), `🖥️app`, `🗣️terminology`, wire-and-bridge laws; `🚪️io` binary `borrowed.rs` and its unit test, text mutation grammar and `🦀️.rs`; `🧬️schema` fault notices, mutation `{🦀️.rs,🟦️.ts,🔗️.graphql,🛰️.proto}`, stroke-history test; host `stroke-performance.rs`; surface `🖥️raster-host`. Edits here are a few added lines or one added field each.
- **features-d.r2** (9): config schemas and unit test, select-pixels test, `🖥️app`, terminology, retained commands.
- **eyedropper** (7): config schemas and unit test, terminology, surface `🖥️raster-host`.
- **quickmask**: none.

## Run so far

Node 24 with a `bun:test` shim (`~/raster-features-style/shim`), on the earlier `features-b` base:

| Test | Pass |
|---|---|
| layer-style model / renderer against librsvg | 15 / 19 |
| React region preview (tile equals whole rendering, every effect) | 11 |
| `change-layer-style`, clipboard record, SQLite snapshot | 8, 2, 10 |
| config, mask, protection, adjustment, decoded image, document | 22, 17, 10, 16, 2, 2 |

A sweep of 114 raster TS files compared the stack with and without this patch: 72 exit 0 in both, 41 fail in both under the shim, 1 differed (document schema test, fixed). The panel move and the rebase onto `b.r2` came after; no TS test was rerun since (release build).

## To run after the release build

```sh
C="repo cargo --store=shared --configuration=prototype --"
RA="✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml"
$C check --manifest-path "$RA" --workspace --all-targets
$C check --manifest-path Cargo.toml -p semio-framework-surface-paint-model
$C test --manifest-path Cargo.toml -p semio-framework-pixels-layer-style -p semio-framework-pixels-layer-style-render
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-model
$C test --manifest-path "$RA" --workspace
```

Then, under `bun test` (`S` = the `✳️any` folder):

- `🧰️framework/🔨️modules/🔲️pixels/💄️layer-style/{🧪️tests,🖼️render/🧪️tests}/🟦️.ts`
- `…/🖌️Paint2dHost/✍️editing/🖌️live-stroke/🗺️regions/🧪️tests/🟦️.ts`
- `S/🧬️schema/🧬️mutations/💄️change-layer-style/🧪️tests/🟦️.ts`
- `S/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts`
- `S/✏️editor/{🎚️config/🧪️tests/🔬️unit,💾️document/🧪️tests}/🟦️.ts`
- `S/🧬️schema/🧪️tests/{🎭️mask,🔒️protection}/🟦️.ts`
- `S/🧪️tests/🖨️mutate-raster-1` through `repo test` (new row and Python oracle branch, never run)

Then in a browser: switch each effect on a pixel and a group layer, edit, undo, copy and paste, merge down, export PNG, cancel a flatten of a large styled layer.
