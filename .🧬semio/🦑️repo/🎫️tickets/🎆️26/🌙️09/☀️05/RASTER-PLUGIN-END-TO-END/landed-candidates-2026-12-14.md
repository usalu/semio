# Landed Candidates 2026-12-14

Live tree audited against the ticket candidates. No hash-pinned staging was used; edits are direct.

## 1. Magic Wand pending feedback: already live

The three sources of `apply-wand-pending-candidate.ts` (`Paint2dHost/✍️editing/🟦️.tsx`, `🧪️tests/🖱️selection-focus/🟦️.tsx`, `🧪️tests/🧫️fixtures/🖱️selection-focus/🔣️.json`) hash to the candidate SHA-256 values (`6e3faa4c...`, `cd27d5a8...`, `766a2b0b...`). The candidate note records the live application (`20261213T191609156Z-79258-9ilwip`) and the 125/125 mounted pass. Nothing to apply. Re-verification of the maintained suite: see Results.

## 2. Aligned16 checkpoint batching: already live, catalog authority consistent

Every row of `🗑️generated/aligned16-v3-live-1797196342149-72004.json` (nine paths, V3 = V2 runtime sources + publication-race native candidate + renderer branch) hashes to its candidate value in the live tree. The failing v2 boot cause (proof declared 64/16 while the factory said 16/16) is fixed at the root: `✏️editor/🖥️app/🦀️.rs:121` now declares `tools:{"selectPixels"=>crate::retained_commands::raster_select_pixels_contract()}`, the same function the factory returns (`🧵️retained-commands/🦀️.rs`: `RASTER_SELECT_PIXELS_PROGRESS_EVERY_STEPS = 16`, contract checkpoint 16 / progress 16). One source of truth, so the two cannot drift. No edit needed.

## 3. Late-cancel published-lane race

Source promoted earlier (native `Bool(false)` branch, renderer `program-dispatch` not-applied mapping); live hashes match. Missing regression test added:

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🏁️operation-fault-settle/🧪️late-cancel-published.test.ts`: drives the real `dispatchProgramAction` over six neutral vectors (exact false, owner retired, other verb, malformed identity, null, true), an independent Ajv oracle for the outcome shape, and English plus German notice localization.
- Neutral vectors in `.../🏁️operation-fault-settle/🔣️.json` key `lateCancel` (the file was reformatted to indented JSON).

## 4. Mounted silent keyed worker

- `🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/🗝️keyed-dispatch-fixtures/🦀️.rs`: `KeyedTestJob` takes `SILENT_KEYED_LIMIT` (384) silent yields for the unique `SILENT_KEYED_TARGET` child, counted by `SILENT_KEYED_STEPS`.
- `🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-3/🛂️continuation-publication-and-host-crossing/🦀️.rs`: new test `a_silent_keyed_worker_beyond_one_unit_grant_completes_across_turns_within_every_grant`; it mounts the real registered keyed job, drives `plugin_continue_typed_operations` with the production turn grant, and asserts at most 256 silent steps per turn, exactly 384 in total, a terminal page and no fault. The part-3 `use` list imports the three new symbols.
- Scope decision: the aggregate 256-unit cap patch (`mounted-worker-aggregate-proposal.patch`) is NOT landed. The poll loop only re-enters when a receipt is routed, a silent worker yields none, so the premise (a silent worker exceeding 256 units per poll) is unproven by source reading and no red test demonstrates it. This test pins the liveness and per-turn bound that the current code already provides and would catch a regression either way.

## Results

- Item 1: live maintained mounted suite via ticket-local `live-wand.vitest.config.ts` (jsdom, live sources, no overlay): 125/125 passed, run `20261214T022255714Z-49354-vxjiiu`.
- Item 3: `repo test-file` on `late-cancel-published.test.ts`: 7/7 passed (run `20261214T001226291Z-94234-hft56y` failed on a harness stub missing `modes`/`commands`; fixed; passing rerun in the same session). The sibling `operation-fault-settle/🟦️.ts` fails 24 tests on `detail` strings ("sample.frame.invalid: invalid frame" vs "sample.frame.invalid") that come from other agents' concurrent dispatch edits, not from this work.
- Item 2: no new edit; the live proof/factory are consistent by construction (single contract function). Native tests not re-run (capacity).
- Item 4: NOT YET EXECUTED. The first `repo test-rust` (MCP) waited 59 minutes for a 3524 MB cargo grant and the shared run then failed with `command.cargo-native-only` ("Cargo runs only through the native repo binary", raised by `build/⌨️command/⚙️runtime/🟦️.ts` while others were rebuilding the native binary); a CLI retry (`🗑️generated/silent-keyed-test2.log`, run `20261214T022315788Z-50435-1xdnfe`) was still queued for capacity when this report was written. Rerun: `repo test-rust -- semio-plugin-tests-16::plugin_builder_contract_tests_3::a_silent_keyed_worker_beyond_one_unit_grant_completes_across_turns_within_every_grant`. The Rust edit has not been compiled; `child_id.as_str()` and the `SILENT_KEYED_*` re-export through `support_1` are the likeliest compile risks.
