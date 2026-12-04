# Native Fleet Rate Collection

## Rate collection and partial results

Full and origin-scoped fleet status now read rates through the existing launcher-bound native fleet task. The task calls the same Rust ring reader that already serves the rates-only command. It reads a bounded number of physical origins with four concurrent readers and publishes each origin’s observed counters. The existing report aggregation retains the fleet totals, selected-origin totals, trailing windows and bilingual ordering. An aborted or incomplete source retains published observations and reports the failure. A configured native executable that cannot run fails the source. The TypeScript reader still serves commands owned by the TypeScript entry.

The worker and rates adapters share their private launcher binding, process stream and native deadline. The stream uses the framework process observation interface. A missing executable settles immediately, and cancellation reaches the child even when output is pending.

## Live public queries

| Public query | Before | After |
| --- | ---: | ---: |
| Full JSON summary | 5.601 s | 5.137 s |
| Windows worker origin and workers section | 6.435 s | 7.971 s |

The before run reported rates as timed out and showed partial rate observations. The after run completed the rates source. These are individual live-store measurements under changing load. The worker-origin query remained limited by its other fleet readers. A separate public German origin and rates query returned only the selected origin’s 47 counters alongside the 47 fleet counters and the original three trailing windows.

## Verification

The neutral fixture recorded rings for two origins and left a third origin without rings. The native process matched every row from the TypeScript ring oracle. Ajv validated the native messages, and the fixture pinned the merged totals and single-origin projection. The new failure checks exercised cancellation after publication and refusal to switch implementations if the bound executable is missing. The fleet and readiness suite passed 49 tests and 6,208 assertions on macOS.

A disconnected Linux ARM64 kernel ran both first-party read tasks on the same physical fixture. The worker test preserved the two running workers, their attempts, and the absent origin. The rate test preserved every expected origin window and the summed fleet counters while excluding the origin without rings. The native tasks took 8.39 ms and 18.10 ms respectively inside the guest. Native Windows execution remains unverified. [Guest runner](run-linux-guest.py) · [Guest probe](linux-guest-probe.go)
