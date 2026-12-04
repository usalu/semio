# App and Plugin Coverage Inventory

## Scope and evidence

Read-only source inventory on 2026-12-02. This is a map of existing evidence, not proof that every feature works end to end. No test was run as part of this inventory.

The S plugin tree `✏️s/🔌️plugins` contains 35 named product families plus a tests directory: writer, mathematical, wfc, procedural, flow, GIS, VCS, animate, shooting, demonstrator, sequence, FEM, BIM, architect, process, lowpoly, reasoning, forms, layout, CAD, norm, playbook, imperative, remodel, energy, trinity, DAG, draw, raster, stdio, note, puzzle, block, space and sourcing.

Cross-plugin tests are collected in `✏️s/🧪️tests/🏘️plugin-composition`: examples include procedural renderer boot, GIS mounted probe and shell history route, drawing canvas/SVG agreement, puzzle session factory, and stdio shipped fleet. The shipped-fleet test checks Binary, TXT and GeoJSON source SQLite round trips and independent Bun SQLite integrity; its name does not establish full shipped UI coverage.

OS tests under `🧰️framework/🛍️products/💻️os/🧪️tests` include visible surfaces, plugin graph and routers, document catch-up, concurrent writes and wire bridges. `🪟️visible-surfaces/🟦️.ts` uses Ajv and fixtures to verify the browser actor's announced surface contract; it does not operate a rendered browser UI. OS MCP has `🔨️modules/🌉️mcp/🧪️tests/🔄️end-to-end/🟦️.ts`. These checks support individual contracts but do not by themselves establish complete user workflows across all 35 families.

## Extension inference trace

`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️extension/🛬️lifted/🏃️runtime/🦀️.rs:352` defines an empty list placeholder, and line 358 defines an inference placeholder that always faults. A scoped search of the OS plugin tree found no call sites for either placeholder. Therefore its presence alone is not evidence that current user inference is broken.

A newer inference path exists: `🔌️plugin/⚛️reactor/💼️jobs/💡️infer/🦀️.rs:251` invokes `inference_gateway::wire_artifact_infer`; `🔌️plugin/💡️inference/🚪️gateway/🦀️.rs:299` steps the gateway under the extension inference context. `🔌️plugin/🧩️extension/🚪️retirement/🦀️.rs:136` also has a named public inference transport backed by the gateway. Their existence does not prove a real extension service is discoverable and invoked from a shipped host. Trace host-to-service wiring and run a real extension inference fixture before classifying the placeholder as a feature defect.

## Verification priorities and other leads

Highest-value next check: exercise an actual shipped S plugin through its canonical browser host, including opening a document, changing it, persisting and reloading it; correlate plugin manifests and visible commands with the existing composition tests. The open ticket `Verify S Browser Host Runtime` already targets this surface. Record each pass, failure and unverified family in the parent coverage ledger. Static surface contracts and owner-level round trips should not be counted as end-to-end UI passes.

Other explicit unfinished paths merit separate caller and feature-scope checks: OS run `--watch` warns it is not implemented (`🔨️modules/🏃️run/🏗️bootstrap/🦀️.rs:210`); default plugin app methods reject segmented download and original media import (`🔨️modules/🔌️plugin/⚛️reactor/🔌️app/🦀️.rs:615,651`); store draft pruning returns a validation failure (`🔨️modules/🏪️store/⚙️engine/📥️lifted/🏪️store/🚦️cursor-admission-dispatch-and-apply-batch/🦀️.rs:330`). Defaults may be overridden, so these are leads rather than confirmed shipped failures.

`repo show projects --lang=en` was blocked waiting for the native fixed-image lease held by `tools setup all`; this inventory used repository search/CLI and read-only filesystem inspection instead. `repo ticket list` identified open repository-wide and S browser-host verification tickets.

A fresh scoped search across OS and S found twelve prune-drafts references, all in the OS store. Its command codec and projection vocabulary accept the operation, and its executable store law explicitly expects a validation error. No caller outside the store was found in the inspected Rust, TypeScript and JSON sources. The public store operation remains unsupported, and no shipped UI regression was established by this search.

## Current Windows plugin composition results

Two registered-tool Bun runs passed 18 tests across five files, with 2,143 assertions. The first run covered GIS shell undo arbitration, Rewriting parent and typed graph child through publication and public JSON in Trinity, and Raster selection restore and cancellation. The second exercised Binary, TXT, and GeoJSON producer and reader SQLite round trips, exact dependent schema exports, and dependency-ordered renderer boot selection and role projections in Procedural. The cases use the current worktree. The Shipped Fleet name applies to three source owners in this run. Real browser workflows for these plugin families remain open.

## Raster content identities and mounted GIS

The full Bun composition selection initially reproduced three stale decoded-image IDs. The shared corpus is used by both the TypeScript-independent Node crypto law and a Rust Raster law. The production Raster hasher processes size-prefixed fields in the same order as the Node oracle, and a separately authored grant-by-grant corpus matched that oracle. The three older expected IDs were corrected without changing the snapshots or hash algorithm. The nine-file Bun selection then passed 75 tests with 166,187 assertions. The native-artifact-only glTF export test skipped because its prepared artifact was absent. The native witness then compiled the production Rust content-hash and SHA-256 modules against standalone image input records. It matched all three corrected IDs and the independent neutral digest at each of five byte grants. This witness covers the content hash rather than the full Raster mutation runtime.

The mounted renderer selection originally passed 41 cases and failed both GIS inference-panel cases with an invalid hook call. Both Bun and the pinned Node runtime reproduced the failure. Node resolved the component to the earlier S dependency image and React DOM to the current workspace dependency image, with two distinct physical React installations. A Vite dedupe-only attempt still failed. The composition renderer configuration now resolves React and React DOM from the workspace package and retains the renderer aliases. The focused real Node run passed both GIS mount cases. The full Node rerun passed all 43 tests across five files. It still emits jsdom canvas capability warnings from the tool-run trace during mounting. This exercises the inference panel with the test renderer. A live Hub inference workflow still requires end-to-end verification.

## December 4 Note and Drawing execution

The Note source selection passed 14 tests and 1,138 assertions. The canonical Note playground and a physical text/Undo/Redo/archive replay are still in flight. [Note verification](note-browser-and-contracts.md)

The Draw product composition passed 47 tests and 164,027 assertions using independent Sharp and canvas rendering. Interactive Draw in a live browser still needs a separate replay. The retained stores did not have the Generation3D native glTF product required for its remaining test. [Drawing export evidence](drawing-export-composition-current.md)

Remodel was withheld by a stale string label in the committed descriptor. Its canonical JSON and Pack now agree with the source's native and reused EN/DE labels. The filtered registry admitted Remodel with zero diagnostics, and Note's next normal full registry bootstrap reported 75 crates and 158 playgrounds, up from 74 and 157. Mounted Remodel has not yet been verified. [Remodel catalog admission](remodel-descriptor-catalog-admission.md)

The Draw PNG export suite passed eight jobs and 201 expectations, including validation, cancellation and pixel checks against Sharp. The Windows test reader now uses the native absolute fixture path directly. The checked Draw Wasm stores and React/WGPU ports could not support a mounted run. [Draw PNG export](draw-png-export-current.md)
