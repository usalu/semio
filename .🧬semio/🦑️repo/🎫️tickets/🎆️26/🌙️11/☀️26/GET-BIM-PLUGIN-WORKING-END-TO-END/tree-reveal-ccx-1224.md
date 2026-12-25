# 🔦️ Tree row reveal brought into the frozen tree (2026-12-24)

Target: `/Users/ueli/.frz/ccx`. No cargo, no build, no `tsc`, no git. Patch of exactly this change: `tree-reveal-ccx-1224.patch` (`patch -p1`; re-applied with `-F0` to the before-copies it reproduces ccx byte for byte). Before-copies: `/private/tmp/claude-501/s/400772887548/scratchpad/reveal-before/`.

## What was done

- `tree-reveal-framework-1223.patch` applied with `-F0`, no fuzz, no reject. ccx only had the earlier React half that live has too.
- `tree-reveal-bim-1223.patch`: two hunks did not fit newer ccx code and were placed by hand (`use std::collections::BTreeSet;` in the outliner views, `.revealing(elements).revealing(library)` in the play app). Newer ccx code (drafting views, pins, `checking`, eight project kinds, type duplication) is kept.
- The two generated TypeScript files were edited by hand (only `revealed?`, `revealedRow?` on `TreeWindow` / `UiTreeWindow`), matching the generator output in `bim-1223e`. Not regenerated.
- Wire: `total, offset, rowExtent, revealed, revealedRow` in the Rust struct, field visitor, typed TS decoder and schema projection.
- No `Cargo.toml` or `Cargo.lock` change. No new file.

## Tests

| Suite | Result |
| --- | --- |
| React renderer, in-source `Interpreter/🟦️.tsx` (level long, includes the tree-window, growth and reveal laws from `🔦️tree-reveal.json`) | 283 / 283 |
| Typed retained wire, in-source `🧵️retained/📦️wire/🧾️typed/🟦️.ts` | 7 / 7 |
| `ui-react`, `🌳️Tree/` suites | 125 passed, 3 failed: `🔤️text-flow` cannot launch Chromium (Playwright browser not installed on this machine) |

`ccx/node_modules` links workspace packages to the live repository, so the runs used a wrapper config in `/private/tmp/claude-501/s/400772887548/scratchpad/vt/` that redirects those imports to ccx.

## Only read, not run

- All Rust: no `cargo check`, no Rust law (Tree window, app-panel-kit, outliner `picking_a_hosted_opening_opens_the_way_to_its_row`, panel tests of gis, fem, forms, layout).
- Text search over all Rust in ccx: every `TreeWindow`, `UiTreeWindow`, `TreeWindowContainerMeasure`, `TreeWindows` and `ShellDockState` literal or pattern has the new fields or `..`. The framework patch changes no existing Rust signature. Outliner test struct literal `Opening` and dev-dependencies match ccx.
- The typed decoder has no law that decodes a `revealed` value.
- TypeScript was not type-checked. Nothing was seen in a browser or native shell.

## Sizes (`readRustSourceClosureV1`, host, all features, library builds only; wasm32 is the same)

Limits: 4000 lines, 262144 bytes, 32 files.

| Crate | before → after |
| --- | --- |
| `semio-framework-kernel-json` | lines 1953->1957 bytes 73299->73491 files 5 |
| `semio-ui-retained-tree-tree` | lines 4678->4680 bytes 247099->247177 files 18 |
| `semio-ui-wgpu-engine` | lines 3569->3583 bytes 217189->218191 files 9 |
| `semio-ui-wgpu-mounted-layout` | lines 2113->2163 bytes 123849->126007 files 7 |
| `semio-ui-wgpu-light` | lines 1175->1212 bytes 59190->61294 files 9 |
| `semio-ui-declaration` | lines 2605->2613 bytes 121836->122392 files 14 |
| `semio-ui-contract-components` | lines 1697->1705 bytes 91408->92024 files 11 |
| `semio-framework-schema-projection` | lines 2611->2611 bytes 145139->145180 files 5 |
| `semio-renderer-wgpu-shell-dock` | lines 2574->2583 bytes 150752->151497 files 20 |
| `semio-renderer-wgpu-shell-state` | lines 574->575 bytes 30719->30773 files 6 |
| `semio-renderer-wgpu-shell-windows` | lines 2228->2232 bytes 134748->134936 files 13 |
| `semio-renderer-wgpu-shell-input` | lines 2742->2742 bytes 166517->166661 files 18 |
| `semio-renderer-wgpu-ui-engine` | lines 3362->3372 bytes 211086->211601 files 11 |
| `semio-renderer-wgpu-shell-session` | lines 3292->3292 bytes 202181->202217 files 22 |
| `semio-plugin-window-kits-rich` | lines 2777->2807 bytes 161898->163533 files 5 |
| `semio-s-artifact-bim-model-bim` | lines 2270->2270 bytes 185541->185580 files 9 |
| `semio-s-artifact-bim-model-dispatch-context` | lines 3860->3931 bytes 229512->234264 files 19 |
| `semio-s-artifact-bim-model-gestures` | lines 3114->3118 bytes 203666->204072 files 21 |

`semio-ui-retained-tree-tree` was over the line limit before this change (4406 → 4408 even without features); this adds 2 lines. All other crates are within limits. `dispatch-context` has 69 lines left (test builds not measured; the 2026-12-23 review had it 9 lines under with tests, and ccx is larger now, so measure it).

## Others at work

While this ran, `✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️world/🦀️.rs` and its unit test changed in ccx. Not part of this change and not in the patch.

## Files (52)

Framework crates are shared; the files under `🧰️framework` are the ones to announce.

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
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🌳️outliner/🖼️views/🦀️.rs`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🌳️outliner/🖼️views/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🌳️outliner/🦀️.rs`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🌳️outliner/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗂️classification/🦀️.rs`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🛍️library/🦀️.rs`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🪑️families/🦀️.rs`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️play-app/🦀️.rs`
- `🧰️framework/🔨️modules/🛂️manifest/🤖️generated/📜️ui-contract/🟦️.ts`
- `🧰️framework/🔨️modules/🛂️manifest/🤖️generated/🪪️manifest/🟦️.ts`
