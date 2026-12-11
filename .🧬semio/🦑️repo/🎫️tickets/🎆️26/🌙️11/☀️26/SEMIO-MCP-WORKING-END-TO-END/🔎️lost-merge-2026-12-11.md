# Lost-copy merge, 2026-12-11

Method: each disk copy was diffed (`diff -u lost disk`) against its lost copy under `.cache/f/lost/<hlc>/`. Disk copies are backed up under `🗑️generated/lost-backup/<path>`. In 10 of 12 files the lost copy had no hunk the disk lacked (disk = lost plus our session edits), so the disk file stays. In 3 files both sides had unique hunks, so the file is the lost copy plus our hunks. `🪢️ancestors/🟦️.ts` stays as on disk, as instructed. Paths are relative to `🧰️framework/🔨️modules/🏃️process/` unless noted.

## Files

| File | Result | Hunks |
|---|---|---|
| `🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/policy.rs` | disk kept | Ours: `light-lane` reason (`small`, normal/shrunk match, loan bypass, `Admit` reason mapping). Theirs: none unique. |
| `.../🚪️selection/🧪️tests/🦀️.rs` | disk kept | Ours: test `small_fixed_requests_the_light_lane_admits_...`. Theirs: none unique. |
| `.../📏️decision/🎫️queue/🦀️.rs` | merged (lost + ours) | Theirs: `charge::idle` cpu filter (2 places), install load rule (`state.load`, `free_load`), `ramp_slots` + `maximumRamping` rule, `chargedMegabytes`. Ours: `persistent`/`kept` closures, `drain` without persistent grants, `drain.min(budget_cap-kept)`. |
| `.../📏️decision/📦️packages/🦀️rust/Cargo.toml` | disk kept | Ours: `persistent-holder` test target. |
| `.../🧪️tests/🪢️ancestors/🟦️.ts` | disk kept (instructed) | none |
| `.../🧬️schema/🔣️.json` | merged (lost + ours) | Theirs: `maximumRamping` description, `chargedMegabytes`, `laneMegabytes`, `waitReport`/`eta*`, `grantReclaimable`/`grantReleased`, `waitingCharge`/`waitingLane`, new `waiting`/`load` texts. Ours: `wait.persistentOperations`, `wait.parkedOperations`. No duplicate keys. |
| `📦️artifacts/🏗️native-build/💾️storage/🍎️image/♻️reclaim/🧪️tests/🟦️.ts` | disk kept | Ours: quiescent detach/holders test. Theirs: none unique. |
| `🧰️tools/🔣️.json` | disk kept | Ours: `lightExempt` for `cargo metadata`, `locate-project`, `pkgid`. |
| `🧰️tools/🧪️tests/🏃️run/🟦️.ts` | disk kept | Ours: oracle and light-exempt expectations for the cargo queries. |
| `🧰️tools/🧪️tests/🧫️fixtures/🎟️capacity.json` | disk kept | Ours: 3 `lightExempt` cargo rows. |
| `🧰️tools/🧬️schema/🔣️.json` | disk kept | Ours: `lightExempt` description. |
| `📡️replication/.../🔁️fold/🏗️birth/🎟️original/🦀️.rs` (under `🔨️modules/`) | disk kept | Ours: `ORIGINAL_MAXIMUM_BATCH_ITEMS`, `original_batched_step_work`, `step_original(..., items)`, `original_step_demand(..., items)`, `native_fold` and the batched test. The local `FOLD_BODY_WORK` is gone, since it is `pub(crate)` in `🔁️fold/🦀️.rs`. Theirs: none unique. |
| `🛍️products/🦑️repo/.../📸️snapshot/🧊️frozen/📋️used/🧪️tests/🟦️.ts` | merged (lost + ours) | Theirs: the named-tests edit-health scope test. Ours: the Vitest-configs used-sources test (appended). Both tests are kept. |

## Symbol checks

- `FOLD_BODY_WORK`, `FOLD_BATCH_*` and `batched_step_grant` exist in `🔁️fold/🦀️.rs`. `📦️batch/batch.json` matches the `FOLD_BATCH_*` constants (1024 / 4096 / 4096 / 1024).
- Every `step_original` and `original_step_demand` caller passes `items`: hydration fold (`items`), typed-pack-load (`1`), supersession (`1`), and the in-file tests (`1`).
- `persistentOperations` is read in queue.rs, `📦️policy.json` and the `🗿️persistent-holder` tests, and declared in the schema.
- JSON: schema, tools registry, tools schema and capacity fixture parse with no duplicate keys.

## Verification

- `repo test-file` tools `🏃️run/🟦️.ts`: 19 pass, 0 fail.
- `repo test-file` snapshot `📋️used/🧪️tests/🟦️.ts`: 4 pass, 0 fail (both tests present).
- `repo test-file` reclaim `🧪️tests/🟦️.ts`: 4 fail. The two checks that precede it passed.
  - Failing: `partial attach`, `late device`, `never cancelled`, and our `quiescent reclaim port` test.
  - The cause is the implementation `♻️reclaim/🟦️.ts` on disk. It differs from `.cache/f/lost/newer-code-20261211020259784/.../♻️reclaim/🟦️.ts` in the `detach` busy-holders hunk: it lacks the "N process(es) keep files open on <mount>" bilingual error that our test asserts.
  - I did not overwrite the implementation, since it is outside the 12 files. Restoring that newer-code copy is the next step. The other 3 failures are not explained by that hunk alone and need a re-run after it.
- `repo test-rust`, decision crate: `persistent_holder` ok, `light_lane` ok, `allowance` ok. These compile the merged queue.rs, schema and Cargo.toml.
- Unverified:
  - Selection crate `semio_framework_capacity_run_admission::tests::*`: cannot build, because `semio-framework-pack-json-core` is missing `🎛️controlled-and-borrowed-bridge/📃pages/🦀️.rs` (another team's in-flight work).
  - Fold `batched_original_steps_...`: its run was cut off at 110 s while the host was busy.
  - `repo typecheck` was not run.
- For about 40 minutes `repo` was unusable, because `🕸️graph/.../🏭️walk-farm/🟨️.mjs` imported a not-yet-existing `🪆️captured/🟨️.mjs` from someone else's in-flight edit. That is not part of this merge.
