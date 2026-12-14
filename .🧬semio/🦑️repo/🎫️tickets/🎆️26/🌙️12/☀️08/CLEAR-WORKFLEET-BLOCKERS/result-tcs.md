# TCS: TypeScript typecheck sweep (2026-12-13)

## Counts (repo typecheck --all-errors --local)
| Module | Before | After |
| --- | --- | --- |
| process (`🧰️framework/🔨️modules/🏃️process`) | 157 (output flagged truncated) | 24 measured at 19:08; 4 further fixes after that measurement are unverified (tooling went down, see Not done) |
| repo product (`🧰️framework/🛍️products/🦑️repo`) | not measurable: whole-product typecheck ran 2 h (MCP, exit 2) and a second run on `🔨️modules` ran 52 min without finishing (killed by me) | one known error fixed (`📸️snapshot` `due` row type); module not re-measured |

## Causes and fixes
1. Drift, `startMs` became required on `HostGrantV1` and `HostWaiterV1` (about 62 errors in 16 host-capacity test files): added `startMs:1` to the fixtures (the value the already migrated fixtures use).
2. Drift, JSON fixtures widen literal unions to `string` (about 40 `toBe`/`toEqual` errors in about 30 files): the actual value is compared as `unknown`.
3. Drift, other test side: consent-stall `refused` narrowed to `null`; `ancestors` missing the `otherRunning`/`waitedMilliseconds` facts (neutral values, same behaviour as before); persistent-holder `headMegabytes` optional; starvation `concat` typing; `HostProbeV1` import path; `CargoLockDiagnosticV1.signal`; warden `unadmittedWardenRootsV1` waiting arg; wasm manifest `version:1 as const`; descriptors / retirement-file port stubs; replace `row.alive`; incremental-growth `refused!`; tool-environment `supplied` param; preload `expect.getState`; vitest alias fixture (`@ts-expect-error`).
4. Product bugs fixed:
   - `🖱️ui/🎬️scene/🛤️lanes/🟦️.ts` did not re-export `sceneOverlayLaneWire` (broke `📦️packages/🟦️typescript`).
   - `🛡️warden/⌨️main/🟦️.ts` passed `lightDoors` but the loop option is `doors` (the warden ran without light doors).
   - `📸️snapshot/🟦️.ts` `due` row type lacked `name`.
   - `🕸️wasm-build/📋️manifest/🟦️.ts` implicit any.
5. Test-first tests with a schema or caller that requires them, implemented:
   - consent-stall: schema `OwnedDefaultCase` added (the fixture `ownedDefaults` and the test already used it).
   - admission broker: `processHolderV1`, `holder` option, `holderCheckMilliseconds` revocation with the existing `gone` message (schema Bounds and Messages already declared them); holder test 2/0.
   - native image consumers (committed `🧷️consumers.test.ts` + corpus + POSIX oracle): `nativeImageConsumersV1`, `nativeImageMountedV1`, `requireNativeImageUnlinkedV1` / `nativeImageLinkedV1` now cover link, generation, pointer, consumer; the old contract test (`Live link`) still passes 8/0, consumers 2/0.
6. graph `look-job` test (coordinator request): the call `withTakeLookScopeV1(...,signal,{reask:true})` was introduced with `runClosureTakeV1`'s `reask` option (`🧭️script-inputs/🟨️.mjs` docs and `.d.mts`, covered by the `🔁️answer-validity` test), wired in `📦️project-nodes/🟨️.mjs`; the product is right, the test string was stale. Test retargeted, 4/0.

## Decisions needed (test-first, no schema or caller requires them; left red on purpose, nothing deleted or hidden)
- `host-capacity/🧪️tests/🪁️backfill-horizon/🟦️.ts` (about 17 errors): needs `policy.wait.backfill` rule object, `durationMilliseconds` on request/estimate, `backfilled` text and the `🪂️horizon` module wired into the evaluator. The shipped design is the flat `backfillMarginBasisPoints` family (`🪂️backfill` test). Wanted?
- `storage/🧪️tests/🚚️journal-relocation/🟦️.ts` (2 errors): relative journal directories, `encodeNativeStorageJournalLineV1` / `parseNativeStorageJournalLineV1`, `root` in projection. Wanted?
- `storage/🍎️image/♻️reclaim/🧪️tests/strict-detach.ts` (1 error, untracked): `strictNonforced` (never force detach). Wanted?
- `job-slots/🧪️tests/🛰️alone-fleet/🟦️.ts` (2 errors): `waitsFor:"grant"` / `fleet-grant` and a `requeued` text. Wanted?
- `host-capacity/🧪️tests/🪢️in-place-growth/partial.test.ts` (untracked, fails at runtime 3/1, python and rust oracles exist): partial in-place growth admit not implemented. Wanted?
- `host-capacity/🧪️tests/🪢️ancestors/🧬️schema/🔣️.json` (untracked) requires `independentSupplement`, not in fixture or product; test calls with neutral facts.

## Verified by
- `repo test-file` green: consent-stall 20/0, look-job 4/0, admission holder 2/0, native image consumers 2/0 and contract 8/0, ancestors, persistent-holder, starvation, followup, agents.test, upgrade.test, grow.test, growth-loan, mutual, blockers, unit-peak, wait-eta, pressure-charge, upgrade-grow, unfittable, reclaim, boot-anchor, warden match, capacity units (23 files).
- Red, not from my edits: `👥️agents/🟦️.ts` and `🌱️grow/🟦️.ts` (contract `testing/oracle` breach: unknown no-oracle decision tag for the `.feature` file; the `.test.ts` twins pass), `👥️upgrade-agents` (feature runner, 1 failed 4 errored, not diagnosed), in-place-growth partial (above).

## Not done
- At 19:17 every `repo test-file` and `repo typecheck` died with exit 75: another lane's in-progress edit (`⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts` lacks `requireNxAuthorizerEntrySitesDeclaredV1`, imported by its new `🚪️entry-closure` test) makes the promotion fail and the sealed snapshot then fails with `SEMIO_INSTALLED_DRIFT`. So not run after that: batch of 28 casted test files (typed-refusals, progress, wasm manifest/admission/source-boundary, descriptors, retirement-file, replace, incremental-growth, tool environment, commit-guard, machine-state, disk, light-lane, eta, growth-worker, drain, generation, scheduler proof, beyond-host, retirement-identity, source-file-ceiling, history, inputs, capture, fingerprint), and the last four edits (units test import, `readonly string[]` in contract, consumers cast, backfill-horizon startMs). These edits are cast-only or import-only.
- Process typecheck not re-run after the last edits; scene re-export seen by no typecheck yet.
- Repo product typecheck never completed; needs a narrower slice (per library folder) once tools are up.
