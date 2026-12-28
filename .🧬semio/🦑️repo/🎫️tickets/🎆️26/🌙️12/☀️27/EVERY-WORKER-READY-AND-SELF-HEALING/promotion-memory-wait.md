# ⏱️ promotion-memory-wait: the tool build counts waiting for memory apart from building

Stage `~/.local/share/semio/promotion-memory-wait-stage` (after `check-b7-2-rebased-stage`). Not landed. No TypeScript was run.
Below, W = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity`, L = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`.

## How waiting is recognised

By the declared record of the progress protocol, not by text: a process whose parent sets `SEMIO_ADMISSION_WAIT_RELAY=1` writes `[script] {…"command":"admission-wait","admissionWait":"open"|"close"}` on standard error (`beginAdmissionWaitV1`, used by the capacity gate, the grant upgrade, leases and build admissions; parents relay a child's wait). The memory-guard hold is inside the gate's wait. `🛫️flight/⏱️clock` counts 600 s of building and 1200 s of waiting apart; `close` ends the wait at once; silence is building. The records are removed from the failure output.

Text is used for two things only, both declared in the serve schema and tested against the real producers: which line the record quotes (`memoryLinePattern`), and a publication that gave up waiting by itself (`deferredPattern`; after 300 s, up to 1800 s while its queue moves). Without the second, that case would now be recorded as `promotion-failed`.

## The record

Reason `waiting-memory` ("waits for memory" / "wartet auf Speicher") with the seconds and the quoted line, both while the promotion waits and after memory ended it. It carries no fault, so no attempt count and no growing back-off; the same cut is retried after the flat 60 s. No launcher refusal is written. Enums extended: serve `Reason`, `CheckoutServesReasonV1`, `ServingReason`, `ReadyServingReasonV1`. `why-not-ready`, fleet status, the scheduler and the Rust reader treat the reason generically (a string and the sentence).

## Is the `warn` threshold right for a 16 GB machine (read from the code, nothing changed)

- Level rule, `W/🛡️warden/🟦️.ts:361`: `guard` when available < guard line (10 %, 1638 MB, `:349`), or headroom (available + swap room ≤ 983 MB) < 3440 MB, or **macOS pressure ≥ warn**, or compressed depth, or (swap worked, growing or deep) with available < 2457 MB. `hold = level !== "calm"` (`:443`). Pressure is `sysctl kern.memorystatus_vm_pressure_level` (`W/📡️sampling/🟦️.ts`).
- In m11's line (available 3265, swap 4434, compressed 7147) memory is above both the guard and resume lines; the named trigger is the pressure level alone.
- For `calm`, macOS has to report `normal` again, with headroom ≥ 3440 MB (available ≥ 2457 MB with a full swap room) and no swap or compressed line crossed. The first such tick lifts the hold. The kernel's own rule for `warn` is not in this repository, and the warden manages only repository processes, so it cannot lower memory that AI sessions hold. While they hold it, `calm` may never come.
- The hold has an exception (`:674`): at `guard` with nothing suspended, work passes when available − need ≥ 1638 MB. With 3265 MB: 2048 MB does not pass, 1536 and 1024 MB do.
- "Heavy": the guard holds everything from 512 MB and every `command` (`holdMinimumMegabytes`, `holdOperations`), so yes for the guard. In the capacity queue's sense (`wait.heavyBasisPoints` 5000, `L/🔣️policy.json:291`) 2048 MB is not heavy.
- Past the guard, the gate still counts `pressure-warn` as a soft reason (`W/📏️decision/🟦️.ts:299`), overridden only when nothing of ours runs.

Verdict: the threshold does what it says (`warn` holds new work), but on a 16 GB machine with AI sessions it can wait for a state those sessions prevent. The limit now records that as memory, not as a broken build.

## Fewer workers and less memory

Nothing added: it exists already on the normal capacity route. `withSealedPromotionCapacityV1` asks the learned size for 20 s, then the segmented size (768 to 1024 MB) (`L/🏛️sealed/🔁️promoter/🎟️capacity/🟦️.ts`, `degradingV1`), and under a grant the verification stages one entry at a time (`L/🏛️sealed/✅️verification/🏃️promote/🟦️.ts:48`). The segmented size fits under m11's guard exception. Why m11 still waited 300 s is not established (less available memory at other moments, suspended subjects, or the soft pressure reason are possible).

## Checked

Python oracles on the staged vectors: clock 10/10, serve verdicts 26/26, serving records 21/21; JSON parses; relative imports resolve; paths ≤ 256 characters; bases match.

## Not verified

- All TypeScript tests and the typecheck: run `promotion-memory-wait-tests.sh`.
- That the records reach the worker through the installed `repo` binary and every process between it and the gate on a real worker.
- A job that waits for a promotion can now block for up to 30 minutes (10 building, 20 waiting); the scheduler's job timeouts were not checked against this.
- Records written by several processes into one inherited stderr without a relay: the last one wins.

## Overlap

`ready-true-cause-stage` also changes `🛰️sidecar/🚦️ready/🧬️schema/🔣️.json` (this stage: `ServingReason` and the `Serving` description only). Whichever lands second must carry both. No shared files with `image-need`, `ready-live-reds`, `torn-snapshot-library`, `mesh-read-parts`.
