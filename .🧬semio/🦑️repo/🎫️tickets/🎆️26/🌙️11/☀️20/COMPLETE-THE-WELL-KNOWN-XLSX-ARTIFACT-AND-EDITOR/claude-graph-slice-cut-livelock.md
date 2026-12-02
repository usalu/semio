# Graph slice livelock: "cut smaller" that never shrinks

## Diagnosis

The loop in `full4.log` ("Reading the project graph slice", 3009 MB vs 2574 MB, `step 1 of 6`, 2003 repeats) is **not** the graph cut ladder. The cut ladder (`🧠️memory/✂️cut`) is finite: every cut raises the level strictly and `graphCutAfterV1` returns `undefined` at level 6, so it ends in `plan-memory`.

The loop is the **`plan-grant` path** of `👷️slice-pool/🟨️.mjs` (`execute`):

1. The host capacity broker grants a *reduced* reservation (2574 MB of the 4367 MB booked; the minimum of a measured booking is only the lean share).
2. The worker's tree reaches 3009 MB, more than `overGrantBasisPoints` (115 %) of the grant, so `judge` rejects it with `code: "plan-grant"`. The progress line reuses the decision key `cut` with `used = level`, which is why it read "cut smaller (step 1 of 6)" although nothing was cut.
3. `execute` did `restarts--; continue` (a plan-grant restart is not counted) and asked again with `readmitMegabytes`. The strict ask failed and fell back to `smaller()`, whose minimum is the lean minimum, so the broker again granted 2574 MB. Same grant, same 3009 MB, forever.

"2574 MB a plan may take on this machine" is therefore the **granted reservation of the broker** (text key `host-slice-owners-cut`, field `limit` = `error.limitMegabytes`), not a machine policy. The machine policy (`planLimitMegabytes`) is a separate, larger number.

## Fix (`👷️slice-pool/🟨️.mjs`, `🧬️schema/🔣️.json`)

- A plan-grant records the measured peak (`peakSeen`) and the last grant (`capSeen`). From then on every admission of that load has a **minimum of `peak / overGrant`** (the smallest grant that cannot trip the guard again). The broker therefore either waits and grants enough like any other grant, or refuses.
- The `smaller()` fallback can no longer lower the minimum under that need; a refusal, or a broker that grants less than needed, fails fast with the new bilingual error `host-slice-grant-unfundable` ("measured {peak} MB, broker can give at most {cap} MB ({reason})", en + de), code `plan-grant-unfundable`.
- Never loops: also fails fast when the need exceeds the host cap (`sliceCeilingMegabytesV1`) or after `sliceGrantGrowth.maximum` (6) plan-grant admissions.
- Learning: a load that ended in `plan-grant` now writes its measured peak times `learnedGrowthBasisPoints` (125 %), like `memory-budget` already did, so the next run books and accepts a larger grant up front. (The lean minimum of a measured booking is a declared contract in `🧪️tests/📐️booking`, so the up-front minimum was left as is.)

## Tests

New `🏡️resident/🧪️tests/🪤️grant-livelock/🟦️.ts` (2 tests):

- a minimal load measured above its reduced grant is re-admitted with its measured peak as minimum and finishes (fails before: minimum stayed 2048);
- a broker that can never give more than 2574 MB: the run rejects fast, message names 3009 and 2574, at most 3 workers (before: ran for ever, test timed out after 4 s as "looping").

Run with `repo test-file`: grant-livelock, booking, cut-load, plan-limit, plan-guard, reservation, reservation-shrink, restart, slice-coalesce, slice-share, queue-progress, worker-error, claim-refresh and `🧠️memory/✂️cut/🧪️tests` all pass (14 files, 0 failed).

## End to end

See the result section below.

### Result of the end-to-end gate (full5.log)

Exit code 137 (SIGKILL), in 148513 log lines. After the stale generation (pid 23069) ended, the fixed code read the graph (no endless 3009/2574 cycle; the first read ran through, the build went on to compile `stdio-xlsx-rs` with rustc). A later graph read, triggered by a live change of `Cargo.lock`, was granted 4446 MB, grew to 5486 MB (a `plan-grant`, shown once by the reused "cut smaller" line) and was re-admitted once; then the command was killed from outside: "process 30850 died from SIGKILL and nobody here stopped it". No test summary exists (tests never started). The run is therefore not a proof that the second read finishes; run the gate again on a quiet machine to confirm.
