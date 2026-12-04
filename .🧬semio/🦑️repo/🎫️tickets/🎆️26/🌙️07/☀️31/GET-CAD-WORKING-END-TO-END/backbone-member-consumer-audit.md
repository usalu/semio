# Backbone Member Union Consumer Audit

The direct TypeScript decoder and `BinaryBackboneMessage` consumers in framework, CAD and Hub were checked after adding the member ordinal. The ordinary document batch parser requires `mutations`; inbound parser permits `retract` or that ordinary parser; actor binding explicitly refuses `member`; shell identity-port inbound accepts only `mutations` and `retract`. The worker reservation runs the ordinary parser and checks document scope. The plugin runtime byte reader checks cold genesis and leaves the next actor binding to enforce the member refusal. No direct exhaustive switch or unchecked member payload access was found in the production consumers. The isolated scoped member helper explicitly requires member and trusted composition resolution. Barrel files only re-export the type and functions.

One existing worker-wire suite had a confirmed stale assertion: it expected the old `member lanes are Rust-only` decoder error for malformed ordinal 3. It now checks the actual malformed field-count refusal and separately proves canonical member round-trip while the actor inbound parser continues to reject that member. The exact focused existing suite and a source-only check of the corrected helper and changed suite are queued through repo.

The earlier `member-lane-artifact-typecheck.log` ended while waiting for capacity; the process is absent from current capacity status and the log has no compiler verdict. The earlier helper typecheck passed before artifact-ID correction and cannot be treated as a check of the current code.

The shared actor-backbone hostile corpus also labeled the malformed ordinal-3 record as an unknown variant. It retains that malformed record under an accurate name and adds an actual unknown ordinal 5; the exact actor-backbone suite is separately queued.

The exact worker-wire suite passed 11/11 through `repo test-file` on snapshot `706c452ec4a0`. The two-file source-only check reported no helper diagnostics, but failed on two existing unrelated `BrowserActorActionPayloadV1.bytes` accesses in the same worker-wire test (lines 23 and 26, TS2339; segmented-download has no bytes). Neither error is in the modified member assertions. The helper-only source check and exact actor-backbone suite remain queued.

At the coordinator’s request, both unrelated TS2339 sites now explicitly require the `ui-intent` payload variant before accessing bytes; the exact sequence and Pack assertions are unchanged. The two-file source check and exact worker-wire suite are being rerun.

Final current-source verification: worker-wire suite 11/11 passed (`bc9d0df68084`); actor-backbone suite 11/11 passed (`ddab592b5a58`); source-only TypeScript check of corrected member helper and worker-wire test passed two files with zero errors. All three waited for capacity and ran locally after remote infrastructure fallback.
