# Red tests (global list, keeper: ab80760a)

State 22 Dec, written without running anything. L = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`, H = `L/🏗️build/🌡️host-capacity`.

"Capture" = red in the source snapshot 231caae42c83 (14:29). **yes** = seen or provable from the snapshot's files; **likely** = the test file is identical there, but nobody ran it on the snapshot.

## Red

| # | Test (and case) | Since | Cause | Capture | Owner |
| --- | --- | --- | --- | --- | --- |
| 2 | `H/🧪️tests/🟦️.ts` "install of the repo binary is booked at its own floor" | ≤16 Dec | real fault: `installFloorMegabytes` missing in the policy; patch `ports/cache-gc/install-floor.patch` | yes | ab80760a (turn 14) |
| 4 | `H/🧹️disk-watermark/🧪️tests/{🎯️image-areas,🛟️floor,📥️inode-admission.test.ts,🟦️.ts}` | 775 (17 Dec) | implementation removed with 775; see `watermark-restore.md` (restored or retired there; current result not verified by the keeper) | yes (missing exports) | a0ec3b6d2206ef378 |
| 5 | `H/💽️disk/🧪️tests/🛟️sparse-discount/🟦️.ts` | before 774 | `discountSparseGrowthV1` exists in none of 774, 775, 781; verdict: retire (would let commands wait on less than the free disk), the harness refused the removal; a person must delete the file | yes | a0ec3b6d2206ef378 |
| 7 | `L/🏗️build/🌐️remote-execution/🛰️sidecar/🧪️tests/🟦️.ts` "agent must join and report" | 22 Dec | needs a build: "runtime pin differs, rebuild" (stage native exit 127) | likely | ab80760a (after "install done") |
| 8 | `L/🏗️build/🌐️remote-execution/🚀️offload/🧪️tests/🌐️cluster/🔏️signed-fleet/🟦️.ts` "requester compiled nothing" | 22 Dec | offload part fixed (scratch partition not attached on macOS). Still open: the unit upload fails `upload-entry-gone`, so `ac.puts` is 2 instead of 3 (a lost cache entry). **Skips below the disk reserve: there its workers start a real `repo cache gc`** | likely | ab80760a |
| 9 | `L/🏗️build/🔌️backends/🧪️tests/🟦️.ts` "neutral files never name a backend" | not known | `🌐️remote-cache/💾️store/🟦️.ts` has the CAS keyspace "nx" (lines 30, 562, 570) (key space "nx" becomes "tasks", decided) | yes | ab58e21b510899070 |
| 14 | `L/🏗️build/🚀️bootstrap/🧪️tests/🟦️.ts` (2 cases) | not known | need the parent script invocation; also run from the checkout root (`process.cwd()` is the source root) → **green** 4/4 (the file declares its test birth) | likely | a6d49a041d2556a1f |
| 15 | `L/🏗️build/🚀️bootstrap/🧪️tests/🎟️install-capacity/🟦️.test.ts` (1) | not known | a failed material phase now also closes the invocation with its error; the test expects that → **green** 3/3 | likely | a6d49a041d2556a1f |
| 16 | `L/🏗️build/🚀️bootstrap/🧪️tests/🔁️source-change/🟦️.test.ts` (1) | not known | outdated: expects `requestedScope,left-1)`, source passes `{...preparation,restarts:left-1}`; fix prepared, not applied (`ports/developer-tools/rest-of-gate.py`) → **green** 2/2 (fix applied) | yes | a6d49a041d2556a1f |
| 17 | `L/🏗️build/🕸️graph/📥️inference/🔖️stamps/🧪️tests/🟦️.ts` (1) | not known | old count of graph host files; four graph files claimed by no inferrer (real) → test states the members; 22/22 with `ports/developer-tools/turn12-graph-stamps.patch` applied in memory, red until turn 12 | likely | a6d49a041d2556a1f |
| 3b | `🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/🟦️.ts` "a cancelled capture rejects and leaves no directory behind" | ≤22 Dec | flaky, about 1 run in 6, also without turn 1: a file read or ledger write that is running when the caller cancels rejects with the runtime's AbortError, not the caller's reason; repaired 22 Dec (`hashFileV1`, `writeCheckoutRowLedgerV1` rethrow the reason) | yes | a530 (fixed) |
| 18 | 24 cases in 15 files below `L/🏗️build/🌐️remote-cache` and `L/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet` (names: `remote-store-reds.txt`) | not known | 10 repaired, 14 open: see `remote-store-reds-causes.md` | not checked | a0ec3b6d2206ef378 |
| 19 | `L/⚡️caching/🚀️bootstrap/🛠️tools/🦀️rustup/🧪️tests/🟦️.ts` (2) | not known | no test birth declared → **green** 20/20 | not checked | a6d49a041d2556a1f |
| 20 | `L/⚡️caching/🚀️bootstrap/🛠️tools/🔗️activation/🧪️tests/🟦️.ts` (2) | not known | invocation message; green on rerun without a change of mine, cause of the earlier red not established → **green** 4/4 | not checked | a6d49a041d2556a1f |
| 21 | `🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/dependency-binding-stage.test.ts` "a source cut omits only the reserved dependency link of a package owner" | before retention patches 1–3 (23 Dec) | environment: `requireTestToolV1("python")` finds no locked Python test environment for this checkout (`repo dependencies sync --all` provisions it, not run); one earlier run hit the 5 s limit instead | not checked | environment |

Not red (23 Dec): the three `damaged generation: …-while-held / …-running-process` cases and "the full check of an unchanged generation …" of `checkout-snapshot/🧪️tests/damaged-reuse.test.ts` fail only when `SEMIO_LANGUAGE` is set (they expect both languages); without it 9/9 pass. "Go itself finds the held go.work" passed on the live tree.

## Off the list

- Row 6, fixed by ab80760a: closure-law computed-site table completed, two built import paths made literal; green.
- Rows 10-13, green per ab58e21b510899070 (22 Dec, after `apply-red.py`): engine-digest 12/12, texts 3/3, activation 4/4, nx-engine 19/19. Row 13 changed the law: edits are named, not refused. Row 9 stays red until turn 7.
- Row 3, fixed by ab80760a: the reclaim child run hung because Bun never ended the stderr pipe of the exited child; every wait now has an end (`🧪️tests/🛬️settle`). `🧹️disk-watermark/🧪️tests/🟦️.ts` 31/0, so its part of row 4 is green too.
- Fixed by ab80760a; the fixes are in the capture: 6 gate cases of `H/🧪️tests/🟦️.ts`, host-policy image ceiling, admission `run-record`, cargo-inspection request reader, resident-servers guard, watermark host-bound, disk-recovery held lanes.
- Retired by a0ec3b6d2206ef378 (files gone): compact-backoff, handoff, growth-rate.
- Now green (a849): bazel storage, current-never-builds.

Not swept: capacity subfolders other than those named above.

## Dashboard terminal laws, round 0b (a6e67, 22 Dec): repaired, not compiled

`repo-dashboard-terminal-laws`, 164 passed, 6 failed. L = `🖥️terminal/🧪️tests/🔬️unit`.

| Test | Verdict | Cause | Repair |
| --- | --- | --- | --- |
| `matching_stop_can_be_sent_before_large_transcript_replay_finishes` (case "epoch-after-the-unchallenged-page-is-not-proof") | test outdated | Fixture of 21 Dec 02:39 expects a Stop at replay end after an epoch marker that no roster follows. The stop-authority rule of 04:31 (`dec21-dashboard-stop-roster-authority.md`) withdraws the confirmation at every marker. The daemon always sends marker and roster together (`list_attached`), so the case cannot occur; the intent is dropped with "stop expired". | fixture: last step sends nothing |
| `the_launched_task_advertises_stop_through_pending_and_running` | test outdated | A running task with pid and start time is stopped with `StopRun` (guarded), since before 775; the test waited for `TaskAction::Stop`. | expects `StopRun` |
| `overview_keeps_the_same_task_when_its_ready_child_disappears` | test outdated | same | expects `StopRun` |
| `confirmation_is_operable_with_the_mouse` | program wrong | The cached form projection skipped the repaint after a click on the confirm screen, so the list kept the clicked row selected. | `click_launcher` drops the cached projection |
| `p2_7_the_limit_is_checked_before_a_window_exists_and_a_failed_send_is_kept_for_the_reconnect` | test outdated | A failed start no longer sets a notice (781 and now); the pane says "start queued". | asserts `selected_start_status` |
| `starting_a_monitored_task_matches_the_daemons_bound_identity` | test wrong | It built a repository below the test artifact folder inside the ticket; the policy path exceeded the 256 UTF-16 units `default_build_tool` allows. | builds it in the canonical temporary folder |


## Safety: tests that start real workers (22 Dec 18:20, ab80760a)

- A worker (`sidecar agent`) below the disk floor starts its own `cache-images` collection: the installed `repo cache gc`, **not a dry run**, also when its workspace is a scratch checkout. My runs of signed-fleet did this; the last two processes pairs ran about 4 minutes before I stopped them. What they removed cannot be reconstructed (the scratch folders and output are gone). signed-fleet now skips itself there; other tests that start a sidecar agent are not checked. The product needs a rule: a scratch or test checkout never collects the machine.
- `💻️client/🔌️mcp/🔨️build/📦️release/🟦️.ts` declared `retained` twice (saved 16:18), the module did not load; author not found (`claim who`: nobody). One-word rename to `manifest` left in.

## Tests that can start a sidecar, warden, daemon, `repo` or a collector with the real HOME (22 Dec, ab80760a; read-only scan, NOT checked)

Do not run any of these until it is checked. Found by text patterns (a process or real port is used and the file sets no HOME): a candidate list, so it may include harmless ones and miss a test that starts a process through a helper. Paths below `🧰️framework/`. Self-collection needs a fleet store: files naming `SEMIO_FLEET_STORE_ROOT` and a sidecar come first.

First:
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🪂️sealed-fallback/🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🧪️tests/🟦️.ts`

