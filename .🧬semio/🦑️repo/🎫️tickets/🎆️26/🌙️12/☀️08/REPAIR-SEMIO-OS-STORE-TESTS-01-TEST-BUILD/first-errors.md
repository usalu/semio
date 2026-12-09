# 🩹 First Errors of `semio-os-store-tests-01` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:34:50Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-store-durable-group-commit -p semio-os-store-durable-group-testing -p semio-os-store-durable-group-tests -p semio-os-store-member-open-store -p semio-os-store-member-open -p semio-os-store-member-open-tests -p semio-os-store-testing-doubles -p semio-os-store-testing-fixtures -p semio-os-store-testing-prelude -p semio-os-store-tests-05 -p semio-os-store-tests-02 -p semio-os-store-tests-03 -p semio-os-store-tests-04 -p semio-os-store-tests-07 -p semio-os-store-tests-06 -p semio-os-store-tests-08 -p semio-os-store-tests-09 -p semio-os-store-tests-10 -p semio-os-store-tests-01 -p semio-os-store-original-batch-abort-tests -p semio-os-store-space-schema -p semio-os-store-snapshot-clone -p semio-os-store-cursor -p semio-os-store-test-support`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🏙️bin-01/📦️packages/🦀️rust/../../🔬️unit/🎟️terminal-vacancy-of-snapshot-read-slots-laws/🦀️.rs:184)

```text
error[E0425]: cannot find value `SNAPSHOT_READ_TURN_RESERVE` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🏙️bin-01/📦️packages/🦀️rust/../../🔬️unit/🎟️terminal-vacancy-of-snapshot-read-slots-laws/🦀️.rs:184:20
    |
184 |     assert!(peak < SNAPSHOT_READ_TURN_RESERVE, "occupancy tracks frontiers, not polls: {peak}");
    |                    ^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
    |
help: consider importing one of these constants
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🏙️bin-01/📦️packages/🦀️rust/../../🔬️unit/🦀️.rs:5:1
    |
  5 + use crate::snapshot_read::SNAPSHOT_READ_TURN_RESERVE;
    |
  5 + use semio_framework_value_snapshot_read::SNAPSHOT_READ_TURN_RESERVE;
    |
  5 + use semio_os_store_testing_prelude::snapshot_read::SNAPSHOT_READ_TURN_RESERVE;
    |
```
