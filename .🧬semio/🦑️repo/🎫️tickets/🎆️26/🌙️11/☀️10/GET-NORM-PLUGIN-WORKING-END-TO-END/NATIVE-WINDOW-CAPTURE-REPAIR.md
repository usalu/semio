# Native Window Capture Fixture Repair

The native run in `🗑️generated/codex-dec4-window-authority-native-final-framework.log` failed on snapshot `cd1eec6ad555` at the partition setup loop, after compilation succeeded: `native Window partition did not initialize`. The log does not identify the loop case.

`ensure_for_view` returns success immediately for an unregistered focused kind, so the timeout came from a registered focus, not the explicit Outliner focus. The fixture gave native Store genesis a one-item grant; the existing language-agnostic Window genesis law grants 64 items for initialization. This is a plausible starvation cause and requires targeted execution to prove.

The capture fixture now initializes the roster with the existing genesis grant and checks that the explicitly addressed target has a native partition before exercising capture. Both ordinary focus and explicit background target retain the one-item capture and cancellation grant. The production authority implementation is unchanged.

When a native compile slot is available, run `repo cargo --store=shared --configuration=prototype -- test -p semio-plugin-window-config-original --lib original_capture::tests::original_window_authority_capture_preserves_native_read_and_cancels_partial_addresses -- --exact --nocapture`. Also run `original_capture::tests::roster_partitions_open_for_every_unaddressed_window`; its two partitions now use the same genesis setup grant while retirement remains bounded to one item. Do not claim a passing result until both complete.

## Native Cleanup Rerun

The rerun in `🗑️generated/codex-dec4-window-capture-corrected-native-framework.log` on snapshot `278f47d6ec85` compiled and reached cleanup but failed both tests. The capture test unwrapped an absent source because it ignored the admission result before the zero-step cancellation case. The roster fixture reached its decoder terminal assertion with a one-item retirement grant. Neither run passed.

Capture construction now retries the actual admission until it succeeds, using the genesis item grant and preserving the capture copy-byte ceiling. Capture handoff also retries its completion result, and source retirement checks its terminal state with a bounded loop. Both decoders retire with the genesis fixture grant; one-item limits remain in capture advancement and authority and registry retirement. A fresh native run is required.

## Snapshot Freshness Investigation

The later Cargo rerun reported the old failures on snapshot `802efad4d54e`; prior inspection found its `repo-2` capture fixture still at the old hash and its test binary lacked the new admission marker. The live fixture hashes `141bba6262fecbd5be11e092dedc4345026de09777f27fa066cb4baa5138ce1d`, with last modification at 14:02:26.428 UTC; the rerun log was created at 14:02:26.523 UTC. These observations do not identify why the journal missed the edit.

The snapshot door adds command-line paths to its extra paths, and incremental advance includes those paths in its first batch independent of journal events. The supported `repo test-file` route names the fixture and its dry-run selects native Cargo for `semio-plugin-window-config-original`. After the named run started, the reused `repo-2` fixture was observed at the live hash with the admission marker, timestamped 14:13:54 UTC; its present contents no longer serve as evidence of the preceding snapshot. A fresh Cargo target lane by itself does not guarantee source freshness. The named test run is in progress; no result is claimed here.

## Exact-file verification after a stale snapshot

The rerun bound to `802efad4d54e` repeated the earlier cleanup failures. The retained Repo lane held the earlier fixture hash `f0f8bd7d`, and the compiled test executable did not contain the new admission assertion. The live fixture had hash `141bba62`. That run therefore established no verdict on the repaired fixture. The test launch followed the live write by about 95 milliseconds. The timing is consistent with a journal visibility gap and does not establish its cause.

The supported named `repo test-file` route adds the exact fixture path to the snapshot’s first refresh batch. The local snapshot copy now matches the verified live hash and contains the new assertion. The default exact-file request was placed on a signed peer. An additional exact-file request explicitly selected native local execution. Both preserve the same fixture and await a test verdict.

## Named Native Run: Capture Admission

The named native run against snapshot `b8a8f37f8480` passed the roster test and failed the capture test at the admission-stalled assertion for `explicit=false, cut=0`. This is a genuine latest-source result.

