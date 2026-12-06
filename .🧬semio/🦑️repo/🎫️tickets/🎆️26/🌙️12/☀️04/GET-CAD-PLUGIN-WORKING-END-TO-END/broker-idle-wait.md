# Broker "waits although nothing runs" anomaly (pid 59532, semio_os_store_engine_core)

Verdict: not a scheduling bug; no code change.

## Where
- Message text: `Messages.waits.idle` in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json`.
- Row built in `waitsTick` of `startAdmissionBrokerV1` (`.../🎟️admission/🟦️.ts`): reason `idle` is derived only from `running.size === 0` with waiters, published every `waits.publishMilliseconds`. `waited N s` is the age of the request, not the length of the idleness.

## Analysis
- With nothing running, `admitWaitersV1` always admits the queue head (`running === 0` branch); `schedule()` runs synchronously from `forget()` (unit completion / socket close), from every arrival and from the 1 s poll while a unit is held. No lost wake-up path: `held` always re-arms the poll, `drainByOrder`/`forced` fallbacks cover the exclusive case, `followParentGrant` is re-read on every `schedule()`.
- The only way an idle queue stays unadmitted is `availableFor` refusing: warden level guard/danger or host swap-out above 64 MB/s. At the time of the report the memory guard was active (swap 3.7 GB used, 51-52 MB/s swap rate, guard suspended/resumed processes). That is a deliberate hold, logged as `[admission] ... held`, re-polled every second.
- The budget (848 MB) is `min(physical-reserve, grant) - nonCompiler()`; `nonCompiler()` is the other jobs of the same run-many grant (5.4-5.9 GB observed of 6433 MB), so it swings 329-848 MB between samples. That explains the changing budgets and why a 323 MB unit often waits behind a 1.1 GB running unit (legit `queued`, needs running to end first).

## Re-checks (`repo capacity status`, 3 samples at 8 s)
- No `idle` row in any sample; the queue progressed (actor_input_wire admitted and left, actor_input arrived, queue 3 -> 2 -> 3), one unit always running. Stall self-resolves.

## Residual (not changed)
The `idle` text conflates "held by host guard (warden/swap)" with a true stall, so it can alarm without a bug. A refinement would be a distinct `held` wait reason when `availableFor` refuses with nothing running; left out to stay minimal in a concurrently edited area.

## Follow-up: distinct `guard` wait reason (implemented)
- `waitsTick` now publishes `guard` instead of `idle` when nothing runs and the last `schedule()` refused a unit because of the warden level (guard/danger) or the host swap rate (`guardHeld`, reset on every `schedule()`, re-polled each second). A refusal for other reasons (available memory) with a calm host still publishes `idle`.
- Schema first: `Messages.{en,de}.waits.guard` text added, `reason` enum of the published unit-waits record extended, Python oracle name map extended, corpus row + expected en/de lines added.
- Regression test (`🧪️tests/⏳️waits/🟦️.ts`): swap above limit -> `guard`; warden level guard -> `guard`; calm host with too little available memory -> `idle`.
- `repo test-file` on the waits test: 10 pass, 0 fail (the capacity queue waited 547 s before it ran).
