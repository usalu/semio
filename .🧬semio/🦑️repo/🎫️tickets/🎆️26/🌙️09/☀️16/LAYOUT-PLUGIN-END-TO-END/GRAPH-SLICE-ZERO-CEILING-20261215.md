# Graph slice "grew to  MB, more than the 0 MB" (2026-12-15)

## Root cause
- The slice pool (`build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs`, the `squeezed` branch) treats `memory-budget`, `memory-pressure` and `slice-killed` the same way. All three emit the decision `cut`, with `kind=error.currentMegabytes` and `limit=error.limitMegabytes`.
- A `memory-pressure` error comes from the pressure watch (`🌡️pressure`). It carries `{kind,value,limit,seconds}` (here the macOS "free memory below floor" or "critical" measure) and has no `currentMegabytes` or `limitMegabytes`.
- So `kind` rendered as "" and `limit` as 0. The text claimed "the slice worker grew to  MB, more than the 0 MB a plan may take". That was false: the worker did not exceed any plan ceiling. The host was short of memory. There was no zero ceiling in the capacity grant; the grants (1580/1953/4003 MB) were fine.
- The "150 repeats of step 2" are mostly one cut re-rendered: `cut` is in `NOTICE_KEYS_V1`, so the service appends the last cut notice to every progress frame for 300 s. In-run levels do escalate (2..6, then the typed `memory-pressure` refusal; covered by the existing cut-stops test).
- The real stall is the host pressure: the log shows "host warden is holding the worker (danger, swap-ceiling)". Cutting does not help a host that is out of memory. That is a host-level condition, separate from this message bug.

## Fix
- The pool emits a distinct decision `cut-pressure` for `memory-pressure`, carrying the real numbers: `kind`, `minimum` (measured value), `limit` (threshold) and `floor` (seconds sustained).
- New texts `host-slice-owners-cut-pressure` (en and de) in `🧬️schema/🔣️.json`; `cut-pressure` added to `NOTICE_KEYS_V1` in `🏛️service/🌐️host/🟨️.mjs`.
- `cut` is now only emitted when the worker size and grant ceiling are real (`memory-budget`, `slice-killed`).

## Tests
- `🧪️tests/✂️cut-stops/🟦️.ts` extended: the pressure stall must produce `cut-pressure` with real numbers, and the rendered en and de text has no placeholder and no "0 MB". It passes.
- Same file: the "exit code other than a signal" test fails on the old message string ("Slice worker exited with code 1" vs a `failed build.resident...` string). A peer change, not mine.
- `🧷️grant-floor`: 2 failures (expected 6553 limit in run-alone/readmit decisions). I did not touch that path; likely a peer change in flight.
- `cut-load`, `plan-limit`, `worker-state` pass.
