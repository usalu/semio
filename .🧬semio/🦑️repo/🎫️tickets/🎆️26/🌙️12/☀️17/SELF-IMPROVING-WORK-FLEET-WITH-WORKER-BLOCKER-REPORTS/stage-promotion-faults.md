# Stage promotion faults of m10, m17, m18, m20, m08, m21 (after `promotion.stage`)

Evidence: `ready-log-*-failed.txt` and `ready.json` of the origins in `/Users/Shared/semio-store/v1`, 2026-12-19 00:20 to 00:45 CET.

## Root causes

| Worker | Finding |
|---|---|
| m10, m17 (`repo run repo-mcp:install`, a `current` command) | The tooling publication of the promotion waits for memory up to 300 s and is deferred (m17: needs 4348 MB, 3.4 to 3.7 GB spare above the floor while graph-service 1.5 GB and worker-status 1 GB run). The door then adopts (`currentAdopting`) and `acquirePartitionGroupV1` falls back to a stored group of the same door that holds only a subset of the kernels (`partitionFallback`). m10: that group has no `task` kernel, so the command dies inside with the internal error "The pinned partition of this command holds no kernel" (exit 1). m17: no group at all, "No coherent authenticated partition group is available" (exit 1, wrapped as "repo install failed (exit status: 1)"). |
| m18 (`dependencies sync`, a stage command) | Door promotion failed ("The tooling reservation is gone and cannot grow to the publication size", host spare memory 2.4 GB), the stage fell back to the previous door snapshot as designed, but the kernels were then promoted a second time in the same start (same starvation, raw error printed), the candidate group was empty and the start ended with "No coherent authenticated partition group" (exit 1, counted attempt). This is the interaction of the new stage promotion with the partition pin: every stage start asks for a multi-GB promotion of its own. |
| m08 | Fault `null` and no sealed snapshot at all: "No sealed snapshot exists yet and the live tree cannot be promoted: peak-profile imports `cargoProfileConfigurationV1` ... half written". The export exists in the tree (admission/🟦️.ts), so m08's replica is divergent: `attest.json` `manifestJudged` says 25 missing and 5 extra files (4 held, 22 audited). Not fixable by code of the stage; the replica has to converge. |
| m20 | Stale record, not a divergence: the E0063 `ArchiveRuntime` error is from 21:21 CET (a half-landed peer edit). m20 later promoted snapshot `2aa2ac43cc85` (4354 files, 301 s wait) and runs the repo-mcp stage; `ready.json` `lastFailure` kept the old line and `why-not-ready` printed it as if it were current. Tree compiles on g1-server. |
| m21 | Refusal is `replica-catching-up` (4918 events), correctly shown; `lastFailure.fault` is null. |
| why-not-ready "stage-failed" for m08/m21 | The installed binary (generation `2c8e8a29`, built 23:51) answers "working in stage native 1/6" (m08) and "refused ... (replica-catching-up)" (m21) now: the earlier "(stage-failed)" came from records with refusal `stage-failed` and no fault (the rule shows a retry refusal only when a fault exists). The fault was null because no `faultPatterns` row matched the cause lines "Cause: No coherent ..." and "[implementation] No sealed snapshot ...". |

## Fixes (tree, effective with the next green generation)

1. `sealed/🚦️trampoline`: a stage whose door promotion failed no longer promotes the kernels again (one starved promotion per start, `promotionAccepted=false`). A stage or `current` command that ends without a group covering its kernels now says `groupUnserved` (new text EN/DE, schema `texts`) and exits 75 (retry) instead of exit 1 with the internal pinned-partition error or "No coherent ..." (`servesWholeV1`).
2. `sealed` policy `promotion.stage.reuseMilliseconds` = 600000 (schema `required` + EN/DE description, data, `sealedExplicitActionV1`): a snapshot younger than 10 min is reused by stages (no look at the tree), a restart, `current` command or aged snapshot promotes as before. The stages of one readiness round share one promotion instead of each starting a starved multi-GB one.
3. `ready` schema `faultPatterns`: `^[implementation] No sealed snapshot exists yet ` and `^Cause: ` rank after `Error:` rows, so `ready.json` names the real cause (also fixes why-not-ready showing the first "failed" fallback line for m17 and m18).
4. `fleet-status/🩺️why-not-ready` (TS, Python oracle, Rust twin, `🧪️cases.json`, messages EN/DE): a fault that comes only from the last failure while the stage runs again is shown as "working in stage X n/6; the previous attempt failed: ..." (`stage-previous`), so m20 no longer looks like it fails right now.

Tests (pinned bun, repo root): `ready/🧪️tests/🎯️fault` 6 pass (+Python oracle OK); `fleet-status/🩺️why-not-ready/🧪️tests` 9 pass (TS vs Python, store reading); `sealed/🧪️tests/🗂️store` 28 pass (reuse window laws); `sealed/🧪️tests/🚦️trampoline`: both stage tests pass (starved stage: exit 75, one promote call, EN+DE notice, no "No coherent"; reuse of a young snapshot, backdated promotion cases). The Rust twin of why-not-ready was edited but not compiled (cargo lane not run); `repo typecheck` not run.

Not mine and failing: trampoline test "a cold named fleet run launches once ..." (exit 23 instead of 1 on the inherited pin for `--on=any`), another agent edits `inheritedPartitionRefusalV1`/`partitionKernelEntriesV1` in the same file.

## Blockers

- Resolved with evidence: `g1-m20-215` (stale compile record), `g1-m10-406` (fixed in the tree, takes effect with the next generation).
- Left open: `g1-m08-77` (No coherent group: m08 replica has 25 missing files; fix is convergence, the notice text is now clearer), m17/m18 reports of the same family stay with their counts until workers adopt the generation.

## Open

- A failing start with exit 75 still counts as an attempt in the ready loop (backoff stays at the first level, degraded after 3); a non-counting class for "promotion deferred" would need a new ready code with texts.
- The publication size (4.3 to 4.6 GB on 16 GB hosts with graph-service and worker-status resident) can exceed the spare memory for good; the stage reuse window reduces how often it is asked, the sizing itself is the host-capacity owner's.
