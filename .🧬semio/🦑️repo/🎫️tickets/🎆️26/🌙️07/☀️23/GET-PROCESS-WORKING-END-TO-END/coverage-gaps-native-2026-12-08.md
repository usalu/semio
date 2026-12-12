# Native Coverage Gaps Closed, 2026-12-08

Ticket `26/07/23/GET-PROCESS-WORKING-END-TO-END`. Follows `process-feature-coverage-2026-12-08.md` (gaps C8, C9, P4, O1, O2, U3). The editor crate is `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor` (called `E` below). Test targets are registered in `E/📦️packages/🦀️rust/Cargo.toml`.

Every new test reads one language-agnostic JSON fixture and has an independent TypeScript (or Node) oracle that validates the fixture with Ajv and recomputes the expected outcomes with plain arithmetic or lodash. Native and oracle therefore agree on one file.

## Results

See the table at the end (updated when each run finished).

## 1. Stock resize and move (C8, C9)

- Fixture: `E/🧪️tests/🧫️fixtures/🪵️stock-edit.json`. Oracle: `E/🧪️tests/🔬️unit/🪵️stock-edit/🟦️.ts` (bun test, Ajv, lodash; includes an independent undo/redo history model).
- Target `process3d_stock_edit`: `E/🧪️tests/🔬️unit/🪵️stock-edit/🦀️.rs`.
- Edge cases (inspector path, `PatchInspector` through the mounted app): grow, shrink, 1e-9, 1e9, unchanged (no-op, nothing published), zero, negative zero, negative, numeric text, padded text, exponent text, garbage, empty, `NaN`, `inf`, `-inf`, `1e999`; pose fields `posX`, `posY`, `posZ`, `angle` (negative, huge finite, text, unchanged), unknown pose field, non-patchable axis. A publication and a state change must coincide, a refusal never publishes.
- Constraint violations (mutation path, JSON mutations from the fixture plus NaN and infinities set on the decoded value): invalid field (radius on a box, unknown, empty, invalid field wins over invalid size), non-positive and non-finite size, non-finite pose in every one of the seven pose slots (`mutation.invariant`), per solid kind (box, cylinder, sphere refuse foreign dimensions, imported mesh, imported solid and reference solid refuse every dimension).
- Diff scope: every row declares the exact diff members it touches (`stockPayload` and `stockSolid` for a resize, `stockPose` for a move, none for no-op and rejection); collateral members fail the test.
- Undo and redo: single resize and single move through `assert_undo_redo_round_trip`; a four-step mixed sequence undone to every earlier state and redone to every later state; redo past the end is a no-op; a new edit after two undos discards the redo branch; undo past the start stops at the initial stock; refused and unchanged edits leave no history entry. Mutation level: inverse restores the base, replay after the inverse equals the forward result, inverse-sum law, stale composed child handle restored, resize and move commute.

## 2. Out-of-range parameter diagnostic (P4)

- Shared fixture: `E/📌️panels/🔍️inspection/🧪️tests/range-diagnostic.json` (cases inside, at max, at min, above max, far above, below min; English and German templates). Oracle: `E/📌️panels/🔍️inspection/🧪️tests/range-diagnostic-oracle.cjs` (Node, Ajv; ran here: `validated 6 range diagnostic cases`).
- Native: `range_diagnostics_match_the_shared_fixture` in `E/📌️panels/🔍️inspection/🧪️tests/🔬️unit/🦀️.rs`, target `process3d_panels_inspection`.
- Browser: the fixture sits next to `stock-face.json`, the existing precedent for a fixture shared with the browser side. A browser step can read the same file and assert the same English text (`✕ Error: Kerf is out of range (needs ≤ 100mm, have 500mm)`). The browser scenario files were not touched (owned by another agent).

## 3. Responsive layout (O1)

- Fixture: `E/🧪️tests/🧫️fixtures/📱️responsive-viewports.json` (desktop 1440x900, portrait 390x844, tablet 834x1112, boundaries, pinned layouts, available height).
- TypeScript: `E/🧪️tests/📱️responsive/🟦️.ts` runs the shared breakpoint policy of `@semio-tech/ui/device` over the scenario viewports, boundaries 0, 767, 768, 1023, 1024, non-finite widths, media query strings and pinned layouts. 6 tests pass.
- Native, target `process3d_responsive`: `E/🧪️tests/📱️responsive/🦀️.rs`. Process3D has exactly one piece of Rust layout logic: the default layout is a single stack with one titled workpiece window, a pure function of nothing, so no viewport can select another window set. The test pins that structure and that the edit mode defers to the app layout.
- Finding: Process3D has no responsive logic of its own beyond that; breakpoints, dock anchors and tab drag live in the shared UI device policy (already covered in `🧰️framework/🔨️modules/🖱️ui/📱️device`, including Rust byte parity), now exercised with the Process viewport set.

