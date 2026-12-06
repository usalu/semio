# 🧾 Native Gates Rerun 2026-12-04/05

## State
Host wedged (t toolchain image detached, diskarbitrationd spinning, load ~50); runs killed at the coordinator's request. Rerun after reboot.

## Per-gate table
| Gate | Status | Evidence |
|---|---|---|
| ts:process-js:test | not green; owned by another agent (`native-d1204-ts2` failed, 5 h spin) | not rerun by me |
| ts:typecheck | not green; fix applied (below) but verdict pending, other agent | `acc-native-d1204-ts-ts-typecheck.txt` (pre-fix exit 2) |
| rust:bridge | PASS (status 0, 07:48, `native-d1205-r1`) | `acc-native-d1205-r1-status.txt` |
| rust:ext-metal / wood / robotic / concrete | not run (r1 stopped during metal; r2 never recorded) | |
| rust:catalog-json-oracle, shared-typed-operations, process3d, hub | not run | |
| rust:hub-descriptor | descriptor regenerated check: Process pair unchanged, `descriptor_is_fresh` verify exit 0 | `descriptors-d1205c/verify-process.txt` |
| rust:demonstrator-descriptor | descriptor regenerated, `descriptor_is_fresh` verify exit 0 (emit run exit 101 is expected: stale before copy) | `descriptors-d1205c/verify-demonstrator.txt` |

## Fixes
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧊️frozen/📋️used/🟦️.ts`: import and `@see` path to `🤝️shared-worktree/🔁️replica/🚒️edit-health` had one `../` too many (plan could not continue; broke every `repo run`/`repo typecheck`).
- `🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs` line 435: `FRAMEWORK_FAULT_NOTICE_LABELS` declared `[_; 110]` but fixture and table hold 111 entries (E0308 blocked every cargo build depending on kernel-history).
- `🌎️hub/🧩️compositions/🎪️demonstrator/🧩️component/🛂️.descriptor.semio` regenerated via `regen-descriptors.sh demonstrator process` (official `repo run workspace:components describe` is refused: 1570 projects exceed the 1000 budget).
- Not mine / blockers seen and since cleared by others: xlsx `Expr::SheetSpan` (compiles now), store `ARTIFACT_ENVELOPE_RETAINED_SNAPSHOT_MAXIMUM_BYTES` re-export (document-size agent).

## Finding: the "stalled `source.inventory.imports`" run
Not a stall in that phase: it is synchronous and had finished. The heartbeat prints the last profile phase started, so the label stays stale. Time went to graph-slice reads under load and a `repo cache gc --area=source-snapshots` pre-step (disk 18 GB free). No source change made.

## Post-reboot rerun commands
```
cd "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"
repo capacity status            # confirm the t image is attached and load is calm
repo cache gc                   # if /System/Volumes/Data free < 15 GB
V=native-d1205-r3 ACC_ONLY="rust" ./acceptance.sh > 🗑️generated/acc-native-d1205-r3-run.txt 2>&1 &
V=native-d1205-ts3 ACC_ONLY="ts" ./acceptance.sh > 🗑️generated/acc-native-d1205-ts3-run.txt 2>&1   # after the ts agent hands back; one cargo job at a time
cat 🗑️generated/acc-native-d1205-r3-status.txt
```
Triage by area: process3d STEP round trip and document-size limits belong to the other agents; note and move on.