**collector** (34)
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/♻️auto-reclaim/🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🛂️admission/🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🗃️replica-store/🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🗜️image-compaction/🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🛟️fallback-builds/🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🧪️tests/🌊️volume-floor/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🧪️tests/📁️directory/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🧪️tests/📥️need/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🧪️tests/🔗️run-references/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🧪️tests/🗂️task-views/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🧪️tests/🗑️staging/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🧪️tests/🧺️bun-cache/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🧪️tests/🧽️test-scratch/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🧪️tests/🪦️retired-volume/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/reclaim-output.test.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/📡️offline/🟦️.test.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧪️tests/🚦️trampoline/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🏷️checkout/🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/🦶️footprint/🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🛌️idle/🔒️single/🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧪️tests/💰️budget/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧮️sweep/🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🏗️build-outputs/🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🧪️tests/class-set.test.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🧪️tests/👯️fsmonitor-daemons/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🧪️tests/🔁️implementation-refresh/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🧪️tests/🔄️stale-daemon/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🧪️tests/🖼️cache-images/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🧪️tests/🚀️implementation/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🧪️tests/🧟️leaked-processes/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🧱️repository-partitions/🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧪️tests/🧷️packgate.ts`

**daemon** (4)
- `🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧭️cli/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧰️harness/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🥾️provision/🧪️tests/🟦️.ts`

**repo-cli** (31)
- `🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/go-workspace-root.test.ts`
- `🔨️modules/🏃️process/💾️state/🤝️handoff/📤️publication/🧹️markers/🧪️tests/🟦️.ts`
- `🔨️modules/🏃️process/💾️state/🤝️handoff/📤️stage/🧪️tests/🟦️.ts`
- `🔨️modules/🏃️process/📦️artifacts/📤️publication/🧪️tests/⚛️atomic-replace/🟦️.ts`
- `🔨️modules/🏃️process/📦️artifacts/🗂️files/🧪️tests/🟦️.ts`
- `🔨️modules/🏃️process/🧪️testing/🔒️reinstall-optout/🧪️tests/🟦️.ts`
- `🔨️modules/🖱️ui/🎬️scene/✂️text-splice/🧪️tests/🟦️large-draft.test.ts`
- `🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🚪️gateway/⏳️early/🧪️tests/🟦️.test.ts`
- `🛍️products/💻️os/🔨️modules/🏪️store/🕰️history/🎮️command/🧪️tests/📐️syntax/🟦️.ts`
- `🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/⚖️comparison/🧪️tests/🟦️.test.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/🧪️tests/🚫️raw-cargo/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🎟️reservation/🧪️tests/🔏️proof/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧪️tests/🪆️nested/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/🧪️tests/📋️owner-cmd-policy/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🧪️tests/🧭️help-offline/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧱️stage-quiet/🧪️tests/🟦️.test.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🖼️image-slack/🧪️tests/♻️reclaim/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🔏️identity/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🚪️command/🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🧪️tests/🌐️globals/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/⏭️advance/🧪️tests/🟦️.test.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🧪️tests/🔭️status/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧷️format-stamps/🔄️reexec/🤝️supervision/🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧪️tests/checkout-stage-pressure.test.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🕸️dependencies/🧪️tests/🔬️testkit-feature-gate/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧪️tests/🔐️workspace-lock/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🔬️workspace-contract/🏗️shared-fixtures/🟦️.ts`

**repo-cli,collector** (1)
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🧪️tests/🟦️.ts`

