# CAD Dev resource retry and Windows preflight handover

## Verification

- The existing CAD Dev command, PID 52362, remains active. Port 6020 refused the HTTP probe. The latest inventory frame showed 588 completed owner checks, 541 restored checkpoints and 2,209,979 verified memo rows. Resident PID 3384 still has an in-flight slice. The inspected slice child was stopped at the last sample, which makes coexisting old progress and new capacity-wait messages particularly easy to misread.
- The authenticated Hub successor PID 17154 is waiting for resident PID 3384 to release its running graph slice. The authenticated browser retry and canonical runtime checks remain queued behind their respective owners.
- The initial Windows preflight expired without a submission. Its successor has taken ownership with PID 42045 and is waiting for a ready g1-m05 registration. The Linux owner PID 79698 fetched an advertised cache status response with the CAS partition sample absent. The previous Linux submission had failed HTTP 507.
- Native Engagement reached the third managed attempt and the macOS warden killed its Cargo wrapper before any named assertions ran. The final signal came from alarm 36620.b6ab9b2d@1796392833503, compressed memory rising, at 749 MiB. The result is bound to source snapshot sha256:1286d3838f3d. One of its 296 observed files changed during the run. The same stderr contained 28 xcrun cache diagnostics and seven linker warnings, with no error: linking frame. A standalone macOS probe reproduced the cache diagnostics while xcrun resolved clang and exited zero.
- Paid entered its regular Repo test-file route on snapshot sha256:e3fb96d31707, PID 35123. Pane, History, Import Media and Import Progress follow the existing sequence. Engagement retry PID 36537 is armed behind Import Progress PID 19967.

## Resident progress

The host retains notable graph decisions for five minutes so dropped progress frames do not hide them. That retention repeated a message about replica settling alongside each current capacity wait after the worker had already been killed externally. An external stop now records a dedicated restart decision with the signal, in English and German. The notice describes the previous worker, and the primary progress frame continues to describe the current stage. The existing cut policy and retry budget stay in effect.

The added test reproduced the missing resource restart decision before the change. The nine cut-stop tests passed in the integrated run after fixing the expectation for a recovered host inside its grant. Python independently parsed and formatted the bilingual JSON entries. The separate restart-cause test exposed a dependency on live host pressure in its fake-worker harness. Injecting the harness's no-hold and immediate-calm responses let the affected ordinary-exit tests execute and pass under current pressure. The broader restart-cause run still produced a wall-clock timeout elsewhere under concurrent host pressure, so its full gate remains open.

## Capacity and next verification

Three delegated agents are unavailable under a usage quota. The current parallel work uses native Repo commands and fleet watchers. Host capacity evidence included only 2.67 GiB available with active swapping and several gigabytes already reserved. The queued 384 MiB graph test was still gated. Running more local compilers would increase the pressure on the existing graph and native builds. End-to-end timing depends on the Dev response, the authenticated Hub route, native assertions and fresh signed Windows and Linux test results.

Persisted graph checkpoints and smaller exact suites already reduce repeated work. For longer-term improvements, make generation handover resume from the same verified checkpoint boundary, expose live CAS space and replica eligibility together with each platform's readiness, and keep source-bound verdicts independent of optional diagnostic uploads. The progress logs also need structured stage and last-event fields so a monitoring agent can reliably tell one old kill apart from repeated deaths.
