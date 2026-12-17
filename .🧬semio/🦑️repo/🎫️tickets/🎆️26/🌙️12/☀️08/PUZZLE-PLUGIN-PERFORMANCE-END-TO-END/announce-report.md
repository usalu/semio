# announce report

## Verdict
The flush lane's change did NOT cause the failure. `every_locally_authored_operation_is_announced_exactly_once` was already red with the 3 changed source files restored to `HEAD` (`git diff HEAD` showed only the flush hunks, so `git show HEAD:` was safe; the saved copies were restored afterwards and compared identical). Baseline run: same panic at line 95; the second test (`a_detached_store_...`) failed there too, as expected since it needs the change.

## Root cause (test fixture drift, not Store code)
`flush_published_apply_batch` returned false because the publication never reached `Published`. The test's step loop ignored `PreparationRefused` and then spun on `Blocked` for 1,048,576 turns. Refusals observed:
1. `original work requires its original caller loan`: the test used `FixtureStoreReceiving::receive`; the batch path now needs `receive_with_work`.
2. `native decoding allocation exceeds original ceiling`: each turn must call `receiving.admit_turn_capacity(grant.maximum_capacity_bytes)` first.
Both are exactly the pattern in `🧪️tests/🧪️tool-transaction/🧺️batch/🦀️.rs::publish_batch`.

## Fix
`store/🧪️tests/📤️outbound-announcement/🦀️.rs` (`publish_outbound_gesture`): use `receive_with_work` and `admit_turn_capacity` per turn. No Store source change was needed. The no-encode-without-backbone property (`StoreLog::authored_operations`) is unchanged; with a backbone the test now proves exactly-once announcement through `flush_published_apply_batch` (identities seed the DAG, envelopes sent).

## Results
- `os-store-durable-group-tests`: `outbound_announcement_tests` both pass (`every_locally_authored_operation_is_announced_exactly_once`, `a_detached_store_encodes_no_announcement_and_attach_announces_its_log_once`). Whole package: 24 passed, 22 failed. The 22 failures are unrelated to announcement and exist in the shared tree from other in-flight work:
  - `durable_group_tests::*` (about 20): `original work requires its original caller loan` in `🔬️unit/🧰️group-outcome-and-store-fixtures` (line 242), a missing fixture `📦️prepared/🔗️binding/🧫️fixtures/🔣️.json` path in `🗺️map-assembly-and-decision-laws` (lines 437/452), a codec fixture shape error (`forwards.0 expected an object, found String`), and `owner.is_none()` in `📔️fake-journal-...` (line 164).
  - `deferred_reprojection_tests::long_local_history_steps_...`: `receipt.fits(grant)` at line 375.
  These were not investigated further (outside this lane's area).
- `semio-plugin-instance-typed-ops`: 11 passed, 0 failed.

## Changed files
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/📤️outbound-announcement/🦀️.rs` (this lane; two edits to the stepping loop)
- The 3 flush-lane source files were temporarily reverted and restored byte-identical (net unchanged by this lane).