**sidecar** (11)
- `🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🚦️io-driver/🧪️tests/🔬️unit/🦀️.rs`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🪂️sealed-fallback/🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🧪️tests/⏱️shutdown/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🧪️tests/🌳️runtime/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🧪️tests/🛟️handover-failed/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🧪️tests/🤝️handover/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🧪️tests/🫱️launcher-handover/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🩺️listener-watch/🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🧪️tests/💽️disk/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔐️access/🧪️tests/🟦️.ts`

**warden** (7)
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/⏱️overhead/🟦️.ts`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/⏲️pace/🟦️.test.ts`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🚨️runaway/🟦️.test.ts`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🟦️.ts`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🤝️cleanup/🟦️.test.ts`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🤝️handover-diagnostic/🟦️.test.ts`
- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🧱️containment/🟦️.test.ts`


## Release tests before the joint install (a530, 22 Dec, live tree)

`R` = `💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests`. All five were outdated tests; no release code changed. None can break the install or pass a broken binary.

| Test | Cause | Repair |
| --- | --- | --- |
| `R/compiler-case.test.ts` "decides the native fallback before any admitted work" | turn 1 (a530): the native route builds through `built(…)` in the fixed folder, the test matched the old call text | new call text expected |
| `R/production-preflight.test.ts` "a managed check refusal or cancellation…" | turn 1 (a530): `withCheckoutBuildRootV1` was not a stubbed port, so the real one got an empty cut | stub added, last test only |
| `R/authored-progress.test.ts` "progress callback through its held artifact plan" | turn 1 (a530): the finished build is kept after a failure; the one `rm` left clears it before the plan | event is `cleared`, order `names, cut, cleared, plan, produce` |
| `R/🟦️.ts` "public door delegates only the default release digest", "configured public release…" | `ports/native-run/4-recovery-flags.patch` (not turn 1): a flag the recovery route cannot honor is refused, no longer planned under Nx | 4 rows carry `refused`; `FrontendRouteCase` got that optional field |
| `R/install-route.test.ts` (4) | red only in the scratch clone; 4/0 in the live tree | none |

