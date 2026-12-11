# Result LW: light tool queries and the memory warden (exit 143)

## Done
- Root cause found by reading the warden classification, not by reproduction. `repo tools exec --light` is handled by the native `repo` process (`try_light_exec`), which runs the tool as a child and takes no grant (by design, `repo tools exec --light`, registry `capacity` none/`lightExempt`). The warden knew only the bun "front door" form (`--semio-role=door repo <light operation>`) as a light door, and `tools exec --light` was not among them. Two consequences, both verified with `classifyWardenSubjectsV1` / `unadmittedWardenRootsV1` on a simulated table (before: `repo tools exec --light bun -- -e 1` -> its `bun -e` child is subject kind `bun-eval` (admission 512) and an unadmitted root, pid listed; after: no root):
  1. Any child of the query that classifies as a heavy kind (`bun -e`, `bun test`, a toolchain binary) was a root without grant, claimed and, when the host could not carry it, ended with SIGTERM (`reason: unadmitted`, 134 such cancels in alarms.jsonl on g1-server: 63 bun-eval, 61 cargo, 10 test).
  2. When the enclosing tree was signalled (the unadmitted `cargo test` that hosts the manifest-comparison test, scope tree), the light query below it (repo -> rustup) got the SIGTERM too, so the test saw the child exit 143 before its own end.
- Fix, schema-first from the door policy (`quiet` rows in `🚪️door/🔣️.json`, no hand-listed command):
  - `🚪️door/🛡️warden/🟦️.ts`: new `REPO_QUIET_WARDEN_DOORS_V1` (native `repo tools exec ... --light` before the `--` separator, and the bun-door spelling), included in `REPO_LIGHT_WARDEN_DOORS_V1`.
  - `🛡️warden/🟦️.ts` `unadmittedWardenRootsV1`: a process with a light door among its ancestors is never an unadmitted root.
  - `🛡️warden/⌨️main/🟦️.ts`: the quiet doors are added to the `never` table, so `planWardenSignalsV1` prunes the query and everything below it from every tree signal and the query is never a subject.
- Tests: `🧪️tests/🚪️door-capture/🔣️.json` (+6 cases: `tools exec --light`, option after the tool name, plain `tools exec`, `--light` only in the tool arguments, `tools setup --light`, native process line) and a new test in `🧪️tests/🚪️door-capture/🟦️.ts` (child of a light query is no root, plain exec still is, tree signal of the host cargo skips the query: `[20,21]` vs `[20,21,22,23]` without the table).
- No Rust twin: the warden classification exists only in TS (`⏸️pause/🦀️.rs` is pause only); the native `repo` needed no change.

## Verified by
- `repo test-file` door-capture (2 tests pass), grant-covers-life (7 pass), door-root (2 pass).
- 20 invocations of `repo tools exec --light rustup -- which cargo` before (load 77) and after (load ~70): all exit 0 both times. The failure did not reproduce in the loop, because the resident warden was not under memory pressure at that moment (state guard/ok); the bug fires only when a cancel happens during the run. The "after" loop therefore does not prove the fix; the classification tests do.

## Not done
- The resident warden process on g1-server still runs the old code; it picks the change up on its next restart or install (sources-changed handover). Re-run the 20-loop under a guard-level cancel after that.
- Not run: the full warden test directory, the TS door/startup laws (`🚦️startup`); the whole warden suite should be run before landing.

## Follow-up 3 (after INSTALL LANDED, generation 4cda01718eb4)
- The test-rust patch was already in the real file when I re-read it (no `timeout:10000`, signal in both assertion messages); I changed nothing. `repo test-file` on `🦀️test-rust/🧪️tests/🟦️.ts`: 22 pass, 0 fail.
- `🚦️startup`: 4 pass, 1 fail, now a different one: row `fleet-entry` loads 78 modules, limit 72 (`🚪️door/🧪️tests/🚦️startup/🔣️.json`). The fleet entry closure grew through other lanes' edits; my door file imports only a JSON policy and the warden is no part of that closure. Not fixed here (fleet owners: raise the budget or trim the closure).
- No INSTALL REQUEST (LW): the change is TS in the warden (self-adopting by source digest, already running) and the door policy helper; no sealed door entry and no Rust changed.
- My scripts moved from `🗑️generated/lw/` to `lw-scripts/` (logs deleted).