## 4. Tutorial state machine (O2)

- Fixture: `E/🧪️tests/🧫️fixtures/🎓️tutorial-stock-tour.json`: a recorded Process3D stock tour (panel-tab deltas, an active-tool delta, a snapshot, a camera track, chapters, a recorded stock resize edit with forwards and backwards mutations, an undo).
- Native, target `process3d_tutorial`: `E/🧪️tests/🎓️tutorial/🦀️.rs` drives the framework engine (`validate_tutorial`, `compose_tutorial_ui`, `tutorial_camera_at`, `tutorial_slice`): validity and lossless round trip; six structural violations refused (unsorted track, entries beyond the duration, duplicate chapter id, unsorted chapters, base camera not at 0); five malformed wires refused at decoding; UI state at nine playheads (snapshot replaces the base, deltas apply, a panel tab can close); camera interpolation and both holds; forward and backward slices, half-open at the origin, mirrored; the recorded edit decodes into real `Process3dMutation` values, forwards resizes the stock to 2, backwards restores the authored stock.
- TypeScript oracle: `E/🧪️tests/🎓️tutorial/🟦️.ts` (6 tests pass) recomputes composition, camera, slices and validity independently and replays the recorded resize on a toy document.
- Scope note: the browser-only part (palette, download of the `.ops` file) has no Rust or TS logic and stays a browser concern.

## 5. Presence (U3)

- Fixture: `E/👥️presence/🧪️tests/🧫️fixtures/presence-peers.json` (script of two peers' edits, sparse rows, partition window, final states). Oracle: `E/👥️presence/🧪️tests/🔬️unit/🟦️.ts` (4 tests pass; validates every reachable presence against the generated JSON schema and parser).
- Native, target `process3d_presence`: `E/👥️presence/🧪️tests/🔬️unit/🦀️.rs`.
- Direct tests: default value equals fixture and the schema's required members; terminal-empty predicate, retirement factory and disposer; sparse diffs (only changed members travel); inverse, redo and the inverse-sum law for every scripted edit; `absorb` is last-writer-wins per member and associative; disjoint members commute and the same member takes the later diff.
- Multi-user: every peer's replica converges after every step under in-order delivery; redelivery is idempotent; coalescing at every batch size reaches the same replica; a short partition holds diffs back and catches up with one absorbed diff without blocking the editing peer; peers own independent roots; a converged replica produces no echo. Codecs: canonical JSON, DSL text and binary pack round trips of every reached state, the JSON decoder's shape enforcement, operation text and binary round trip of every edit and inverse.

### Defect found and fixed: presence schema drift

The generated presence schema (`E/👥️presence/🧬️schema/🔣️.json`, `🟦️.ts`, `🛰️.proto`, `🔗️.graphql`) still required `activeUtilityId`, a member the Rust source of truth (`🧬️schema/🦀️.rs` and `🦀️.rs`) no longer has (the active utility moved to committed view state). Any Rust-produced presence would have failed the generated parser and the JSON schema. The four generated files were corrected by hand; the new tests pin the agreement (native: projected members equal the schema's required members; TypeScript: schema and generated parser accept the fixture states and refuse the stale member).

## Files

Created: the fixtures, oracles and Rust targets named above, plus `E/🧪️tests/🔬️unit/🪵️stock-edit/`, `E/🧪️tests/📱️responsive/`, `E/🧪️tests/🎓️tutorial/`, `E/👥️presence/🧪️tests/`, `range-diagnostic.json` and `range-diagnostic-oracle.cjs`.
Edited: `E/📦️packages/🦀️rust/Cargo.toml` (four test targets), `E/📌️panels/🔍️inspection/🧪️tests/🔬️unit/🦀️.rs` (one test), `E/👥️presence/🧬️schema/{🔣️.json,🟦️.ts,🛰️.proto,🔗️.graphql}`.