## Scratch-checkout guard (22 Dec, ab80760a)

`repo cache gc|dedupe|cas gc|disk` now refuses (exit 3) from a scratch or temporary checkout, ledger or home, except `gc --offline --area=<own areas>` or a throwaway `--store`; the worker's self-collection there is a dry run; removals are journalled in `collector-journal.jsonl` beside the capacity ledger. Guard tests `🧱️scratch-checkout`, `📒️journal`, `🧺️fleet-collect/🧱️scratch-guard` green, each guard seen red when taken out. `🧪️tests/🧊️rust-image` now passes `--offline` and has not been run. Signed-fleet may only be run again above the disk reserve until the installed binary's behaviour with the guard is confirmed.

- `🛰️sidecar/🧪️tests/🟦️.ts` (the one file read as unsafe): every child now gets its own HOME below the test folder; not run yet.

## Replica daemon, Rust (22 Dec, a3eb3d)

- `a_daemon_started_after_hours_off_sends_new_files_with_the_changed_ones_and_takes_later_commits` stays red until turn 2 returns. Real order fault of the current daemon: publication by path sends `app/×20`, `unrelated.txt`, `zlib/×20`, so importers leave before their new modules and the old window of 40 is exceeded by one. `ports/partial-batch/daemon-three-repairs.patch` fixes the order and tightens the assertion; it passed there.
- `a_mass_delete_pauses_until_the_operator_confirms`: one-off (only in the round without the git time limit, 19:05), unexplained. Repeat ten times under load later.

