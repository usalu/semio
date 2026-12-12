# Unified disk admission: one ledger for cargo and the native component pass (2026-12-08)

## Observed

A `repo run workspace:components -- describe ...` (native component pass) failed with the Rust image (`.../b/r/m`, 40 GiB) at 1.7 GiB free while two `repo cargo` test commands compiled on the same image. Ledger rows existed only for the two cargo commands.

## Root causes

1. Two disjoint admissions on one image. The cargo ledger (`💽️disk-reservations`, ahead = rows queued before) never saw the component pass, whose own gate (`💾️storage-gate`) only charged passes of its own process (`running()` is an in-process list). So the pass judged `free >= predicted + reserve` against bytes the cargo commands were still about to take, and the cargo commands never counted the pass.
2. The projection was per class (`cargo`), learned only from solo runs, so with concurrent lanes it stayed at the static 4 GiB (history `[0.4 MB .. 423 MB]`) while real process3d/cad builds grow 10 to 30 GiB.
3. A row never changed after it was written: a command that outgrew its projection looked finished to the commands behind it (the growth credit exceeded the projection, so the bytes ahead dropped to zero).

## Design

One ledger (`🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/💽️disk-reservations/`), one FIFO, one notion of projected bytes per command.

- Same ledger for the component pass. `openComponentDiskSeatV1` (`💾️storage-gate/🟦️.ts`) registers one row per native build on the image it writes (id `rust`, the image the cargo commands grow), with the sum of its batch predictions (including the LTO temporaries) as the projection and key `component|<digest of the pass growth keys>`. The driver opens it when the batches are planned (`batches = planned`), starts it at the first admitted pass, and releases it in the final `finally`. The wiring (`diskLedger`: capacity directory, image id, image facts) is supplied by the product (`driver-stages`), because the process layer must not read repo-library image facts.
- The pass gate reads the ledger. `storageGateV1` gained `aheadBytes` (free = headroom - in-process charges - bytes ahead); `admitPassStorageV1` waits while commands queued before it still take room (bounded by `queuedMaximumWaitMilliseconds`, 3 h), with a bilingual `queued` line. A command ahead never waits for the one behind (FIFO, no deadlock). The bytes the build wrote itself are not credited to the rows ahead of it.
- Cargo counts the pass. `diskAheadV1` sums every row on the image, whatever its operation, so a cargo command queued behind the pass counts the pass's projection.
- Nested invocations. `openDiskReservationV1` takes `held` (`SEMIO_DISK_RESERVATION`): a live row on the same image is shared (`nested`), the nested command is judged behind what is queued before that row, may only `raise` it (the component pass teaches its enclosing cargo row its prediction), and never releases it. A stale id shields nothing. The component pass exports its own row id to its compiler children (`SEMIO_DISK_RESERVATION`) so a nested `repo cargo` does not queue behind its own parent. Cargo keeps returning no queue when nested.
- Projection by target identity. `diskTargetKeyV1` (pure, with a Python oracle) keys a command by operation, checkout, subcommand, profile and the selecting packages, targets and features (never test filters or output options). History (`disk-growth.json`, newest 64 keys, 8 values each) is kept per key and per class; the projection uses the key history when it has any, else the class history, else the static expectation (capped by the image share).
- Growth from shared runs. A started row is credited its share of the image growth at every look (`diskShareBytesV1`, growth split evenly over the started rows); the component pass supplies its exact own bytes (`own`, the output bytes its units wrote) instead. `release` records that measured growth under key and class also when others ran on the image (previously shared runs recorded nothing). A solo run without looks still records `used end - used start`.
- Growth-aware rows. A started row is looked at every `observeMilliseconds` (5 s, `watchDiskReservationV1`, unref'd timer) by its owner. When the measured own growth reaches the projection, the row is rewritten (atomic rename; a concurrent `raise` of a nested command is merged by `max`) to `ceil(own * 115 %)`, never above the image, so later commands see what it really takes. The row also carries `startedMs` and `observedBytes`.

Schema first: `💽️disk-reservations/🧬️schema/🔣️.json` (policy `historyKeys`, `observeMilliseconds`; row `key`, `startedMs`, `observedBytes`; cases `target`, `share`, `grown`) and `💾️storage-gate/🧬️schema/🔣️.json` (`queuedMaximumWaitMilliseconds`, `queued` en/de).

## Files

Framework (`🧰️framework/🔨️modules/🏃️process`):
- `🏗️build/🌡️host-capacity/💽️disk-reservations/🟦️.ts`, `🔣️.json`, `🧬️schema/🔣️.json`, tests `🧪️tests/🟦️.ts`, `🐍️oracle/🐍️.py`, `🧫️fixtures/🔣️.json`
- `📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🟦️.ts`, `🧬️schema/🔣️.json`, tests `🧪️tests/🟦️.ts`, `🐍️oracle/🐍️.py`
- `📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts` (option `diskLedger`, seat, gate `ahead`, env export, release)

Products:
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts` (target key, `start`), `💽️disk/🟦️.ts` (key, held, start/watch)
- `🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts` (`diskLedger` wiring)

## Tests

- Reservations: policy and fixtures against the schema; projection (incl. key history), ahead, target key, share and grown projection equal the fixtures and the independent Python oracle; running row outgrowing its projection is raised on disk and the next row sees it; shared runs record their share under key and class; history bounded to 64 keys and the watch looks every interval; nested row shares, raises and is never released.
- Storage gate: the gate grid (now 540+ states, with `ahead`) equals the Python model; the regression scenario of today's failure (two cargo rows started and grown to 30 GiB used of 40, 10 GiB free, plus a component pass of 6 GiB + 2 GiB reserve): without the ledger the pass is admitted at once (and the image runs full), with it the pass waits behind the two rows (bilingual `queued` line, 18432 MiB ahead), is admitted when they are done, and a cargo command queued behind it counts the pass; nested pass shares and raises the enclosing row, a pass that outgrows its prediction raises its own row.
- Suites run (`repo test-file`, logs in `🗑️generated/unified-*.log`): disk-reservations 7 pass; storage-gate 34 pass (after fixing a fake-clock bug in the two new scenario tests); component-pass 19; `💽️disk` 19; `🧹️disk-watermark` 36; queued-lane 1; `🧹️gc` 19; `🧹️gc/🧱️units` 19; 0 failures.
- Typecheck (`repo typecheck --local`): the first run (8 touched files, 97 importers) found one error, the `diskSeat` release outside its scope in the component pass (moved into the driver's own `finally`); the rerun of that file passed (21 files). The other touched files were clean in the first run; 3 to 4 errors elsewhere belong to other agents' edits. The release move is covered by typecheck only, the driver has no unit test for it.

## Not done

- A command whose lane sits in a shard image (`rust/<id>`) is still keyed to the home image `rust` like before; per-shard identity of ledger rows needs the lane to know its shard before admission.
- The attribution of the image growth to started rows is an even split; a lane-exact measurement for cargo (lane size at release) would be more precise, the component pass already uses its exact written bytes.
- No cargo or native build was run (only TS suites), and the running image was not touched.
