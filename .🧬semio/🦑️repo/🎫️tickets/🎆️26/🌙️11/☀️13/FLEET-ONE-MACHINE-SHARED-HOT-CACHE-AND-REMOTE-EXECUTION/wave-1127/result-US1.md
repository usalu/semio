ready to land: /Users/ueli/semio-wave-sp/1204/US1/stage (typed receipt only; the dominant root cause is not isolated yet, see section 3)

# US1: typed key-failure receipt for the `unreadable-source` catch-all (12/04)

Queued as `US1 ... LP1b,N5b` right after `UC1`. Stacked on N5b (chain rule): N5b edits the same catch line, the `UnitEventV1` type and the `Event` schema, so the base of those three files is N5b's tree file. The two UC1 test files are not touched, so no UC1 dependency.

## 1. What changed (schema first)
- `🧬️schema/🔣️.json`: new `KeyFailureCause` enum (entry, tree, extern, missing, denied, descriptors, toolchain, other; EN/DE `$comment`), `Event.cause` and `Event.detail` (first error line, at most 200 characters).
- `🔏️key/🔗️sources/🟦️.ts`: `UnitKeyFailureV1` (typed error), `keyFailureV1(error, crate)` returning `{cause, crate, detail, skip}`; untyped errors are classified by their Node error code (ENOENT/ENOTDIR missing, EACCES/EPERM denied, EMFILE/ENFILE descriptors, else other), so no exception is left without a cause.
- `📜️script.ts`: the catch now writes the bypass event with `reason: unreadable-input` plus `cause`/`detail` and counts the skip as `unreadable-<cause>` (replaces `unreadable-source`/`unreadable-extern`). Throw sites are typed: root source (entry) vs oversized input tree (tree), extern digest (extern), compiler identity probe (toolchain).
- `💾️store/🟦️.ts`: `UnitEventV1` carries `cause?`/`detail?`.
- The skip counters already are one file per reason name, so `repo fleet status` and `build-counters.json` show `unreadable-<cause>` without further wiring. The fleet metric catalogue (`cache.skip.*`, in fleet-status and dashboard schemas) still folds unknown names into `cache.skip.other`; adding `cache.skip.unreadable-*` there is a follow-up in other lanes' files and was not done here.

## 2. Tests (fail before, pass after)
- `🔏️key/🔗️sources/🧪️tests/🟦️.ts` (+1 test, 7 pass): classification checked against Python's `errno` names on the same files, typed errors, first-line cut, schema enum.
- `🧪️tests/🧾️key-receipt/🟦️.ts` (new, 4 pass): `wrapRustcV1` with a fake compiler; scenarios entry, extern, toolchain (identity probe exits 3), denied (mode 0). Each asserts the event validates against the `Event` schema, `reason`/`cause`/`crate`/`detail`, and that the skip counter is exactly `unreadable-<cause>: 1`. Against the live script the first two fail (`cause` undefined; reason `unreadable-input: extern absent`).
- Also run: failure-event and counters tests pass except the python ledger test (5 s timeout at load 45); `🧳️portable` has one red (`determinism contract`, rustc scratch compile, same scratch-toolchain fault UC1 fixes). Both are in files and paths I did not touch.
- Stage-restricted `tsc` (5 files, overlay, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`): only the two known `headroom` errors, none in my files. Overlay deleted.

## 3. Measurement: what `unreadable-source` is made of
- Counter file on this machine: 593, last increment 2026-11-25 23:49, created with the counter on 11-23 (E74). TP1's 58 % is a cumulative count; there has been no `unreadable-source` increment on this machine for 9 days despite tens of thousands of units. What this machine skipped as "other" in the last 24 h is `bypass-no-artifact-messages` (173, last 12/04 06:20) and the `upload-entry-*` churn.
- Only surviving evidence of the cause: lane `pcb9e70`, the 8 `bypass unreadable-input` events at 11-25 23:48:27..23:49:21. They are the first 55 s of that lane log, every unit in the window bypassed (7 different crates: stdio contract assembly/native_print/list_delta/part21/dwg_snapshot, test_fixtures), no hit or miss between them, and normal afterwards. That is a global transient (everything fails for about a minute), not a per-crate source problem. The event keeps no message, so the exact exception is lost.
- Probed today (overlay, real files): unit key sources of 5 of those crates and of test-fixtures build without error (1 to 24 files, 3 to 60 ms), so the cause is not a property of those sources. The oversized-tree path (`MAXIMUM_TREE_FILES_V1`) only exists since 12/02 and so did not cause the 11-25 burst.
- Reachable throw sites that match a global transient: the compiler identity probe (`toolchainIdentityV1`, a bare `spawnSync`, no retry, throws `Compiler identity probe failed`; only used when the launcher does not state `SEMIO_UNIT_CACHE_TOOLCHAIN`) and unguarded `readFileSync` in `digestFileV1` (EMFILE/ENFILE under a process burst). Neither can be confirmed from the old logs, so I did not change their behaviour.
- A real cargo run was not possible in the time: `cargo` needs the registry for the workspace resolve (offline fails on `zip`), and a launcher run would use the live sealed script, not the stage.

## 4. Next step (no guess shipped)
After landing, the next fleet report splits the 11414 per 24 h by `unreadable-<cause>`, and `x/<lane>.jsonl` bypass events name the crate and first error line. Then fix the dominant cause (likely a retry with backoff in the toolchain probe or in `digestFileV1` if `toolchain`/`descriptors` dominate). Until that data exists a retry would be an unverified change to the hot key path.

## 5. Notes for the train
- PS1b, S2 and N5b all remove `placement("unreadable-input");` on the same catch line; US1 sits on N5b. PS1b and S2 touch the same line (identical removal) and will need a restage if they land after US1.