## Failures of the removal-law group runs, sorted by cause (22 Dec, ab80760a)

Sandboxed group runs (writes only in scratch, no `ps`/`lsof`/`hdiutil`), all files of a group in one `bun test`. After the generations schema stood still, `dependencies` went from 59/95 to 305 pass / 52 fail (b). Only three failures differed with my removal door switched off; those are repaired. Causes: **a** sandbox or scratch home or the combined batch, **c** real fault, **d** outdated expectation, **?** not diagnosed. "probe" = checked with one small script, the rest by reading.

### (c) real faults: repaired in `ports/cache-gc/lost-behaviour-and-stale-tests.patch` (not applied, save pause)

The tests arrived with 95907161be5; the behaviour is in none of 53df9fd9c7c, 95907161be5, a4148354808, d9a463a0f42 (the lost-commit comparison could not see it). Each file passed alone on the patched copy.

| Test | Fault | Repair |
| --- | --- | --- |
| `unit-cache/🧹️gc/📏️tree/🧪️tests/🔁️resilient-removal` (load error) | `removeTreeResilientV1` missing: `ENOTEMPTY` aborts a collection | retry with declared backoff, rename aside |
| `cas/📌️pins/🧪️tests/🚧️bounded` | `pinCasV1` ignores the byte bound | oldest prefix that fits. No production caller passes a bound yet (the unit-cache uploader is the candidate) |
| `cas/📒️ledger/🧪️tests/🤫️idle-compact` | compaction rewrites an unchanged base segment | write only when the content differs |

### (d) outdated expectations

| Test | Cause | Repair |
| --- | --- | --- |
| `unit-cache/🧹️gc/🪢️supersession` "a hit on a key refreshes its stored time" | fixture entry without outputs (schema requires one) | in the patch (probe: `invalid-entry` before, pass after) |
| `cas/📌️pins` "a pin names its holder by pid and creation time" | expects a pin without `startMs` to be read: legacy support | in the patch |
| `cas/🏝️allocated`, `🧊️owned-volume`, `🪢️host-bound-cap` (load errors) | exports of the ended disk-image volumes. `partition.hostBound` is still read but never set | retire the three tests and the dead `hostBound` branches |
| `disk-recovery` image-slack cases (about 15) | the schema no longer declares `regrowProfiles`, `servingProfiles` and more (image era ended) | retire `🖼️image-slack` with its test |
| `fleet-collect/🧪️tests/🔄️stale-daemon.test.ts` (load error) | old duplicate of `🧪️tests/🔄️stale-daemon/` (`staleDaemonDecisionV1` is now `decideStaleDaemonV1`) | retire the old file |
| `dependencies/💾️storage` `📈️profile`, `🔗️retained` | assert source text that has moved | rewrite against behaviour |

Found by reading, not run: `♻️reset/🧰️maintenance` still calls `imageSlack.reclaimProfiles.includes` / `servingProfiles.includes`, both gone from the schema, so a reclaim that cannot run online ends in a TypeError. Belongs to whoever finishes removing the image era.

### (a) environment: not faults of the code as far as seen

| Test | Cause |
| --- | --- |
| disk-recovery "run records and ticket output are registered writers", retirement "real process names ticket folder", `dependencies` "no readable process table" | `spawn ps` refused by the sandbox |
| disk-recovery hdiutil cases | `hdiutil` refused |
| cache-gc `lanes-in-use` "which processes use a folder"; fleet-collect `leaked-processes` real port | process listing (likely) |
| fleet-collect `repository-partitions` (2) | probe outside the sandbox: the dry run lists all four partitions; the real run was not repeated |
| unit-cache `🎯️selected` (2 of 3) | `mkdtemp` into a ticket folder refused |
| `dependencies` 21 × "Build test receiver admission closed" | several files in one process: the receiver closes after the first file (run one by one) |

