# Native fleet regression follow-up

29 December, run `20261229T114023805Z-31395-z6ilrp`: `repo fleet run test-file --on=any --platform=darwin-arm64 --seconds=1800 --language=en -- <editor unit test file>`, where the file is `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs`. It includes `opening_a_file_over_edits_is_undone_back_to_the_edits`; the file route runs its suite, not a single named test.

Live status showed all execution workers without headroom. The scheduler tried `g1-m17`, `g1-m02`, `g1-m20`, and `g1-m14`; all declined as drained/no idle machine. It queued the action for any compatible worker. No worker result has been received yet.

After ten minutes the scheduler admitted `g1-m21`. Its source snapshot was `sha256:38478616f989`; 195 files were still changing during capture and were retained at their latest complete versions, as recorded by the worker. The worker started `cargo-test` within a 1536 MiB fleet grant. No terminal result yet.

## Terminal result

`g1-m21` completed the editor unit suite with exit 1: 138 passed and 14 failed, including the intentional temporary panic digest. The runner reports 528 used files unchanged on the live tree. `opening_a_file_over_edits_is_undone_back_to_the_edits`, hidden/isolate structural edits, and both history end-to-end tests passed.

The corrupt file test expected `gltf.finding.invalid-document` for `syntax.gltf` but received `turn.demand-exceeds-turn`. The seven live-edit press tests reached fixture cleanup and failed in `FinalBackings`: the next close demand quoted 38,432 copy bytes, while the granted turn allowed 32,768; 4,096 consecutive turns did not advance. This does not identify which final backing or prove a gesture failure; all earlier assertions in each test reached the final close. The fixture samples only the rung in this failure. The exact owner and live host close grant must be established before changing accounting or attributing a product defect.

Other failures: opening frame bounds expected mismatch; test-only retained archive work reports `construction requires its original empty candidate`; test-only retained wire cancellation prefix assertion; and native scalar and tagged camera fixture retirement reports `schema close lacks Source turn`. The runner result is bound to source snapshot `sha256:38478616f989`; its full output is retained by repo run `20261229T114023805Z-31395-z6ilrp` and worker run `20261229T115031999Z-25528-c3vdix`.

The current instance `close_diagnostic` now includes `first_occupied_mounted_backing()` on the `FinalBackings` rung, so the next reproducer can name the remaining owner rather than only the rung. It changes no retirement grant or release behavior. The diagnostic reports the first occupied owner; it should be checked against the quoted demand before assigning cause. Not yet compiled or rerun.

## Live-edit fixture policy

The seven live-edit laws mount and settle under `testing::mounted_policy()`, the shipped `MountedOwnerPolicyV1::INTERACTIVE_COMPONENT`, but closed the same app under the unrelated single-item `editing::fixture_mounted_owner_policy()` (32,768 copy bytes). The interactive policy derives a 1,048,576-byte copy ceiling from the declared 688,784-byte largest indivisible step, covering the observed 38,432-byte demand. This is a demonstrated fixture policy mismatch; it does not identify the quoted final owner or prove an indivisible production retirement is optimal. The test now closes with the same mounted policy it used to create and settle the app; no production limits, physical receipt, or ownership paths were changed. The seven existing fixture laws retain all their gesture, undo, cancellation, refusal and close assertions. Tree-sitter-rust parsed the changed test. The changed native tests have not run: local build remains capacity queued and the fleet rerun was declined.

## Automatic admission selection

The observer can inspect every enrolled Darwin runner instead of waiting only on g1-m21. It requires the runner to report idle execution and sufficient headroom, compares authenticated SHA-256 values for the selected source paths, and submits only the first matching runner. Offline, stale and receive-only hosts cannot be selected by the hardware-free indicator alone. A synthetic inventory test selected the next qualified runner after the first had different bytes. The live read-only sample had no eligible runner. g1-m01 had an operator-disabled readiness role and g1-m12 did not report current readiness. The local verification requests remain queued.
