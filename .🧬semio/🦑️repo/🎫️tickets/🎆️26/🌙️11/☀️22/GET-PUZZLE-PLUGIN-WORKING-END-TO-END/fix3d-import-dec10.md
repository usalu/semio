# 3D importSnapshot routing and budget (Dec 10)

## 1. editor-defects: import_snapshot_of_a_distinct_two_object_json...
Root cause: the failing assertion is a source-text check on the play-app registration, and it was stale. The intended design (set by the other session's refactor) registers
`"importSnapshot" => work!(|request| Puzzle3dImportSnapshotWork::default())` in `🧩️play-app/🦀️.rs:276`: a resumable, streamed work (`Puzzle3dImportSnapshotWork`, module `🧵️retained/🎬️action/📥️import-snapshot-work`) that commits the whole-document load in funded turns. It is not BoundedFirstStep and no longer goes through `Puzzle3dWindowCommandWork`.
Evidence of intent and parity: the sibling budget law `📥️snapshot-exchange-laws` (line 155) already asserts exactly the `work!(... Puzzle3dImportSnapshotWork ...)` registration; 5D registers `"importSnapshot" => work!(|request| Puzzle5dImportSnapshotWork::default())` (`🖐️5d/.../✍️artifact-editor/🦀️.rs:219`); 2D still calls `import_snapshot::import_snapshot` directly in its retained dispatch (older, not streamed).
So the routing was correct; the law text was obsolete. Fix: updated the law's expected registration string and message to `Puzzle3dImportSnapshotWork`. The behavioural half of the test (one whole-document load, two objects after) is unchanged.

Touched: `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🧈️relocate-clipboard-and-snapshot-defect-laws/🦀️.rs`

## 2. editor-budgets: a_large_import_streams_in_funded_turns...
`PUZZLE3D_IMPORT_TURN_TIME_BUDGET` is a fixed 8 000 us (the framework interactive ceiling), documented for the unoptimized test profile; it does not scale with build profile or load. Observed worst turn 37 ms over 4219 turns (average work per turn is tiny; only the worst outlier exceeded) on a host with load average ~10, ~10 GB used of 15.8 GB and swapping. A single 37 ms outlier among 4219 turns with a 4.6x overshoot under that load is consistent with scheduler/swap stalls, not with a systematically heavy turn (a heavy slice would show many slow turns; the slowest-five list in the assertion would be uniformly high). Fix 1 only changes a test string, so it cannot have affected turn cost. Left unchanged.
Verification rerun: see results below.

## Results
See bottom section (filled in after the rerun).

Rerun status: NOT VERIFIED by execution. The single-test rerun (`editor-defects import_snapshot_of_a_distinct`, log `🗑️generated/fix3d-defects.log`) sat in the `repo capacity run` queue for ~28 min ("not enough free memory"; 5000 MB WASIp2 build, graph-plan 4224 MB and a bun job held the budget, host load ~10, 313 MB free). I killed my own queued wrapper rather than leave it to start later unattended. The budget law rerun was not attempted for the same reason. To verify, rerun when nat-run-all and the WASIp2 build are done:
`NAT_JOBS=1 nat-native-tests.sh <log> 3500 --manifest-path <3d>/Cargo.toml -p semio-s-artifact-puzzle-3d-editor --test editor-defects import_snapshot_of_a_distinct` and `--test editor-budgets a_large_import_streams`. If budgets still reports worst > 8 ms on a quiet host with a repeatable list of many slow turns, the slicing in `🧵️retained/🎬️action/📥️import-snapshot-work` needs a smaller step; one isolated outlier is environmental.