### (?) open, to run one file at a time after "install done"

`disk-recovery` "quiet same-volume snapshots" (1 ≠ 0), native-shards "Exact funded Nx native sibling required", "JSON Parse error: Unexpected EOF" (oracle output) · `cache-gc/🧊️rust-image` unowned mount placeholders · `unit-cache`: `🎯️selected` "{} is not iterable"; pressure relief answers `enough` instead of `collect-now` (the function swallows every error as `enough`: a fault of its own to look at); detached collector; `host-relief` floor 2 GiB against 20 GiB (vectors state `{16 GiB, 10 %}`, the code reads the repository host floor `{16..32 GiB}`); out-of-space retry (the code retries only when the collection freed something, the test always: decide which rule holds) · `dependencies`: `🌱️seeded` size, `🔗️pair/retry-diagnostic`, `🚧️fence`, `🚰️deferred-flush` 17 ≠ 15, `🧹️retirement/📄️generation` `lstat '/store'`, `🧹️retirement/🪢️custody` and `🧫️private-repository` cases without a message.

## Leftover processes of the 19:5x batches (22 Dec, ab80760a)

- Pool test grandchild (pid 80608/80610): the sandbox refuses `ps`, so the runner could not end the tree. Saved in the tree: the case ends the grandchild in every outcome and both children end themselves after 60 s. Not run.
- Real ledger: the resident warden of the real machine reads the whole process table; a heavy tree without a grant in **its** ledger is claimed (`unadmitted-run`), whatever home or ledger that process uses. It books at least `unadmittedNeedMinimumMegabytes` (1,024). The idle rule never released it because the warden's own claim made the tree count as admitted. Saved in the tree: the claim no longer counts for idleness, and an idle tree (orphaned or not) gives its claim back. Idle laws 6/6; the mounted loop law is in `ports/cache-gc/warden-idle-law-and-git-fsmonitor-law.patch` (passes on a scratch copy).
- git-named-member: the hung run used the copy `hm/co` from 18:23, whose git module still set `core.fsmonitor=true` in a temporary checkout. The environment cannot reach it: the module deletes `GIT_CONFIG_*`. The live module already writes `false` there; the same patch adds the law for it (not run).

## Three red TypeScript cases seen after the guard patch (a3eb3d, 22 December)

All three are older than today's changes: compared with `git show` against `f7277870b18` (03:05), nothing was run on the old tree.

| Case | Why it is red | Evidence |
|---|---|---|
| testkit feature gate › no production manifest enables a testkit outside dev-dependencies | real leaks in seven manifest lines under `✏️s/🔌️plugins` and `💻️os/…/reactor/🏃️runtime` | the test file is unchanged; the four manifests checked hold the same leaking lines then and now; the scanner differs only by the named repository of its `git ls-files` |
| testkit feature gate › cargo metadata agrees with the scanner | the test starts `repo cargo --store=shared` without `--configuration`, which the launcher requires | test and request schema unchanged |
| ticket-output guard › the sweep and the collection agree with the local output policy | the local-output policy lets an abandoned open ticket be removed under disk pressure, the ownership table refuses `sweep` on an open ticket | policy, both schemas, fixture and test unchanged; the guard differs only by the named repository of its `git ls-files` |

## 22 Dec, 20:50: second install attempt, "Retained Cargo check source changed"

The fixed build root (`📸️checkout-snapshot/🪞️build-root`) copied its files writable; the frozen release check at the end asks for write-protected ones (`immutableFiles`), so an install through the fixed root could never pass. Repaired: `🩹️apply` writes 0444/0555 (Windows keeps writable, a protected file cannot be replaced there), kept files get the mode without a new time, and the root is checked with `immutableFiles` before the build instead of only after it. Laws: `🩹️apply/🧪️tests` (every case) and `🪞️build-root/🧪️tests`; red 11 of 11 before, green after.
The first attempt (20:12) failed at the names check: `ReceiptV1` in `📸️checkout-snapshot/🟦️.ts:251`; `install-repo.sh` now runs that check first.

## 23:25, 22 Dec: replica-daemon tests are locked

