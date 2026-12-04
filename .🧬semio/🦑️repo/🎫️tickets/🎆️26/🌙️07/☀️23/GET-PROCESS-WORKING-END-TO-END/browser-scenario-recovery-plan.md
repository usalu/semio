# Serialized Browser Scenario Recovery Plan

Read-only mapping of current `acceptance.sh`, `run-actions.sh`, `run-forest-render.sh` and `run-wu-chain.sh`; no browser started or active receipt modified. The existing aggregate uses a single `V` and has no built-in mixed-tag merge. A composite of individual results is a separately documented acceptance oracle, not the original aggregate status. `run-forest-render.sh` removes files for its tag: use a fresh unique tag and leave the failed original report/log/status intact. Preserve every original pass unchanged. Never reuse a running scenario's port; wait for its owner and listener to finish.

All paths below are ticket-relative. First 15 scenarios use `actions-preload.js`, `LIGHT=1`, and `process-actions-<name>.json`; last four use `process-<name>.json`, `LIGHT=1`, with `actions-preload.js` only for interactions and cancel-load. Counts are current parsed fixture lengths and must be rechecked against the exact saved fixture used for a run.

| Scenario | BiDi port | Steps |
| --- | ---: | ---: |
| historyedit | 9533 | 32 |
| world | 9534 | 77 |
| machines-all | 9535 | 349 |
| machines-update | 9536 | 14 |
| panels | 9533 | 13 |
| docs | 9534 | 27 |
| place | 9535 | 9 |
| steps | 9533 | 40 |
| transfer | 9534 | 23 |
| history | 9535 | 25 |
| viewer | 9536 | 16 |
| machines-import | 9533 | 34 |
| machines-metal | 9534 | 74 |
| machines-concrete | 9535 | 65 |
| machines-robotic | 9536 | 65 |
| interactions | 9536 | 16 |
| cancel-load | 9537 | 17 |
| load-trace | 9538 | 5 |
| role-cycle | 9539 | 29 |

For one failed action scenario, run the same `run-forest-render.sh` directly with a never-used `TAG`, corresponding `SCENARIO`, port and preload above, preserving the original memory and serial constraints. For the other four use the indicated preload policy. The runner performs capacity admission, emits `<TAG>.status`, `-report.json`, `-out.txt`, `-live.txt` and screenshot; any preexisting outputs for that tag are deleted, so check all names and use a unique claim. An early BiDi timeout with no complete report is a failure, never an empty pass. Preserve the existing failure evidence and give retry its own report, status and tag; use only one successful result for each named case in a final explicit mapping.

For every selected result, independently require: terminal runner status `0`; report `run.tag` matches that run's fresh or original tag; `run.scenario` identifies the intended fixture; SHA-256 matches the exact `STEPS` bytes supplied by `STEPS="$(cat <fixture>)"` (shell command substitution strips trailing newlines); expected and ran counts equal the parsed fixture length; `stepResults` names and order match the fixture exactly; `run.passed` true, `run.failures` empty, no exception/timeout step or new step errors, and no console errors; report's Process and robotic wasm SHA-256 plus provenance SHA-256 both match the same verified cut8 pair. Preserve report, status, fixture bytes and digest, runner output and the original failure. Apply the same checks to previously passing reports, not merely aggregate green text. A fixture edited between cases changes the required digest; save and bind each actual fixture version and distinguish it in the final proof.

Before and after every recovery, run the existing read-only publication verification for both components (`publish-hub.ts <component> --verify --with-provenance`) and served activation verification; compare both identities with the captured cut8 pair and with the scenario report. A change or failed verification invalidates mixing results across that boundary. The existing aggregate checks status, `run.passed`, counts and both pair identities, plus pre/post publication checks; it does not explicitly check the scenario digest, tag, or ordered names, so the composite oracle must add those checks.

The handoff also requires three distinct successful `run-wu-chain.sh` executions. Each chain runs three utility probes and a world scenario, checks complete reports and identical pair before/after, and must finish `done fail=0`; retain all four per-chain status/report pairs, compare identities and independently verify their scenario digests and ordered step names as above. Passing a world scenario alone is not the three-chain proof. No source or receipt rewrite should convert the failed full aggregate to green; record a separate final mapping and each chain's receipt.

## Recovery for the live V10 publication

Use the grouped V10 run’s retained fixture receipt and Process/Robotic identities for recovery. The existing serial batch selects exact named light or heavy scenarios with a fresh prefix, and the composite oracle accepts explicit per-scenario attempt mappings. Keep the primary errors and logs intact, and wait for the primary controller to release its Firefox and preview leases before starting an independent recovery. Reverify all selected reports and all three World chains as one composite against the original activated publication.

### Updated Steps requires a new grouped fixture receipt

The original grouped fixture receipt includes the scenario inventory as well as assets, and the composite oracle accepts one fixture receipt digest for all selected reports. The corrected Steps bytes no longer match the original scenario digest. Run a fresh full grouped suite against the same activated publication under a new tag and new fixture receipt. The original reports and receipt remain available for diagnosis.

### Corrected fixture preflight verified

The full corrected Firefox preflight completed with both History modes. It validated 1,182 steps across 30 scenarios and staged 50 fixtures. All 50 asset digests match the original run. After normalizing the per-run History capability path, the Steps file is the only scenario whose digest changed. The original fixture receipt remains untouched.