Capture admission is a direct one-turn operation. Its copy demand is exactly twice `size_of::<OriginalWindowConfigCapture>()`; the direct unit returns `false` without progress when the turn cannot fund that quote. The fixture had overwritten the genesis setup grant with a 32,768-byte ceiling, so retrying the unchanged insufficient grant cannot make progress. This boolean does not represent a pending staged owner. The precise platform byte size is not yet measured.

The fixture now sets the construction copy ceiling to the maximum of 32,768 and the actual birth quote, checks the captured body ceiling, and explicitly checks that the capture frame terminal transfer and two-authority handoff fit the 32,768-byte bounded turns. Capture advancement and retirement remain one-item turns. This correction has not yet been rerun. Other package failures are tracked separately.

## Store follow-up source custody

The preview regression and serial Store authority cleanup spanned seven inputs. The named preview run on `7b593cba96f8` held alias `/Users/ueli/.l/3f08/s/repo-3`. Only two hashed files in that alias matched their live SHA-256 values, although the named fixture and its preview source did match. The run was cancelled before it could provide a contradictory mixed-source result. The next named run uses `SEMIO_SOURCE_SNAPSHOT_FRESH=1`. The repository's snapshot door requires a consistent capture in this mode and the advance operation verifies the full source closure, so it avoids the journal shortcut. The expected seven input hashes are held in the ticket generated folder for direct verification of the new alias.

## Native publisher compile blocker

The local named capture run on `d1371fb3526e` stopped before running tests with E0425. The native publisher birth chain called `semio_framework_job_context::testkit::arm_publisher_birth_receipt_refusal()` when `testkit` was enabled. A scoped search found no definition and only that call. The dangling call was removed from the common birth path. The current native retry includes the Window capture change, preview and Store changes, and publisher hook removal. It uses a fresh source capture. This resolves the identified source reference and still needs an actual compiler and test result.

## Native Publisher Test Hook Audit

Snapshot `d1371fb3526e` failed compilation at an undeclared `testkit::arm_publisher_birth_receipt_refusal()` call in the publisher-needed birth chain. The call was conditional on the testkit feature but was placed in the shared path for every such publisher, and no declaration or other invocation was found. The parent removed the two dangling lines and initiated a fresh run; no success is claimed here.

The publisher birth tests directly exercise zero-copy grant denial, foreign Source refusal, exact heap/receipt accounting, and paid cancellation of partial backing. The native birth-chain test exercises insufficient work before the chain and compares quoted versus spent work. These are not a post-action publisher receipt refusal. A generic `set_birth_receipt_refusal(bool)` control exists: `narrow_birth_receipt` consumes it on the next positive-capacity construction receipt. No caller of this setter was found under framework. Arming it before the complete chain alone does not establish that the refusal occurred at the publisher rather than an earlier allocation; a targeted test would need to select or prove that stage. No runtime or test files were changed in this audit.

## Bounded Capture Terminal Accounting

Native snapshot `824978b521d5` reached the fixture layout assertion and reported a capture birth copy quote of 69,088 bytes and a 34,544-byte frame, larger than the 32,768-byte bounded retirement turn. This result is a failing assertion, not a passing capture test.

The terminal action does not move or clear the whole frame: it writes the binding, decoder identity, view pointer and body ceiling fields. Its former quote charged the entire frame. The implementation now charges the exact sum of the four written field sizes; the action and posted progress use the same quote. The fixture checks that demand and keeps its one-item 32,768-byte advancement and retirement grant. Birth remains funded by its independently measured actual quote. A named native rerun is still required.

## Bounded Capture Advancement

Native snapshot `4c41a25a5bc2` progressed beyond admission and terminal-demand checks but timed out during capture. Its panic did not identify a phase or cancellation cut, so that log alone cannot prove which stage stalled.

Source analysis proves that the roster selector could not finish under the one-item grant: `Construction::run_unit` reserves the demand item plus at least three construction and receipt items, then returns pending when the full reserve does not fit. The selector itself mutates an in-place cursor and allocates nothing. It now uses one direct paid action with the selector's own demand and progress. Address backing allocation used the same multi-item wrapper and would have been a second blocker; it now uses one original Source physical effect, records actual allocated capacity and released previous backing, and debits performed work. The test still checks physical heap receipts and bounded capture turns. Stall diagnostics now include the selection, authority and address cursor state. No native rerun has validated these changes.
