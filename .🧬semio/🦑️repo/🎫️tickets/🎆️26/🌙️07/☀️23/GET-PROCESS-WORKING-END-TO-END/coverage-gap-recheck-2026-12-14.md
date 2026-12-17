# Coverage Gap Recheck, 2026-12-14

A read-only recheck of the gaps in `process-feature-coverage-2026-12-08.md` against the current tree. No tests were run for it.

| Gap | Verdict | Owner (12-14) |
|---|---|---|
| P4 out-of-range diagnostic, browser side | Open | browser-scenario agent |
| P13 viewer-close-diagnostic | Registered in the runner; no run on record | hub/Chrome agent |
| C8/C9 stock resize/move, browser side | Open; native only | browser-scenario agent |
| M4 hover latency bound, browser side | Open; native only | browser-scenario agent |
| M8/M10 machines-all | Open. The framework file `…/🛂️manifest/metadata.rs` line 24 still admits against the whole retained grant (`retained_clone_grant_admits(cx.retained_grant(), d)`), which is the root cause in `receiving-scope-2026-12-08.md` | hub/Chrome agent |
| U1/U2 two-client browser journey | Open. The scenario json and runner exist but are not registered | multi-user agent |
| U3 presence | Native tests exist (17); nothing in the browser | multi-user agent |
| L1/L2 German | `place-de` and `remove-workshop-machine-de` are registered; not run | i18n agent |
| L5 English-only faults | Closed in code (`process3d_fault_notices`); no browser step | i18n agent |
| O1 responsive, O2 tutorial | Closed | — |
| O4 Firefox BiDi | The serial batch is wired for Firefox; no passing run | after Chrome is green |
| history-capability / history-reference | Exist but are env-gated and not in the default acceptance | hub/Chrome agent |
