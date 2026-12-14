# LLC: loose-local.ts red and the TS replica test sweep (13 Dec 2026)

R = 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica, T = R/🧪️tests. Edits made after `FLIGHT 74 VIEW READY` (15:31).

## Before (per-file sweep of all 64 files of T, one `repo test-file` each, plus tiers 🟦️.ts)
Red: `🪨️loose-local.ts` 1, `♻️retirement-lift.ts` 1, `🌿️git.ts` 2, `📶️protocol-cache.ts` 1, `🔬️profile.ts` (suite error), `🛟️boot.ts` 2, `🟦️.ts` 1 (load flake), `💥️killpoints.ts` (load flake), tiers `🎣️tiers/🧪️tests/🟦️.ts` 1. Everything else green; `🌪️harness.ts` and `🌪️sweep.ts` hold helpers only.

## Causes and fixes
- `🪨️loose-local.ts` (`absorbLooseV1`): PRODUCT bug. `absorbLooseV1` (apply path and heal sweep) asked only the fleet witness, while `absorbQueuedLooseV1` and `looseHeldV1` also ask the local witness (kept pack only this machine holds), so a replicated loose object held by a local pack was written. Fix in R/🪨️loose-drain/🟦️.ts: new `localWitnessOfV1` (cached read of the local witness), used by `absorbLooseV1` and `looseHeldV1`. 4/4.
- `♻️retirement-lift.ts`: test drift from publish level 3 (attestations hard-coded level 2). Test now takes `PUBLISH_FLOOR_POLICY_V1.currentPublishCode` and gains a `below` origin (level - 1) that must not be lifted. 2/2.
- tiers `🟦️.ts` "checked-in project settings register the hook command": test drift. The walk up for `.claude/settings.json` left the source snapshot and found `~/.claude/settings.json` (no hooks). It now stops at the directory that holds `🧰️framework` (the project root); in a snapshot without `.claude` it returns, on the live tree it checks the real file. 261/0.
- `📶️protocol-cache.ts`: PRODUCT behaviour missing against its contract (stale answer at once, one background renewal, forty origins read at once). R/📶️protocol/🟦️.ts: `answerV1` (first question waits, a stale answer returns at once while exactly one renewal runs), `fleetReadsKindV1`/`fleetReadsReassertV1` use it, `fleetProtocolV1` reads origins with `Promise.all`. 2/2.
- `🔬️profile.ts`: test drift (imported `PROFILE_REQUEST_POLICY_V1`, `profileSecondsV1`, `recordProfileV1` that do not exist). Rewritten to the schema-first API (`PROFILE_POLICY_V1`, `parseProfileRequestV1`, `captureCpuProfileV1`, `watchProfileRequestV1`). 3/3.
- `🛟️boot.ts` (2 tests): test drift. `publishCodeSnapshotV1` writes `event-pins.json`; the boot ladder (`codeSourcePlanV1`) puts a pinned generation first, so the newest published snapshot beat the attested one. The two attest-preference tests now remove the pin (`unpin`) so they test attestation. 26/0.
- `🌿️git.ts` "follower holds its stage through a bounded author slice": test drift from the follow drain loop (`followDrainDueV1`, 🌊️drain.ts): one `followOnceV1` now folds all slices of the pinned cut (1026 events) and materialises the stage only with the complete cut. Test renamed and rewritten to that contract (events 1026, stage equals the complete one). Lost coverage: it can no longer observe the state between two slices inside one turn (no hook exists).
- `🌿️git.ts` first failure ("stage by hand ... staged(b) empty") did not reproduce on rerun (another lane edited that test meanwhile: wait loop for the index tree).
- `🟦️.ts` "retired daemon ... publishes nothing" and `💥️killpoints.ts`: red only while eight other runs shared the machine; green alone (90/0, 4/0).

## Verified by
Each file run alone with `repo test-file`: loose-local 4/0, retirement-lift 2/0, protocol-cache 2/0, profile 3/0, boot 26/0, tiers 261/0, 🟦️.ts 90/0, killpoints 4/0. Final run of git.ts together with loose-local, retirement-lift, protocol-cache, profile: see the line in coordination.md.

## Not done / open
- INSTALL REQUEST (LLC): R/🪨️loose-drain/🟦️.ts, R/📶️protocol/🟦️.ts (product, TS replica only) for the next flight. Rust twin: the Rust engine already treats local packs in `absorb`? Not checked (no cargo run).
- Module-own test `R/🔬️profile/🧪️tests/🟦️.test.ts` imports `captureProfileV1`, `processProfileRequestV1` that the product does not export (written by the PDF-editor lane 03:48, depends on a closed ticket folder); not touched.
- Coverage drop in the git.ts slice test as written above.
