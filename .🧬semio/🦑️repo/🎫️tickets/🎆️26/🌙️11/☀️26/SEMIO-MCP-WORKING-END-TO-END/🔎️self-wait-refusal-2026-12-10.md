# Self-wait refusal fired under transient contention (2026-12-10)

## Root cause
`hostAncestorDeadlockV1` (`🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts`) had two refusal clauses:

1. `minimumMegabytes > possible` (need above the ceiling the machine could give with the ancestors' grants held for ever): correct.
2. `otherRunning === 0 && waitedMilliseconds >= load.overrideAfterMilliseconds`: wrong. The gate counted only ledger grants that are neither ancestors nor lent. A nested request that waited for memory taken by the floor, foreign or unmanaged processes saw `otherRunning === 0`, and after 120 s it was refused as "waiting for itself" even though 12596 MB were reachable for a need of 2048 MB (here after 677 s).

Truly unreachable needs (need above what the host can ever give) are already refused by the separate `memoryUnreachable` law, so clause 2 had no legitimate job.

## Fix
- `hostAncestorDeadlockV1` now refuses only when `ancestors > 0 && minimumMegabytes > possible`; the facts `otherRunning` and `waitedMilliseconds` are removed.
- The gate (`🎫️gate/🟦️.ts`) no longer computes `others` and no longer passes them.
- Transient contention keeps the nested request waiting (and it can still draw on the enclosing grant through the existing nested lease and credit).
- Rust: the `semio-framework-capacity-decision` crate and the gate selection crate do not mirror this law (no ancestor-deadlock logic, no `ancestorHolds`), so no Rust change is needed and both stay consistent.

## Tests (`🧪️tests/🪢️ancestors/`)
- Language-agnostic fixture `🔣️.json`: policy reduced to `budgetBasisPoints`, cases lose the two removed facts. Cases: need fits beside the grant (no refusal); grant leaves less than need (refusal); need fits the ceiling with ancestor only, 120000 ms or more waited (no refusal, was refusal); long wait with fitting need (no refusal); need above ceiling (refusal); no ancestors (never).
- `🟦️.ts`: new integration test where a nested request with an eager override time (50 ms) and 0 MB available keeps waiting 500 ms and is never refused with "wait for itself".
- Result: `repo test-file .../🪢️ancestors/🟦️.ts`: 11 pass, 0 fail. The integration test also passes when the request is admitted through the nested credit; the fixture cases are the strict regression guard.

## Deployment
- Installed `repo` embeds the TS: `repo run repo-mcp:install` was started (see ticket chat for completion).
- The resident host service (`host-dde837d58991`, code identity `dff366ee2411`, launchd owned, 0 running, 0 waiting) loads the gate from a source snapshot. I did not restart it (it is shared); a changed code identity is expected to be picked up on the next start, and it ends after 1800 s idle. If the next `repo run @semio-tech/framework-os-mcp-rs:build` still shows the old message, run `repo service host stop` while nothing runs.
