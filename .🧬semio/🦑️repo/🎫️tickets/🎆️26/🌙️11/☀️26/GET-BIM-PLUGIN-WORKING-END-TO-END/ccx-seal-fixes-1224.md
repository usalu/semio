# 🦭️ Fault fixes brought into `~/.frz/ccx` (2026-12-24)

Source list: `seal-framework-gap-1224.md`. Diff of what changed: `ccx-seal-fixes-1224.patch` (before → after; applying it to the saved originals reproduces ccx byte for byte). Originals: `/private/tmp/claude-501/s/400772887548/scratchpad/seal-before/`.

## Applied

| Item | How |
|---|---|
| A1 | dag model and silhouette copied |
| A2 | payload validator, schema, fixtures, test, SPR export line copied |
| A3 | files copied; `ShellHost/🟦️.tsx` by hand (import, notice). Its tests and read-back corpus copied, plus one mock line in `🧷️shell-wiring`. **Left out of the dialog-origin file:** live's save-pacing throttle (`folderSavePauseMsV1`, `FolderSaveClockV1`), not part of the fault; its law and `🧫️save-pacing` corpus stay as they were |
| A4, A7, A9, A10 | copied |
| A5, A6 | the three patches (`-F0`, clean) |
| A8 | copied, plus three hand fixes that **live lacks** (see below) and the `⏳️archive-wait` fixture |
| A11, A12, A15 | copied (A11 with its tests) |
| A13 | media-transfer copied; only the three `PureCommand` hunks of the exchange file (the `MediaOut` hunk needs two new Cargo dependencies) |
| A14 | hunks applied after A6 (live's one differing hunk in `replay` would have undone A6 and was skipped); unit test copied |
| A16 | two files copied; only the `productsRoot` lines of the vite builder |
| B2 | colour, mesh palette, glb surface, scene lanes, modelling copied. The modelling diff also draws a thin section outline; it is from the same change of the cut's look, so it came along |
| B3, B4 | copied (B4 includes `readWindowBodyEdgeless`, part of the same covered-content change) |

## Left out

| Item | Why |
|---|---|
| B6 | `👆️map-pointer` also differs in an unrelated way (`editing.click` gets `pointerType`), so the B rule excludes the item. The wgpu focus sign fix in `📷️camera-and-picking` was left with it; both hunks are separable if wanted |
| A17, C, other B, other D | as instructed |
| B2's `section-and-edges.test.ts` | it imports B1 symbols |

## Faults in live found on the way (fixed in ccx only)

1. `🔌️plugin/🪜️maintenance-ladder/🦀️.rs` still formats `replacement.worker_idle_since_us`, a field A8 removed → `worker_idle`.
2. `StallWait` has no `PartialEq`/`Eq`, which A8's replacement-close test compares with → derived.
3. `💤️worker-idle/🦀️.rs` still passes an `Option<u64>` → rewritten for `StallWait`, including the one-pause credit.

## Checked

- Patches applied with `-F0`; no new `.rej`/`.orig` (three older `.orig` files of Dec 20/23 are in `ccx/🧰️framework`, not from this run).
- 37+1 touched TS/TSX files: relative imports and named imports resolve; `esbuild` transform (no `bun` on this machine) reports no syntax error. The checker's remaining notes are false positives (extensionless import, generated `flow_core.js` URLs, destructured `export const {…}`).
- Touched JSON parses; touched Rust has no duplicate `mod` and its `#[path]`/`include_str!` targets exist.
- Rust symbols behind A2, A8, A13, A14 looked up in ccx by reading.

## Not checked

No `cargo check`, no TypeScript type check, no test run, no website or component build. Package-level imports (`@semio-tech/…`) were only spot-checked. New test files were not registered in any test script.

## Files
- `🧰️framework/🔨️modules/🎠️kernel/🏷️notice-labels/🟦️.ts`
- `🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs`
- `🧰️framework/🔨️modules/🎠️kernel/🧪️tests/🧫️fixtures/🧫️history-notices/🔣️.json`
- `🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🟦️.ts`
- `🧰️framework/🔨️modules/📡️replication/🆔️ids/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🔨️modules/📡️replication/🆔️ids/🧪️tests/🧫️fixtures/🕰️reused-actor-clock/🔣️.json`
- `🧰️framework/🔨️modules/🔲️pixels/🧱️png-chunks-and-header/🦀️.rs`
- `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🌓️theme/🌈️color/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🚧️WindowContentDeadLine/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/🗃️model/🔷️silhouette/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/🗃️model/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🌐️browser/📦️publication/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🏗️initialization/🔁️replay/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🏗️initialization/🔁️replay/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🔀️transition/🛂️payload/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🔀️transition/🛂️payload/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🔀️transition/🛂️payload/🧪️tests/🧫️fixtures/🔣️.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🔀️transition/🛂️payload/🧬️schema/🔣️.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🌍️scene-lanes/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/🖌️mesh-style-palette/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/📏️modelling/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧩️glb-surface/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🧪️tests/🔣️.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔒️identity-document-ports/🪪️identity-and-directory-state/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗂️local-documents/🧪️tests/🧷️shell-wiring/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/🔏️archive-owner/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/🔏️archive-owner/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗨️dialog-origin/🛂️admission/📄️document/🧪️tests/🧫️fixtures/🧫️folder-read-back/🔣️.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚫️unloaded-document/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚫️unloaded-document/🧪️tests/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚫️unloaded-document/🧪️tests/🧫️fixtures/🔣️.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚫️unloaded-document/🪧️notice/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛂️directory-route/🔶️catalog/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛂️directory-route/🔸️retire-authenticated-inference/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧵️backbone-worker/📬️document-event-messages/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪪️shell-session/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪪️shell-session/🧪️tests/🟦️.test.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪪️shell-session/🧫️fixtures/🔣️.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪪️shell-session/🧬️schema/🔣️.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/⏱️command-stall/🔣️.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/⏱️command-stall/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🔁️store-replacement-admission-and-member-drive/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🧰️store-replacement-initializer-and-retirement/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🧰️store-replacement-initializer-and-retirement/🧪️tests/💤️worker-idle/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🧾️store-replacement-vocabulary/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-1-x/🏁️replacement-close-cancellation-and-nested-window/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-runtime-close-budget/🧫️fixtures/⏳️archive-wait/🔣️.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪆️children/📥️staging/📨️dispatch/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪢️members/📥️staging/🎞️media-transfer/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy/🔣️.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪜️maintenance-ladder/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📂️paths/📸️source-cut/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🔖️source-freshness/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🧪️tests/🧪️folder-read-back/🟦️.ts`
