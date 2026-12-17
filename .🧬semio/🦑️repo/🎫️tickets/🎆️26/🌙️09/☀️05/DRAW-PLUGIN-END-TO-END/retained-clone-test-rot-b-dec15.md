# Retained-clone test rot B (2026-12-15)

## clone-source-testing: compile fix
- `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/🧪️testing/🦀️.rs` line 128 included `♻️retirement/🧪️tests/⏱️work/🧫️fixtures/🔣️.json`. Commit `2dab52f8517` (`git log --diff-filter=DR`) moved the `selectedClose` fixture (rows of copy/capacity/release/depth) to `♻️retirement/🧪️tests/🧫️fixtures/⏱️work/🔣️.json` (fixtures-first layout, same content, schema in `♻️retirement/🧬️schema/⏱️work/🔣️.json`). The include now points there. Nothing was resurrected.
- Lines 137/150/156 (`../🎟️work/🧪️tests/🧫️fixtures/🔣️.json`) were already repaired by the concurrent work: `🔗️source/🎟️work/🧪️tests/🧫️fixtures/🔣️.json` exists now and holds all keys the tests read (`text`, `partialAdmission`, `closeDenial`, ...). No edit needed.
- Result: the crate compiles; lib 8 passed, `tests/` targets mostly pass. Three failures remain, all in test files owned by other modules that this crate hosts as `[[test]]` targets, and they are engine behaviour drift, not fixture rot:
  - `♻️retirement/🔢️array/🧪️tests/plain.rs` `primitive_fixed_array_batches_and_denies_without_moving`: `assert_eq!(w,1)` gets 40 (native discard progress now charges 40 work units per turn). The file was being edited by another agent (mtime 21:18) while the run was in flight.
  - `📽️projection/🧪️tests/record.rs` `native_large_array_placement_cancels_partial_prefix` and `..._retains_real_prefix_and_source`: `assert!(result.is_err())` on the foreign-bank `copy_into` no longer refuses.

## retained-map / retained-map-edit: oracle failures
Cause: environment, not drift. The three tests spawned `repo --service=off tools exec bun -- ...`. The installed `repo` binary (`~/.local/bin/repo`, plain rustc or `repo test-file` environment alike) answers `Unknown build option --service.` and exits non-zero, so `assert!(status.success())` failed with no diagnostic. The same oracle scripts run fine through `repo tools exec bun -- ...` (verified by hand: bun 1.4.2 from the tool registry, not on PATH).
Fix (siblings `list/persistent/traversal` and `sqlite-snapshot/transfer/receiving` already use exactly this form):
- Dropped `--service=off` from the three spawns (`🗺️ordered-map/🧪️tests/🔬️unit/🦀️.rs:67`, `✏️edit/🧪️tests/edit-support.rs:55`, `✏️edit/🧪️tests/🔬️unit/🦀️.rs:40`). Resolution of bun stays behind the tool registry, so it is cross-platform and zero-touch.
- Each spawn now pipes stderr and the assertion prints it: `assert!(r.status.success(),"oracle failed: {}",String::from_utf8_lossy(&r.stderr))`.
- Twins unchanged: the oracle scripts and corpus fixtures were not touched.

## Verification status
- clone-source-testing: compiled and ran (lib 8 passed; integration targets passed except the 3 drift failures listed above).
- retained-map (5 expected) / retained-map-edit (13 expected): the first run after the fix could not be completed. Before the fix the failures printed `Unknown build option --service.`, which proves the cause. After the fix every run was blocked by other agents' in-flight edits: `🧰️framework/Cargo.toml` lists the not-yet-existing member `♻️retirement/🛤️frontier/📦️packages/🦀️rust` (cargo refuses to load the workspace), and later `repo tools exec` itself broke on a missing module `🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/../⏱️schedule/🟦️.ts`. Rerun: `rc-crate-tests-dec15.sh <mb> b-map -p semio-framework-value-retained-map -p semio-framework-value-retained-map-edit` once both settle.
