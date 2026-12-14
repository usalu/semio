# Layout acceptance inventory

Read-only inventory of current source. Paths below are relative to the repository root; `E` is `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`. Test presence is not a claim that the current build has passed.

Canonical editor descriptor: `E/🧱️create-layout-app/🦀️.rs`; context menus: `E/📋️ui-values-and-context-menus/🦀️.rs`; window routing cases: `E/🧪️tests/🔬️unit/layout-menu-window.json`.

| User-facing cluster | Strongest relevant existing tests | Real proof still needed |
| --- | --- | --- |
| Open Layout; blueprint and preview windows; active page, pan and zoom | `✏️s/🧑‍💻dev/🧩️catalog/🧪️tests/📏️layout-route/🟦️.test.ts`; `E/🧪️tests/🔬️unit/🪟️first-render.rs`; `E/🎭️modes/✏️edit/🪟️windows/👁️preview/🧪️tests/🔬️unit/🦀️.rs` | Mounted native and browser session with both windows, page switch and independent camera. |
| Create pages and rectangle/text/image frames; select, delete, copy/cut/paste; context menus | `E/🧪️tests/🔬️unit/🦀️.rs`; `E/📋️clipboard/🧪️tests/🧪️app.rs`; `E/🎮️commands/🖼️add-frame/🧪️tests/🔬️unit/🦀️.rs` | Real pointer/keyboard/menu interaction, clipboard round trip and persistence through reopen. |
| Transform selection; draw rectangle, ellipse, line; guides/margins and zoom | `E/🧪️tests/🧪️transform-tool-transactions/🦀️.rs`; `E/🎭️modes/✏️edit/🪟️windows/📐️blueprint/🪛️utilities/🔄️transform/🧪️tests/🔬️unit/🦀️.rs` | Mounted gestures and committed geometry, undo/redo and displayed result. |
| Catalogue and linked assets; document, inspection and preflight panels | `✏️s/🧪️tests/🏘️plugin-composition/🛍️layout-canvas-catalogue/🟦️.ts`; `E/📌️panels/🔍️inspection/🧪️tests/🔬️semantic-contract/🦀️.rs`; `E/📌️panels/🚦️preflight/🧪️tests/🔬️unit/🦀️.rs` | Actual drag/drop, asset resolution, edit and preflight navigation across mounted host and persisted document. |
| Import image and declared SVG/PDF/STEP/IDML/DXF/DWG; export PNG/SVG/PDF/STEP/IDML/package | `✏️s/🔌️plugins/📏️layout/🧪️tests/🔬️typescript-package-commands/behavior.test.ts`; `E/⚙️engine/📤️export/🧪️tests/🎨️fidelity/🟦️.ts`; `E/⚙️engine/📤️export/🧪️tests/🔬️unit/📕️pdf-structure/🦀️.rs` | Real user-selected representative files, download/open in independent consumers, fidelity, cancellation and linked-asset custody; descriptor lists more formats than the explicit export commands. |
| Text flow and shared document/state | `✏️s/🔌️plugins/📏️layout/🧪️tests/🔬️typescript-package-commands/behavior.test.ts` aggregates flow, drawing and retained mutation witnesses; `E/⚙️engine/🧪️tests/🧵️flow/🦀️.rs` | Mounted typed edit, reflow, independent windows, save/reopen and multi-user behavior. |

## Light next tests

These use the managed test-file route (no Cargo or graph requested); admission can still wait behind active work. They are proposals only; none was run in this audit. The first is a route/AST/schema contract, the second portable behavior/oracles, and the third mounted DOM transport rather than a full application.

`repo test-file -- '✏️s/🧑‍💻dev/🧩️catalog/🧪️tests/📏️layout-route/🟦️.test.ts'`

`repo test-file -- '✏️s/🔌️plugins/📏️layout/🧪️tests/🔬️typescript-package-commands/behavior.test.ts'`

`repo test-file -- '✏️s/🧪️tests/🏘️plugin-composition/🛍️layout-canvas-catalogue/🟦️.ts'`

Use `SEMIO_LANGUAGE=en` or an explicit configured language. Test routing and current resource admission should be verified before running alongside active compiles.

## Current checks — 01:29 CET

The direct managed Bun run `20261213T002705952Z-75145-1zvils` passed 40 tests across the Layout route and portable behavior suites. It checked the declared browser contribution, source plans, STEP geometry, Drawing lift and birth, IDML text and overrides, PDF paths, retained edit witnesses, export planning and paid Drawing graph construction. These are source and portable behavior checks. Native and signed React still need mounted runtime proof for the feature clusters above.

## Mounted catalogue restoration — 01:36 CET

The managed mounted catalogue run `20261213T003144293Z-81512-r2m85a` exposed one schema validation failure and four stale delivery expectations. The TypeScript subset validator now enforces Draft-07 property and schema dependencies. The four mounted drop fixtures expect the world coordinates emitted for their default 100×100 camera. The device-coordinate checks remain in place. The neutral transport fixture tests both one-coordinate omissions against the owned validator and Ajv.

The managed replay `20261213T003512427Z-86730-i2nazz` passed **25 of 25** tests from snapshot `be9c1629d8d0`. It covers the actual mounted DOM catalogue host and neutral transport schema. The signed browser and operating-system Native windows still need their own runtime verification. [Schema dependency audit](CATALOGUE-SCHEMA-DEPENDENCIES-2026-12-13.md)

## Current portable and route regression — 12:58 CET

Managed light Bun run `20261213T115835224Z-50546-si66ra` ran the existing `typescript-package-commands/behavior.test.ts` and `layout-route/🟦️.test.ts` entrypoints: **37 passed, 3 failed**. The first attempted invocation omitted the required `./` path prefix and was refused before running tests (`20261213T115827474Z-50413-4kuet1`). The corrected run passed the route contribution, page Drawing, PDF stream, marked text, PDF paths, import source plan, STEP geometry, text flow, and export-plan checks. These are portable/source tests and independent oracles, not a mounted application or signed acceptance.

All three failures reach the canonical `🧪️tests/🧫️fixtures/🧬️mutations/🛤️change-link-path/🔗️relinks` fixture. `runLayoutCanonicalTests` refuses its mutation's `original:null` as an unknown `ChangeLinkPath` field. `testLayoutDiffAlgebraOracle` and `verifyNestedRetainedWitnesses` refuse the fixture diff's `hash` and `state` fields in `ImageLinkPatch`. The current Rust and TypeScript mutation owners emit only the new path, and their closed schemas do not accept those fields. The fixture's after snapshot and independent Rust relink law require the old hash to be cleared and state set to `missing`; therefore treating the fixture as merely stale would conceal a disagreement about original-media custody. No fixture or production source was changed. The relevant owners are `🧬️schema/🧬️mutations/🛤️change-link-path`, `🧬️schema/🔺️diff/🧩️patchable-frames`, their TypeScript codecs, and the relink fixture and Rust law.
