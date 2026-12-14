# Result PBR (05:57, 12/12)
## Done
- queue/🦀️.rs (host-capacity decision) was overwritten at 05:11 by its 12/09 blob (2dab52f8517): ramp_slots + newer hunks lost. Restored from HEAD; a peer re-added ramp_slots at 05:33 so a duplicate appeared; removed it. check --tests exit 0, test -p ok (see result-dlk.md "PBR verification").
- sampling/🟦️.ts was overwritten at 05:06 by an older copy (auto-committed in 31ba7e90684): hostAvailableOrFreeBytesV1, resetHostBlindNoticesV1/observedLoadV1 changes lost; metrics collector import broke test-file. Restored from 0aa75758822.
- registerConsentStallDefaultV1: no longer referenced anywhere under process/; peer fixed. Replica Replica fields refresh_previous/checkpoint_good: present in engine/🦀️.rs (peer edit 05:33). E0382 in lineage: lineage/🦀️.rs untouched since 05:04; my check --lib showed no E0382.
## Not verified
- TS suites growth-loan, decision, priority, hold-and-wait: 4 passed after the coordinator's build-owner fix.
- replica-engine `test --lib` (lineage, loose-object test): queued/running, result not recorded.
## Risk
- Stale-copy overwrites hit several files; other host-capacity files may be rolled back too.

## Update: replica-engine
- Real E0382 was in replica engine 🦀️.rs:922 (put loop: `base` moved into Event, then `base.is_none()` in the Kind::Reassert condition), not lineage. Fixed with `base: base.clone()`.
- `test -p semio-framework-replica-engine --lib`: 10 passed, 0 failed, incl. `lineage::tests::a_delete_keeps_the_content_it_removed_so_a_blind_republication_is_stale`.
- The loose-object test lives in the integration target (engine/🧪️tests/🦀️.rs), not --lib; result recorded below if run finished.
- Loose-object test (`a_loose_object_with_other_bytes_is_replaced_without_a_conflict_like_the_typescript_replica`, integration target): run started 05:5x, still queued on the shared build lock/capacity at 06:25, no outcome recorded. Per coordinator and result-in8.md it is expected red (new untracked test, no loose-object replace branch in follow::put / TS materialise yet); deliberately not fixed.
- Loose-object test OUTCOME: did not run. The integration-test build failed to compile the lib: `error[E0502]: cannot borrow *self as mutable because it is also borrowed as immutable` at replica engine 🦀️.rs:799 (`for origin in origins.into_iter().filter(|origin| *origin != self.settings.origin) { if self.publisher_held(&origin) ...`; `publisher_held` takes `&mut self`, added at 06:08 by another lane (publisher-hold, HEL/RVT area). Not fixed by PBR: peer edit in progress. Minimal fix when owner is done: bind `let own = self.settings.origin.clone();` before the loop and filter on `own`. The test itself is expected red (IN8).
