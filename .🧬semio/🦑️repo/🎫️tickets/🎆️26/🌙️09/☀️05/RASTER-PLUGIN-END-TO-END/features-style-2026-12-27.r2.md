# 💄️ Layer effects r2, 2026-12-27

**State: one patch, Rust uncompiled, live source not edited, no cargo run.** 146 files. Replaces r1.

- Patch: `features-style-2026-12-27.r2.patch`, SHA-256 `2c581cc1aa9535598a90269e34c80d677217e29cff28c31a2430a2a2fab712c1`.
- Stack: the candidate of `landing-order-2026-12-27.md` (core, a, c, d.r2, b.r2 `5c8237cd…`, port-ui, stack-fixups, mask-inverse), then this. `port-rust-d2` before it or left out.
- Checked on fresh copies of live with `patch -F0 -E`, with and without d2. All 84 changed `.rs` files parse with `rustfmt`, JSON parses, no path over 256.
- `~/raster-integrated` was not written. Add with `python3 integrate.py --with features-style-2026-12-27.r2.patch@mask-inverse` (not run by me).
- Shadow: `~/raster-features-style/{base3,new3}`.

## Command counts (not edited)

Set them in the fixups of the final stack. This patch adds **6**: `editLayerStyle`, `toggleDropShadow`, `toggleOutline`, `copyLayerStyle`, `pasteLayerStyle`, `clearLayerStyle`.

| Law | Candidate | With this patch |
|---|---|---|
| retained tool ids, publication contracts | 67 | 73 |
| first-step proofs, command rows | 100 | 106 |

## The six gaps

| # | Result |
|---|---|
| 1 Live preview | Sliders for every numeric member, colour pickers for shadow and glow colours. They ride the framework's continuous press: ticks preview, release is one edit, Escape, blur or lost capture leave no trace. Same mechanism in both hosts. Overlay, stroke and gradient colours have alpha and stay text fields. |
| 2 Cache | Rust kernel `🖼️render/🗃️cache`. An untouched styled layer is not rendered. A changed one is rendered once, compared row by row, and only the differing box grown by the effect reach is repainted, in tiles of at least 128. The surface compositor keeps the cache, and lets a pass finish when only styles moved, so a drag does not starve. |
| 3 System clipboard | The geometry record carries `effects` (presence bits and 23 numbers); paste restores them. |
| 4 Cancel | The merge, flatten and export work releases its styling job through the funded close, like the composite job. |
| 5 Keyboard | `mod+alt+c` copies and `mod+alt+b` pastes effects (`mod+alt+v` is the viewer role). Panel controls are ordinary focusable controls. **No shortcut opens the panel**: the plugin API has no call that reveals a panel tab. |
| 6 Source ceiling | See below. |

## The split of `editor-commands`

The candidate is already over: **268627 of 262144 bytes** before this patch. The retained work of mask-from-selection now has its own crate, `semio-s-artifact-raster-raster-editor-mask-work`, at `🎮️commands/🎭️mask-from-selection/🧵️work/📦️packages/🦀️rust`, the pattern of `🔤️layer-content/🧵️work`. The payload and `handle` stay. `editor-commands` is at **237765** bytes with this patch.

How other patches rebase onto it:

- Edits to `🧵️work/🦀️.rs` keep their path. The file is now a crate root: it has no `use super::*`, so every name it needs is imported in its header.
- `…editor::commands::mask_from_selection::*` still names payload and work, through a `commands` module in the editor's `🦀️.rs`. Code in other crates that named the work through `editor_commands::commands` must use the editor path or the new crate.
- Command table rows, action bridge and command modules are unchanged.
- New manifest entries: raster `Cargo.toml` (member and workspace dependency), editor `Cargo.toml`, raster `Cargo.lock`, `📋️build-owners.json`.

`editor-commands-2` stays at 32 of 32 files; this patch adds none there.

## Risks

- **All Rust is uncompiled.** Most exposed: the `RetireOwned` derives on the styling types (`send_only` on an enum), the new crate's imports, the funded close order.
- The cache compares a layer's content after rendering it. A changed layer is still composited once in full; only the effect planes are partial.
- The cache holds content and planes of every styled layer between composites (about 12 bytes a pixel of plane).
- Press ticks rely on the framework rendering uncommitted leaves. Nothing raster-specific tests that yet.
- Lock files were edited by hand.

## Shared files

- **brush** (`features-brush-2026-12-27.patch`, 20): `✏️editor/` config `🦀️.rs`, config schemas, `🖥️app`, `🗣️terminology`, wire-and-bridge laws; `🚪️io` binary `borrowed.rs` and its test, text mutation grammar and `🦀️.rs`; `🧬️schema` fault notices and mutation files, stroke-history test; host `stroke-performance.rs`; surface `🖥️raster-host`.
- **eyedropper** (7): config schemas and unit test, terminology, surface `🖥️raster-host`.
- **stack-fixups-eyedropper** (2): wire-and-bridge laws, fault-notice fixture.
- **port-ui-tests, port-ui-follow**: none.

## Run so far

Node 24 with a `bun:test` shim, single files only since the release build started. The clipboard record test with its new effects case: 3 pass. Results of r1's earlier runs are in `features-style-2026-12-27.md`; they were on an older base and are not repeated here.

## To run after the release build

```sh
C="repo cargo --store=shared --configuration=prototype --"
RA="✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml"
$C check --manifest-path "$RA" --workspace --all-targets
$C check --manifest-path Cargo.toml -p semio-framework-surface-paint-model --tests
$C test --manifest-path Cargo.toml -p semio-framework-pixels-layer-style -p semio-framework-pixels-layer-style-render
$C test --manifest-path "$RA" --workspace
```

The render tests include the new cache law (`a_cached_repaint_equals_a_fresh_one…`). Under `bun test` (`S` = `✳️any`):

- `🧰️framework/🔨️modules/🔲️pixels/💄️layer-style/{🧪️tests,🖼️render/🧪️tests}/🟦️.ts`
- `…/🖌️Paint2dHost/✍️editing/🖌️live-stroke/🗺️regions/🧪️tests/🟦️.ts`
- `S/🧬️schema/🧬️mutations/💄️change-layer-style/🧪️tests/🟦️.ts`
- `S/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts`
- `S/✏️editor/{🎚️config/🧪️tests/🔬️unit,💾️document/🧪️tests}/🟦️.ts`, `S/✏️editor/📋️clipboard/🧪️tests/layer-style.test.ts`
- `S/🧬️schema/🧪️tests/{🎭️mask,🔒️protection}/🟦️.ts`
- `S/🧪️tests/📢️fault-notices/🟦️.ts` (not run: needs bun)
- `S/🧪️tests/🖨️mutate-raster-1` through `repo test`

Then in a browser and native: drag each slider and press Escape, copy a styled layer and paste it, cancel a flatten of a large styled layer.
