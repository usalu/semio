# 🔦️ Tree row reveal rebased on live + chain (2026-12-23)

Done by reading and patching only: nothing was compiled, type-checked or run, and no live source file was changed.

## Order (`patch -p1`, repository root; no CRLF file is touched)

1. `entities-split-live-1223.patch`, `converge-1223e-0` to `-4`, `split-tests-1223-after-converge.patch`, `room-bim-1223.patch`
2. `tree-reveal-framework-1223.patch` (42 files: contract, tree, shells, gis/fem/forms/layout tests). It shares no file with the chain and also dry-runs with `-F0` on today's live tree.
3. `tree-reveal-bim-1223.patch` (8 files). Needs 1 and 2.
4. Regenerate (both files are left out of the patches on purpose):
   - `repo run @semio-tech/ui-contract-rs:generate` writes `🧰️framework/🔨️modules/🛂️manifest/🤖️generated/📜️ui-contract/🟦️.ts`
   - `repo run @semio-tech/framework-rs:generate` writes `🧰️framework/🔨️modules/🛂️manifest/🤖️generated/🪪️manifest/🟦️.ts`

   Expected change: `TreeWindow` and `UiTreeWindow` gain `revealed?: number, revealedRow?: number`. The TypeScript of the framework patch needs it.

Verified: on a fresh copy of the chain state, 2 then 3 apply with `-F0` (no fuzz, no reject) and give exactly the merged files.

## What was already in live

Live has an earlier form of the React half: `createTreeRevealV1`, the growth requests, their tests and both fixtures (`🔦️tree-reveal.json` without its `scroll` cases). Patch 4 applied blindly doubles the Table block and the short-answer tests, and `patch -N` skips the whole `🪟️tree-windows/🟦️.ts`. So these were merged by hand and must not be taken from patch 4.

## Resolved by hand

| File | What |
| --- | --- |
| `🗣️Interpreter/🪟️tree-windows/🟦️.ts` | added revealed-row memory, `treeWindowRevealReleaseV1`, `treeWindowRevealScrollV1`, `watchTreeReaderInputV1`, their use in the observer; growth not added twice |
| `🗣️Interpreter/🟦️.tsx`, test kit | three more names imported and injected |
| `🗣️Interpreter/🧱️node-tree/🟦️.tsx` | live's four listeners on the root replaced by `watchTreeReaderInputV1` |
| `📊️Table/🟦️.tsx` | live's three `on…Capture` cancels replaced by `watchTreeReaderInputV1`; rest was there |
| short-answer window tests | only the reader-input and scroll suites added |
| `🔦️tree-reveal.json` | `scroll` cases added, `cases` identical |
| `ui-react` `📥️source/🟦️.ts` | `treeWindowRowExtentPx` added to live's export line |
| wgpu `🧩️retained-ui-engine/🦀️.rs` | `scroll_tree_by`, `tree_scroll_offset` added to live's `pub use` |
| outliner `🦀️.rs` | `way` passed through `element_row` and `render`, section reveal; live's `checking` / `children.totals` kept |
| outliner unit test | new law appended, with live's sixth argument `false` on `render` |
| play app | `.revealing(elements).revealing(library)` on live's `windows` closure |
| library panel | applied with fuzz, read and correct |

## Claims to take

`fw`:

- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🔨️modules/🎠️kernel/📤️return/🔤️json/🖼️ui/🦀️.rs`
- `🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🔀️reconcile/🖼️surface-scene-and-row-nodes/🦀️.rs`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📚️component-exports/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/📥️source/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🔬️introspection-queries/🦀️.rs`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/📌️mounted_layout/🌲️tree-metrics-and-window-measures/🦀️.rs`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/📌️mounted_layout/🦀️.rs`
- `🧰️framework/🔨️modules/🖱️ui/📜️declaration/🧩️ui-graph/🌲️field-section-and-tree-nodes/🦀️.rs`
- `🧰️framework/🔨️modules/🖱️ui/🧠️runtime/🧪️tests/🔬️authority-unit/🦀️.rs`
- `🧰️framework/🔨️modules/🖱️ui/🧠️runtime/🧪️tests/🔬️cursor-unit/🦀️.rs`
- `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🛡️limits/🧪️tests/🧩️components/🦀️.rs`
- `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧩️component/🌳️tree-props/🦀️.rs`
- `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧩️component/🧾️fields/🦀️.rs`
- `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧪️tests/🧫️fixtures/🔦️tree-reveal.json`
- `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧬️schema/🟦️projection/🧬️schema/🔣️.json`
- `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧵️retained/📦️wire/🧾️typed/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🔭️virtual-window/🟦️.tsx`
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/🪟️window/🦀️.rs`
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🪟️window/🦀️.rs`
- `🧰️framework/🔨️modules/🧬️schema/📽️projection/📖️rows-t-z/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/⚓️dock/🧬️component/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/⚓️dock/🪟️tree-windows/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🐙️state/🧩️session-and-topology/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔲️windows/🧾️panel-records/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🕹️input/🎨️theme-file-import-and-accessibility/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/⚙️settings-and-dock-persistence/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📊️Table/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🧩️retained-ui-engine/📕️close-scene-pointer-and-dispatch/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🧩️retained-ui-engine/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/🪟️tree-windows/🧠️short-answer-window/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/🪟️tree-windows/🧰️tree-windows-test-kit/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🪟️tree-windows/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-panel-kit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-7/🗒️peers-clipboard-and-history-panel/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🌳️tree/🦀️.rs`