Every Rust test of `semio-framework-replica-daemon` that calls `run(…)` starts the machine-wide git-fsmonitor reaper with real ports; it can end monitor processes of real checkouts. Nobody runs tests of this crate until the sync session's patch is in. Also reported there: `🚶️walk/🌿️git/🦀️.rs:8` starts git with a working folder only (reads), `🌿️git/🗂️history-paths/🦀️.rs` near 164 has a raw `git commit` in an inline test.

23:40: the repair is `ports/sync-chain/00-test-isolation.patch`, part of turn 5. The lock on replica-daemon tests ends only in trees that contain it, after its own tests are green; the live tree stays locked until turn 5 is applied.

00:1x, 23 Dec: replica-daemon tests are unlocked in copies with 00-test-isolation.patch and the present compile-fixes.patch: 69 passed, 1 failed (`a_daemon_started_after_hours_off_…`, waits for turn 2), no monitor missing. The live tree stays locked until turn 5 is applied.

00:42, 23 Dec: turn 5 is live, so the live tree contains the isolation. The lock on replica-daemon tests ends for the live tree as well. Known red: `a_daemon_started_after_hours_off_…` (turn 2). sweep and chaos scenarios stay banned.

## Dependency and registry reds after turn 5b (aadd8, 23 Dec)

Run in the live tree, one file at a time. All of them are also red in a clone without turn 5b (file by file; failing names not compared one by one). Paths below `L/⚡️caching/🚀️bootstrap/📦️dependencies/` unless they start with `L/` or `framework/`. Green now although red in the clone: `💾️storage/📥️read-context`, `💾️storage/🧹️retirement/🧪️tests/🪢️custody`, `🌱️seeded` (repaired), `L/🎛️commands/🗂️registry/🧪️tests/🟦️.ts`. Run before turn 5 and ab80's patches.

| file | cause (first line of the failure; not examined further unless said) |
|---|---|
| `framework/🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🧪️tests/🤝️peer-roster` | imports `withPeerWrittenArtifactRelativeDirectoryV1`, which `📁️descriptor/🟦️.ts` does not export |
| `🎯️scopes/🧪️tests` | `progress-continues-past-three` (4 pass, 1 fail) |
| `🏗️native/🌐️system/🧪️tests` | expects an English sentence, gets the error key `…supported-linux-package-manager-required` (7 fail) |
| `💾️storage/🧪️tests/🏭️producer/*` (10 files) | the command passes, then teardown `fs.rm` of the fixture root answers `ENOTEMPTY` (2 pass, 2 fail each); why is not established. The harness also lacked the announcer of turn 5b; added 23 Dec |
| `💾️storage/🧪️tests/👓️reading` | `lock:all` (53 pass, 36 fail) |
| `💾️storage/🧪️tests/📈️profile` | no `binding-profile` line is printed |
| `💾️storage/🧪️tests/📏️paths`, `🔭️providers`, `🚧️fence`, `🟦️.ts` | `Original parent Script process invocation required`: these need the build CLI's invocation and fail under plain `bun test` |
| `💾️storage/🧪️tests/🔗️pair/🟦️.ts`, `retry-diagnostic.test.ts` | `Binding retry owner missing` |
| `💾️storage/🧪️tests/🚰️deferred-flush/stage-flush.test.ts` | expects 15, gets 17 |
| `💾️storage/🧹️retirement/📄️generation/🧪️tests` | `lstat '/store'`: the fixture's store path does not exist on the host |
| `🔌️managers/🧪️tests` | `bun install` case (90 pass, 5 fail) |
| `🚦️concurrent/🧪️tests/📖️reader/🟦️.ts` | a helper process that needs arguments, not a test: a runner should not pick it up |
| `🧪️tests/cancellation.test.ts` | expects reason `signal`, gets none |
| `🧪️tests/🟦️.ts` | `Native storage sibling parent root must be the mount directory of its image` (11 pass, 4 fail) |
| `🧾️incremental/🧪️tests/🔗️retained` | source-text law: the expected `scoped-read`/`maintenance` argument is not in `runJavascriptDependencyStoreGenerationsV1` |
| `🪴️image-growth/🧪️tests/removal-only.test.ts` | `m03` |
| `L/🎛️commands/🗂️registry/🧪️tests/provision-environment.test.ts` | the environment handed to the child differs from the expected one |
| `L/🎛️commands/🛠️dev/🧪️tests/mcp-stage-capacity.test.ts` | expects 4 entries, gets 2 |

