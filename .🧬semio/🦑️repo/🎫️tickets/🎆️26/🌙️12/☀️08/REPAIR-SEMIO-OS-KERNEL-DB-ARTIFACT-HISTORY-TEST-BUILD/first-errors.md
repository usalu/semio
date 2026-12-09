# 🩹 First Errors of `semio-os-kernel-db-artifact-history` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T17:10:36Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-kernel-db-snapshot -p semio-os-kernel-db-projection -p semio-os-kernel-db-sync -p semio-os-kernel-db-sync-laws -p semio-os-kernel-db-query -p semio-os-kernel-db-security -p semio-os-kernel-db-state -p semio-os-kernel-db-index -p semio-os-kernel-db-preview -p semio-os-kernel-db-storage-neo4j -p semio-os-kernel-db-storage-postgres -p semio-os-kernel-db-storage-fs -p semio-os-kernel-db-io-registry -p semio-os-kernel-db-storage-log -p semio-os-kernel-db-storage -p semio-os-kernel-db-storage-memory -p semio-os-kernel-db-io-driver -p semio-os-kernel-db-io-core -p semio-os-kernel-db-io-core-laws -p semio-os-kernel-db-storage-driver-runtime -p semio-os-kernel-db-storage-sqlite -p semio-os-kernel-db-compact -p semio-os-kernel-db-artifact-engine -p semio-os-kernel-db-artifact-history`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📜️history/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:166)

```text
error: type `HistoryReplayReservationConstructionRegistry` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📜️history/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:166:32
    |
166 | ... = history_replay_reservation_construction_registry().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ private type
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📜️history/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:167)

```text
error: type `HistoryReplayReservationConstructionSlot` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📜️history/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:167:24
    |
167 |             let slot = &mut registry.slots[token.slot];
    |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ private type
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📜️history/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:168)

```text
error: type `HistoryReplayReservationConstructionSlot` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📜️history/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:168:31
    |
168 |             let mut claimed = slot.cursor.replace(close).expect("construction claim installs its exact empty owner");
    |                               ^^^^ private type
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📜️history/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:193)

```text
error: type `HistoryReplayReservationConstructionRegistry` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📜️history/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:193:22
    |
193 | ... = history_replay_reservation_construction_registry().lock().unwrap_or_else(std::sync::PoisonError::into_inner).next_generation;
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ private type
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📜️history/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:219)

```text
error: type `HistoryReplayReservationConstructionRegistry` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📜️history/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:219:22
    |
219 | ... = history_replay_reservation_construction_registry().lock().unwrap_or_else(std::sync::PoisonError::into_inner).next_generation;
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ private type
```
