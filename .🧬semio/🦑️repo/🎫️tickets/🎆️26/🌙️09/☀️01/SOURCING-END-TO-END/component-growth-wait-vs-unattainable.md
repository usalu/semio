# Component growth: "no room right now" is not "can never be carried"

## Evidence

Sourcing dev launch on a 16 GB macOS host (swap heavy), second component build, 68 s in: `ParentComponentGrowthUnattainableErrorV1: Component build needs 4482 MiB ... only 0 MiB free beyond its floor and interactive reserve, so even the minimal step of 512 MiB cannot be granted` (log `🗑️generated/cuty-1.log`, report `.cache/b/r/m/components/runs/wAFxZuk/r/report.md`). 4482 MiB is well below what the machine can ever grant (16 GB less the 3276 MB floor); memory was occupied at that moment.

## Root cause

In `ParentComponentMemoryV1.#ask` (`🧵️job-slots/🟦️.ts`) the growth law verdict `wait` means "attainable (need within the holdable memory) but the observed free room is short now". The code recorded it as `#unattainable`; `acquire` then returned false with `#waitedOut=true` without queueing at the capacity gate, and `attempt` threw `ParentComponentGrowthUnattainableErrorV1` as soon as the grant carried nothing. The earlier fix (component-growth-deadlock.md) rightly stopped waiting for the whole ask, but it also turned a transient busy host into a hard refusal. The message was wrong too: `room` is the momentary free memory (0 MiB), not the ceiling, yet it claimed the machine "has only 0 MiB".

## Design

- `wait` is no longer a refusal. `#ask` announces it (new bilingual progress line `growth.waits`) and returns the minimal step; `acquire` hands it to `growth.acquire`, which queues it at the capacity gate for `waitMilliseconds` with the build signal. A timeout sets `waitedOut`; with `carriesNothing` the pass loop polls and asks again (retry, existing `carriesNothing && waitedOut` path), so the build waits until the host frees room or a fleet placement becomes admissible, and cancellation aborts the queued ask and the loop (`signal.throwIfAborted`).
- No deadlock: only the minimal step (one fleet footprint beside the controller) is queued, never the whole shortfall, and the waiting pass holds no slot or reservation; the fleet/local branches are re-evaluated on every poll.
- Beyond the ceiling stays an immediate refusal: `growable`/`withinCeiling` fail before any ask and `attempt` throws `ParentComponentMemoryRequiredErrorV1` (need and allowance, both languages). Every ask that reaches `#ask` is within the ceiling, so the unattainable state and `ParentComponentGrowthUnattainableErrorV1` (with its misleading text) became unreachable and were removed together with the `growthUnattainable` messages (en, de).

## Files

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧵️job-slots/🟦️.ts`
- `.../🧵️job-slots/🧬️schema/🔣️.json` (removed `errors.growthUnattainable`, added `growth.waits`, en + de)
- `.../🧵️job-slots/🧪️tests/🪜️incremental-growth/🟦️.ts` and `🔣️.json`

## Tests

- Vector: verdict `wait` (3500 MB available, step 1447 MB, need within ceiling): two gate timeouts then granted; asks `[1447,1447,1447]`, route `local`, three bilingual waiting lines.
- Vector: ceiling 2000 MB below the need: refused at once with `ParentComponentMemoryRequiredErrorV1`, no ask.
- Test: abort while the step is queued rejects promptly (one ask, under 2 s).
- Former vector "step above free memory is refused at once" replaced by the wait vector.
- `repo test-file`: incremental-growth (8), zero-grant (4), attempt (9), growth (10), parent (21), job-slots (5): all pass. No third-party oracle exists for this admission queue; the vector table is the language-agnostic spec. The growth law itself is unchanged (its Python oracle untouched).
