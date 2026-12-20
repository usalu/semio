# Dependency Bootstrap Round 11 (tools stage blockers)

Times are CET. Evidence: `.🧬semio/🦑️repo/🚧️blockers/<origin>.jsonl`, `/Users/Shared/semio-store/v1/origins/<origin>/{ready.json,ready-timings.json,ready-log-tools*.txt}`, `fleet mesh call g1-m13 listing`.

## 1. g1-m13-426 (148x, `declared-runtime-provider-missing`, @semio-tech/print) and g1-m13-498 (9x)

Verdict: already fixed in the tree, and installed (verified on m10).

- Cause (see `☀️16/OPTIMIZE-WORK-FLEET-PRODUCTIVITY-ON-MAC-MINI-M4/print-provider-persisting.md`, Follow-up 3): the Source endpoint links of `♻️mit-bestand` are part of the replicated worktree, so a machine that never built the generation `j/<prefix>` already holds the canonical links. `qualifyRepositoryDependencyBootstrapReadyV1` passed its link precheck, walked the generation, found the directory absent and threw the provider refusal out of the protected read frame. The producer therefore never reached the production of the missing generation: one absent generation failed the stage for ever (retry hold of 6 h, then the same again). It was not a defective tree and not a stale pack.
- The `state` field (`absent`) in the later m10/m17 sightings is only the diagnostic of Follow-up 1/2 (12-19 about 18:00), not the fix. Last 426 sighting: m10 12-19 18:55:59. The fix (qualify catches the refusal, answers "not qualified", the producer builds the generation) was written 12-19 20:01, after the last sighting.
- Evidence the fix works: m10 tools runs after it: 22:51, 23:14, 23:34, 23:54 all `ok`; m10 is `ready`. m13's tools stage no longer fails on print: its 12-20 11:53-11:59 runs reach the Nx activation (blocker 521 below). No `print` text in m13's current tools log.
- Test (rerun): `bun test --timeout 200000 ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧪️tests/🕳️absent-generation/absent-generation.test.ts` : 1 pass / 0 fail (language-agnostic fixture `🔣️.json`, independent `existsSync` oracle). Re-run now.
- g1-m13-498 is NOT the same fault. Its fault detail is `bootstrap.dependency-patch-invalid` for `nx@23.2.0.patch` (sha c78fe448..., hunk at line 2047 expects 7/7 lines, found 6/6). Seen 9x on 12-19 15:44-16:45. The patch was repaired (current sha 3a6c5374..., 155645 bytes; m13's replica has the same size, mtime 12-19 15:46). Independent oracle (Python hunk-count walk over all hunks of the current patch): 0 bad hunks. No sighting since 16:45.

## 2. g1-m17-228 (27x, "Reserved Native service directory required") - code bug, fixed at the root

The earlier verdict "operator-dependent, machine-local volume state" is withdrawn.

- Cause: two policies contradicted each other for every silenced volume. `💾️storage/🍎️image/🤫️silence` creates `.fseventsd` itself with `serviceDirectoryMode` 493 (0755) and only `no_log`; the witness (`📤️publication/📚️witness/🍎️events`) demanded mode 448 (0700) and a `fseventsd-uuid` file, so `observeNativeVolumeEventServiceV1` refused any silenced volume root. It is called by `captureRepositoryDependencySelectedPlanV1` (opening/publication line 36) on the Tools plan root, hence the tools stage failed.
- Why m17 stopped at 12-20 01:08: not established. The witness code was not changed before today, and m17's `ready-timings.json` no longer lists the tools runs after its last failure (00:55-01:08, 807 s), so the first passing run cannot be read; m17's stage trees are protected. What the code allows: the refusal fires only when the observed Tools plan root is a mounted volume root (inode 2, device differs from its parent) whose `.fseventsd` exists at mode 0755; once that root was no longer such a root at that moment (volume re-attached or recreated, `.fseventsd` absent) the observer returns `null` and the stage passes. So the heal was incidental, and the fault returns whenever a silenced volume root is observed. That is what the fix removes.
- Fix: the observer returns a closed state union `NativeVolumeServiceStateV1`: the macOS-owned state (unchanged strictness: mode 0700, UUID file, UUID association, parent identity) or the new `NativeVolumeSilencedServiceV1` (`kind:"silenced"`): directory is real, same device, mode equals the silence schema `serviceDirectoryMode`, and `hasNativeImageVolumeSilenceMarkerV1` (the silence module's own marker function: regular single-link `no_log`) holds; the marker is re-checked on the volume device and all three physical identities (root, directory, marker) are re-stamped before returning. No constant is copied: mode, marker name and marker check come from the silence schema and module. Every other shape refuses with the facts text `(directory:..,link:..,sameDevice:..,mode:..,expected:700 or 755 with a regular no_log)`.
- Census decision: the silenced service directory is plain stable content of the census (not excluded). It is written by us with fixed mode and an empty marker, so the two complete censuses and the exact-entry checks cover it, and any log file or tamper changes the digest. Only the macOS-owned directory is a "system" entry. The witness result's `service` stays `null` for silenced.
- State change during observation: `captureNativeImagePublicationWitnessV1` compares the final observation with the initial one by value (`observedService`, silenced vs macOS-owned vs null), and the two censuses compare equal; a change in either direction refuses.
- Callers checked: witness 🟦️.ts line 31 and 55 (adjusted: `observedService` for the association check, `eventService` only for the macOS-owned state); `🌐️platform/🟦️.ts` line 76 and 91 (only compares the observation before and after by JSON, works unchanged with the union); `opening/publication/🟦️.ts` line 36 and 171/218 (uses only truthiness: a silenced state counts as a present service role, which is exactly what the tools plan needs); the public re-export in `📦️packages/🟦️typescript/.../🍎️events/🟦️.ts` re-exports the function only.
- Tests: `💾️storage/🧹️cleanup/🧪️tests/🤫️silence/🟦️.ts` runs on a real small temporary image of its own (detached by that test only): silenced state (independent Python `lstat` oracle: dir, mode 755, regular single-link marker, no uuid), wrong mode (750) refuses with `mode:750`, marker is a link refuses, macOS-owned mode 700 without UUID refuses, silenced again after restore, and a mode flip to 700 during a witness capture refuses; it also asserts the witness schema directory name equals the silence schema's and that the two directory modes differ. The macOS-owned positive path is covered by the existing mocked service corpus in `📤️publication/📚️witness/🧪️tests/🟦️.ts` (`services`).
- Test results (host overloaded, repo runner queues behind other sessions' promotions):
  - PASS (real temporary image of its own, detached afterwards, 17 expects): `bun test --timeout 200000 ./🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📤️publication/📚️witness/🧪️tests/🤫️silenced-service/🟦️.ts` (new; mocks only the two lease/control checks; silenced, wrong mode 750, marker is a link, marker absent, macOS-owned shape without UUID, change between two observations).
  - Witness suite `repo test-file .../📚️witness/🧪️tests/🟦️.ts`: first run failed 24 with `silenceSchema is not defined` (the suite compiles the events source with explicit ports; fixed by binding `silenceSchema` and `hasNativeImageVolumeSilenceMarkerV1` there); second run 31 pass / 12 fail, the remaining failures are `ENOENT ... fixed.dmg` in the `exactServiceSelection` / protected-publisher tests (the test creates `fixed.dir`, the platform code expects `.dmg`), not in the events/service tests; not shown to be mine, no baseline run.
  - NOT passing/unverified: `💾️storage/🧹️cleanup/🧪️tests/🤫️silence/🟦️.ts` (extended with the same vectors plus a witness-capture state flip): under the runner it stalled 180 s after the first `openNativePlatformStorageV1` on the overloaded host (4 expects ran), result unknown.
- Operator verdict: withdrawn, no operator step. An install/sealed promotion is needed.

## 3. g1-m13-521 (11x, "Exact canonical managed Nx generation target required")

Verdict: already fixed in the tree, not yet proven on m13.

- Sightings 12-19 22:49 to 12-20 12:06 (all m13). m13's `.nx/installation` link has a 121-byte target (this host's canonical one is 108), i.e. it is not the canonical `<root>/.cache/b/t/m/nx/<digest>` form; its stage trees are protected, so the exact target is unknown.
- Fixes in the tree after the last sighting: `🔗️activation/🟦️.ts` classifies a link into another root's namespace as `relocated` (replaced, 12-20 08:08), and the machine-state seam (the generation store follows the declared machine state directory; old checkout store = relocated), test written 12-20 13:17.
- Test (rerun): `bun test --timeout 200000 ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🧪️tests/🏠️state-directory/🟦️.ts` : 3 pass / 0 fail.
- Residual: a link that is neither owned nor relocated nor shaped like a store namespace (for example a store layout of 12-05) is still refused as foreign by design. If m13 still fails after a promotion/install, the refusal text gives no target; adding the target to that refusal is the next diagnostic step (not done: the text key is shared with state-directory test expectations being edited by another session).

## 4. g1-m03-111 (26x, "Unknown or obsolete live dependency reference retained")

Verdict: already fixed.

- Thrower: `selectRepositoryDependencyRetirementCandidateV1` (`⚙️setup/♻️retirement/🟦️.ts`). An inactive generation referencing a present but unready generation was refused as an unknown live reference and blocked the whole store. Commit cb12bded (12-20 04:04) retires such an inactive generation first (`held` set). Sightings ended 12-19 09:25.
- Test (rerun): `bun test --timeout 200000 ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/⚙️setup/♻️retirement/🧪️tests/🔗️held-reference/🟦️.ts` : 2 pass / 0 fail.
- m03's later tools failure (12-19 11:48) is a different fault, "Actual whole artifact exceeds its retained Native funding", owned by the sibling session (m03 partition capacity). m03 is `ready` now.

## 5. g1-m08-53 (19x, "Installed package changed since capture: @semio-tech/process/... absent -> installed")

Verdict: already fixed in the tree (12-20 13:10), install/promotion needed on workers.

- Last sighting 12-19 00:07. The boot of the sealed implementation was remembered as failed after an installed-drift refusal instead of retried; a transient resolution failure was taken for an absent package. Test `🏛️sealed/🧪️tests/🧲️installed-drift-retry/🟦️.ts` (written 12-20 13:10) covers retry and no false "absent".
- Test (rerun): `bun test --timeout 200000 ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧪️tests/🧲️installed-drift-retry/🟦️.ts` : 3 pass / 0 fail.
- m08's current fault is a different one (admission wait of `repo_dispatch`, stage native).

## Files
- Changed: `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📤️publication/📚️witness/🍎️events/🟦️.ts` (silenced state), `.../📚️witness/🟦️.ts` (observedService), `.../💾️storage/🧹️cleanup/🧪️tests/🤫️silence/🟦️.ts` (real-image vectors).
- Created: this report. Nothing removed. No install run, no worker changed.

## g1-m17-228: final verification (coordinator, 12-20 18:56)
- The witness suite's 12 failures were older than this change: a bulk edit on 12-16 had turned `fixed.dmg` into `fixed.dir` in the macOS branch of the test. Corrected; 42/42 pass.
- The extended cleanup silence test used its imported `witness` before a local const of the same name, threw, left the image open and hung. Import renamed; 1/1 with 21 checks on a real image.
- The silenced-service test passes on a real temporary image.
- Rollback pair, verified to load with the tree of 12-20: events `19ba723e`, witness `11ae7659`.
- Why m17 recovered at 01:08 on 12-20 is not established.
