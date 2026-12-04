# Run-alone admission: a unit that fits the machine is never refused for transient headroom

Source: `🗑️generated/gw-component-build32.txt`, lines ~34780-34975 (`semio_hub_note_component`, wasm32-wasip2, estimated 6144 MiB, 16 GB Mac).

## Root cause

1. **Broker queue bound refused feasible units** (`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts`, `watchdog`): every waiting unit older than `Policy.bounds.queueMilliseconds` (45 min) was refused (`parent-memory`, or `physical-memory` for strict finals), whether or not it could ever run. The unit needed free memory of 6144 MB + 15 % margin (2458 MB) = 8602 MB; the host had 4-6 GB free for 45 min (other agents, other compilers), so the wait was transient but the refusal final.
2. **"Run alone" did not hold the door**: the stall rescue (`forced`, after 90 s with nothing running) only admitted the head unit when `running.size === 0 && !admitted.length`; the other waiters kept being admitted while the head waited for room (`availableFor` returned `available`), so the running work never drained. `waited-out` admitted a forced unit without checking that the free memory reached the estimate.
3. **Retry path used a fixed policy**: the retry went through the unit-cache beyond-host path. `unitBeyondHostV1` says "beyond host" for any unit above the 4096 MB final budget of the 16g class, and the texts claimed "needs more memory than this machine carries", which is false (it is only above the per-unit budget; the machine holds it). The fleet claim window was a fixed 20 s (`Policy.beyondHost.claimMilliseconds`), so two visible but busy workers (g1-m15, g1-m10) were abandoned after 20 s, although the local wait was far longer.
4. **Misleading final message**: the Rust scheduler (`🦀️.rs`, `unreachable_broker`) wrapped a broker *refusal* as "admission failed ... after up to 5 attempts"; refusals are never retried, the 5 attempts only apply to an unreachable or silent broker.
5. **The 6144 MiB estimate was a default, not a measurement**: `predictPeakBytesV1` used `componentFinalBytes` (6 GiB) because fewer than `componentColdMinimumRows` (3) component finals were recorded. A measured peak of this very unit exists (`.cache/b/r/m/components/build-telemetry/units.jsonl`: `semio-hub-note-component@semio_hub_note_component|wasm32-wasip2|prototype|cdylib`, 5046800848 bytes = 4813 MiB, 713 s), but the size filter (`forecastHistoryV1`, rows recorded with `lines: 3`) dropped it, and no fallback used it.

## Policy now

- A unit whose estimate is above the machine's whole physical memory (`totalBytes`) is refused **at once** with reason `beyond-host` (`predicted > total`), bilingual log line `beyond`.
- A unit whose build grant cannot carry it and cannot be grown is still refused at the queue bound with `parent-memory` (the caller requeues it with a larger grant or on a fleet worker); that is not host headroom.
- Every other unit (fits the machine, fits the grant) is **never refused for memory that is only not free now**. At the queue bound it is promoted to `forced` (bilingual log line `alone`), exactly like the stall rescue. A `forced` entry **holds the admission door**: `schedule` admits no other unit while it waits (no backfill either), running units drain, then it is admitted when nothing runs and the free memory is at least its estimate (`availableAdmissionV1`: `waited-out` for a forced unit now requires `availableBytes >= predictedBytes`). The wait is cancellable (closing the connection forgets the entry) and reports progress through the existing `held`/`waits` lines.
- No fixed attempt count for headroom: the 5 attempts of the Rust scheduler remain only for an unreachable/silent broker; a refusal is reported as the broker's own answer (`compiler broker refused admission: ...`).
- Estimate: a component final without size-comparable history now uses its own recorded peaks (`ownRows`) before the 6 GiB default. For `semio_hub_note_component` that is 1.x * 4813 MiB instead of 6144 MiB.
- Messages distinguish **larger than this machine** (`unitBeyondHostKindV1` = `larger`: peak above what the machine can ever hold; texts "needs more memory than this machine carries") from **above the per-unit budget but fits** (`budget`; `beyondHost.waitingBudget` / `fallbackBudget`: "which does carry it ... compiles here alone as soon as the memory is free").
- Fleet claim window: `awaitBeyondHostV1` starts with `claimMilliseconds` (20 s). Once a worker is known to exist but is busy (`no-idle-machine` or an unclaimed action), the window is the expected local wait (`expectedLocalWaitMillisecondsV1`: `localDrainMilliseconds` = 10 min while the free memory less margin is below the estimate, else 0) clamped to `claimMaximumMilliseconds` (30 min); the action is offered again until then. A machine that can run the unit at once still falls back after 20 s.

## Files changed

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts` (door, beyond-host refusal at entry, bound promotion, forced guard, own-peak estimate, removed `onPhysicalRefusal`)
- `.../🎟️admission/🧬️schema/🔣️.json` (bounds description, messages `alone`, `beyond` en/de)
- `.../🎟️admission/🏔️ceiling/🟦️.ts` (`unitBeyondHostKindV1`), `.../🎟️admission/🦀️.rs` (`unreachable_broker`)
- `.../🏗️native-build/🧩️component-pass/🟦️.ts` (dropped the `onPhysicalRefusal` hook)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🚛️beyond-host/🟦️.ts`, `🟦️.ts`, `🧬️schema/🔣️.json` (claim window, budget texts, policy keys)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts` (kind + local wait wiring)

## Tests (language-agnostic fixtures first)

- `.../🧪️tests/🧯️available/🔣️.json` + `🐍️.py` oracle: two cases for the forced door holder (waits below its estimate, runs at equality).
- `.../🧪️tests/⌛️deadlines/🟦️.ts` + `wasm-cases.json`/`wasm-schema.json`: feasible unit older than the bound holds the door and is not refused; unit above the whole machine refused at once as `beyond-host`; grant-short units still `parent-memory`; physical-room rows wait (`alone`) and run when room appears.
- `.../🧪️tests/🐕️watchdog/🟦️.ts` + `🔣️final-expiry.json`: strict finals hold the door, not refused, run when free memory reaches the estimate.
- `.../🧪️tests/🚛️beyond-host/🔣️.json` + `🐍️.py` + `🟦️.ts`: kind vectors (`budget`/`larger`) validated by the Python oracle.
- `.../offload/🚛️beyond-host/🧪️tests/🔣️.json` + `🟦️.ts`: extended claim window cases, `expectedLocalWaitMillisecondsV1` vectors, budget vs larger texts.
- Rust: `reports_a_refusal_as_the_brokers_answer_not_as_attempts` in `🦀️.rs`.