`bim`:

- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🌳️outliner/🖼️views/🦀️.rs`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🌳️outliner/🖼️views/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🌳️outliner/🦀️.rs`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🌳️outliner/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗂️classification/🦀️.rs`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🛍️library/🦀️.rs`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🪑️families/🦀️.rs`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️play-app/🦀️.rs`
- the two generated files above

## Unproven

- No `cargo check`, no tests, no `tsc`; nothing seen in a browser or in the native shell.
- Struct literals of `TreeWindow`, `UiTreeWindow` and `TreeWindowContainerMeasure` were searched in all Rust sources: none lacks the new fields. That is a text search, not a compile.
- Crate size limits were not measured. `dispatch-context` (97.9 % of the line limit before, per `converge-1223e.md`) gains about 65 lines in the outliner; `viewer`, `tests-5` and `move-storey` are not touched.
- Laws to run: `🔦️tree-reveal.json` and `🪟️tree-window-growth.json` suites (React), Tree window and app-panel-kit laws (Rust), `picking_a_hosted_opening_opens_the_way_to_its_row`.
- Framework crates are shared: announce to the energy session before applying, as agreed in `after-1223e-batch.md`.
- The patches were made from live as of this evening; if a listed file changes first, run a `-F0` dry run again.

## Review

Independent review by reading only (2026-12-23). Nothing was compiled, type-checked or run. Scratch copy: live + chain + both patches.

No compile error was found; both patch files are unchanged. The chain applies without fuzz or reject, then both reveal patches apply with `-F0`.

Checked:
- All Rust sources: no struct literal of `TreeWindow`, `UiTreeWindow`, `TreeWindowContainerMeasure`, `ShellDockState` or `TreeWindows` lacks the new fields (text search).
- Read: signatures, imports, `pub use`, visibility and crate mounts of the Rust hunks in framework and bim (outliner, views, new outliner law, `views_row` callers, panel reveals, play app, wgpu scroll functions, field catalog for `Option<u32>`).
- TypeScript (framework): new names declared once, exported and imported; the typed wire accepts the two optional keys; `reveals` and `rowHeightPx` exist in the short-answer tests.
- `tree-reveal.json` and the schema projection `🔣️.json` parse; no CRLF in a touched file.
- Both `generate` targets exist in the project files (`ui-contract-rs`, `framework-rs`).

Sizes (own Python re-implementation of the source closure, host cfg, all features; not the gate's reader; it read 3920 where the earlier measure of `dispatch-context` was 3916):

| Crate | Config | Lines before → after | Bytes after | Share of limit |
| --- | --- | --- | --- | --- |
| `semio-s-artifact-bim-model-dispatch-context` | test | 3920 → 3991 / 4000 | 231,804 | 99.8 % (9 lines left) |
| `semio-s-artifact-bim-model-dispatch-context` | lib | 3768 → 3839 / 4000 | 226,098 | 96.0 % |
| `semio-s-artifact-forms-forms-forms` | test | 3783 → 3783 / 4000 | 249,899 | 95.3 % |
| `semio-ui-wgpu-engine` | test | 3753 → 3767 / 4000 | 230,507 | 94.2 % |
| `semio-renderer-wgpu-ui-engine` | test | 3678 → 3688 / 4000 | 225,982 | 92.2 % |
| `semio-ui-retained-tree-tree` | lib / test | 4678 → 4680, 5002 → 5004 / 4000 | 247,177 / 264,126 | over already before (+2 lines here); not confirmed with the gate |

Not checked:
- `cargo check`, tests, `tsc`, the generators.
- Type details only a compiler settles (trait bounds, borrow checking, method bodies of the mounted-layout calls beyond their declarations).
- The TypeScript and Rust test diffs of the gis, fem, forms and layout panels were only partly read.
- `dispatch-context`: any further line of the chain or of another patch in this crate can cross 4000; measure with `source-closure-check.ts` before landing. `semio-ui-retained-tree-tree`: measure with the same reader.