## 23 Dec, turn 14 (ab80760a)

- Capture tests that failed only with SEMIO_LANGUAGE set: repaired.
- Lane and capture-name run: 217 pass; the one "fail" counted is prune-probe.ts, a probe script that is not a test.
- Cache-gc run (64 files): 362 pass, 2 fail, both the removal-door census: unlisted 📦️dependencies/🫂️reshare/🟦️.ts and 🧪️testing/🟨️bun/🏠️home/📜️script.ts.
- Seen earlier, files not changed by me: host-relief "host need equals the vectors and a Python oracle" (2 GiB floor vs 20 GiB); three gc/🎯️selected tests; "no source writes below the native cache root"; "a long compile re-checks the image" (rustc out of space in a scratch image).
- Type check: cache-gc runner/🟦️.ts:471-472, 'bases' implicit any.

## Tests red with and without the launcher and probe patches (23 Dec, aadd8)

Patches in `ports/red-tests/`, none applied. S = `L/🏗️build/🌐️remote-execution/🛰️sidecar`.

| Test | Wrong | Why | Repair | Checked |
| --- | --- | --- | --- | --- |
| `L/🏗️build/🧰️tool-setup/🧪️tests/🟦️.ts` (2) | neither | my copy of the tree lacked files and `node_modules` | none | live 28/0 |
| `S/🧪️tests/🧮️closure/🟦️.ts` (1) | neither | the copy could not resolve `@semio-tech/process/leases` | none | live 7/0 |
| `L/🏗️build/🕸️graph/🕰️generations/🧾️owner-records/🛡️bounded-read/🧪️tests/🟦️.ts` (1) | code | a whole `current` read answers the sealed generation before the records reader, so the whole read from records never answers and a custody build runs | `owner-records.patch` | in the copy 14/0, and `🫧️overlay-read` cases go green too |
| `S/🚦️ready/🧪️tests/🟦️.ts` (18 on live) | test | stage environments lack `SEMIO_REPO_SELF_REINSTALL=off`, so the test guard refuses every fake `repo` | `ready-stage-optout.patch` | patched copy of the test on live 76/0 |
| `L/🏗️build/🌐️remote-execution/🧪️tests/💽️disk/🟦️.ts` (2) | test | passes the old back-off fields instead of `ladderMilliseconds`, and counts the launcher's import probes as starts | `disk-crash-ladder.patch` | patched copy on live 8/0 |
| `S/🧪️tests/🌗️foreign-wait/🟦️.ts` (1) | test | the schema declares other `own` and `foreign` numbers for the agent than the test (since 9 Dec for `foreign`); if 30 minutes is meant for the agent, change the schema instead | `foreign-wait-test.patch` | the repaired case passes; the replay cases do not run outside their folder and are unchanged |
| `S/🧪️tests/🌳️runtime/🟦️.ts` (1) | code | the narrowed watch keeps files that are reached only through `inert` modules, the whole closure does not | `sidecar-closure.patch` | copy 5/0 |
| `L/🏗️build/🧭️invocation/🧪️tests/📏️service-restart-law/🟦️.ts` (1) | code, twice | (a) the closure follows the in-source test hooks of modules; (b) `process-matrix` imports product code from `🏭️process/🧪️tests` | `sidecar-closure.patch` and `process-conformance-module.patch` | copy 4/0 with (a); (b) found by a walk of the live imports, not run |
| `S/🧪️tests/🔒️role-closures/🟦️.ts` (1) | test | no time limit of its own; it needs about 260 s | `role-census-limit.patch` | not run with the limit; whether its assertions pass is not known |
| `S/🧪️tests/🟦️.ts` (1) | see row 7 | needs a built runtime | none | not run |

`sidecar-closure.patch` applies after `ports/sidecar-launcher/minimal-launcher.patch` (the code is in `🎛️runtime`). The others apply to the live tree.
