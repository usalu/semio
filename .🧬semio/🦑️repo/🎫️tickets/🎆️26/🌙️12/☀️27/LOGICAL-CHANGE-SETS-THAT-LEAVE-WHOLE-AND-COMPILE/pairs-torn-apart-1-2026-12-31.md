# 🪢️ Torn pairs of g1-m11, g1-m17, g1-m20 (31 December 2026)

## Result

One landing carries the driver stages and the local site; it has no green joint run yet (see "Runs"). Sums are `stage-sum.py` sums at 15:35; reach `clean`, graph version not moved.

| Stage (`~/.local/share/semio/…`) | Sum (first 16) | Files | After | Cures |
|---|---|---|---|---|
| `pairs-driver-and-local-site-stage` | `157b66686d4dc059` | 104 | `a-snapshot-lends-its-stage-and-names-its-claims-stage` | g1-m11 and g1-m20: driver stages and local site; g1-m22 compiler runway, g1-m08 dependency root, g1-m06 describe rows, g1-m17 lock topology check |
| `pairs-tree-visit-stage` | `a355c7ebe2959c2f` | 10 | snapshot stage | g1-m02: folded tree visit (both observe functions stay exported) |
| `pairs-tree-visit-after-local-site-stage` | `8cbf9090f1ba0b2e` | 10 | combined stage | the same on top of the combined checkout text |
| `pairs-witness-and-wasm-opt-stage` | `64be4d6a788fc548` | 2 | none | g1-m17: recovered-witness test, bounded wasm-opt arguments |

Superseded and renamed to `…-REPLACED-by-pairs-driver-and-local-site`, not to be landed: `pairs-driver-stages-stage`, `pairs-local-site-stage`, `pairs-driver-stages-2-stage`. Both the combined and a tree-visit stage change `📸️checkout-snapshot/🟦️.ts`: after the combined one take only the `-after-local-site-` variant.

## Texts of g1-m17 and g1-m06 from `own-texts-secured`

| Machine | Text | Verdict |
|---|---|---|
| m17 | `🔒️lock-settle/🟦️.ts` `d962bb78` | joined (`validateSnapshotCargoTopologyV1`) |
| m17 | `prototype-completion.test.ts` `211055ac` | contained: the same change as g1-m20's, whose line also rethrows |
| m17 | `describe-source.test.ts` `645f5375`, `🔣️describe-source.json` `6520ca15` | left out: needs `withDescribeEmitterPredecessorV1` and `🔣️describe-emitter.json`, in no copy |
| m17 | `stage-custody.test.ts` `3d5dd91f`, `stage-custody.json` `f4671840` | left out: the test runs the stage map without `room`, an older driver shape; in no copy, and g1-m20's test of the same map holds |
| m17 | `👓️reading/🟦️.ts` `cb60779f` | left out: its guard refuses a `release` completion without an expected emitter, and live's `♻️activation/📸️prepared/🟦️.ts` calls exactly that; no copy of that caller passes one |
| m06 | `describe-source.test.ts` `10c3f998` | joined |
| m06 | `🧩️component-pass/🟦️.ts` `fa474344` | left out: calls `compilerDiagnostics.unshown`, which `📣️diagnostic.ts` has in no copy |

g1-m11's and g1-m20's secured texts are contained; each line that differs is a superset of theirs (more imports, the extra argument of `body`, the extra fields of the scope).

## Seal cut: put aside

worker-readiness walked the imports on g1-m11 and g1-m20 (told, not measured here): the snapshot stage alone brings every missing name but one `import type`. The cut is renamed to `pairs-seal-cut-NOT-NEEDED-unless-sealing-refuses`; nothing of it is tested.

## What a landing of the full stage still replaces

Compared: `own-texts-secured/<machine>/` (in the folder today) against the set-aside copies. A text that was set aside earlier cannot lose more.

| Machine | In the folder today and not contained word for word | Already set aside, nothing more to lose |
|---|---|---|
| g1-m11 | `👓️reading` and component-source `🟦️.ts`: composed lines, superset (`✅️held` is contained) | checkout, local site |
| g1-m20 | `👓️reading` and component-source `🟦️.ts`: composed lines (`✅️held` is contained) | checkout, local site, driver stages `🟦️.ts` |
| g1-m17 | **`👓️reading` (`cb60779f`): 15 lines lost by a landing**; `describe-source` test and vectors, `stage-custody` test and vectors (left out, table above) | local site |
| g1-m06 | `🧩️component-pass` `🟦️.ts` (`fa474344`, left out) | checkout, local site, driver stages |

## Follow-ups asked at 16:04

- g1-m17's amendments (`m17-checkout-amendments-stage`): not laid anew. Read: no caller of its projection additions, removals or amendment functions on live outside the stage's own files and tests, and none in g1-m17's secured texts. The part "artifact inventory" of that stage is partly on live already (`stageRepositoryArtifactInventoryV1`, `🧾️inventory`).
- g1-m17's `👓️reading`: the question is a new row in `letters-to-send.md`.

## The stage proof type

No stage of mine carries `CheckoutStageProofV1` any more: nothing in the combined stage imports it, and live's `CheckoutSettlerV1` stays. The combined stage's `🔒️lock-settle/🟦️.ts` still carries g1-m11's owned-child settlement and g1-m17's topology check.

## Reds that are live's (told by worker-readiness, not measured here)

`📸️checkout-snapshot/🧪️tests/🟦️.ts`: "checkout topology converges" (file-becomes-directory, link-becomes-directory, quiet-wait-deletion). `🔒️lock-settle/🧪️tests`: 5 reds, the test fence refuses renaming and removing below `~/.l`. "Invalid taxonomy schema" (describe-source, distribution local-site, local-site tests) until `glb-chunks-have-their-own-emoji-2` lands.

## Files (one row per file and machine)

| Machine | File | Verdict | Stage | Conflicts | To run |
|---|---|---|---|---|---|
| m11 | `👓️local-site/🟦️.ts` | joins | local site | none | local-site tests, prepared-support |
| m17 | `👓️local-site/🟦️.ts` | OVERTAKEN (read), see question 1 | none | stub against live's implementation | none |
| m20 | `👓️local-site/🟦️.ts` | joins by hand | local site | 3, both additions kept, see question 2 | local-site tests |
| m11, m20 | `local-site.test.ts` | joins | local site | 1 line each: live's arguments with the message `required` | itself |
| m20 | `🧩️driver-stages/🟦️.ts` | joins | driver stages | none | driver tests |
| m20 | `describe-registry.test.ts` | joins | driver stages | 2, both additions kept | itself; red, see question 3 |
| m11, m20 | `📸️checkout-snapshot/🟦️.ts` | carried by the snapshot stages | local site | not mine | checkout tests |
| m11 | `📋️inventory/🦀️.rs` and its `🔣️.json` | contradicts, question 4 | none | 1 | none |
| m11 | `🔗️linkage/…/🔣️schema.json` | contradicts, question 5 | none | 6 textual, 1 real in the companion | none |
| m17 | `…/🧾️claim/🧪️tests/witness.test.ts` | joins | witness | both tests kept | itself |
| m17 | `🪶️wasm-opt/🧬️schema/🔣️.json` | joins | witness | none | wasm-opt tests |
| m17 | `🤝️release-handoff/🟦️.ts` | taken by another session | none | none | none |
| m17 | `📏️request/🟦️.ts` | contradicts, question 6 | none | none textual | none |
| m17 | `⚡️caching/📦️artifacts/🟦️.ts` | adds `stageRepositoryArtifactInventoryV1`; joins | not built | 1, check order only: keep live's | to build |
| m17 | `🛠️dev/🌱️birth/🟦️.ts` | one route `browser-pack-dwg`; live moved the function | not built | question 7 | none |
| m17 | `🎛️commands/🛠️dev/🟦️.ts` | textual join clean, one half in no copy | not built | question 7 | none |
| m20 | `🎛️commands/🛠️dev/🟦️.ts` | joins, companions not finished | not built | none in the file | to build |
| m20 | `📜️script.ts` | joins (m20 holds live's block inside its new condition) | not built | 1, take m20's | to build with the line above |
| m20 | `🎭️variants/📸️remodel/🧬️schema/🔣️.json` | OVERTAKEN | none | live has every key and more | none |
| m20 | remodel and nest `🌐️site/icon.svg`, `🌐️site/🔣️.json` | contradicts, question 8 | none | two new files each | none |

Files with no set-aside text (mostly `Cargo.lock`, m17 `📂️picked-file-opening/🟦️.ts`, `🌎️hub/Cargo.toml`) are only listed in the three `index.json`.

## Open questions for the authors

1. g1-m17, local site: your text refuses `browser-site` ("Native browser-site generation is unavailable", `pinned?:unknown`). Live implements it (`pinned?:PinnedLocalSiteSourceV1`). Should the refusal stand?
2. Local site: live's consumer body takes a 4th argument `cores`, g1-m20's a 4th argument `support`. Joined as `(cores, support?)`; on the factory path the factory members contribute no cores. Should they?
3. g1-m01: live's `describe-registry.test.ts` expects `opts.snapshotRelease`; it is in no copy of the driver (read: all unsent and set-aside texts).
4. g1-m11, inventory: live excludes replica staging names by the schema `REPLICA_STAGE` (names starting with `.`, only in `excluded`); your text excludes any name by the roster rule `replicaStaging`, also in the explicit path list and in the emit. Live's path list therefore still emits staging files.
5. g1-m11, linkage: live dropped the `.cjs` loader `"js"` from `transformSync`; your `commonJsLinkageExports` appends an ESM `export {}` to the transformed text and needs that loader. Your commonjs fixtures, test and the schema keys `named`, `invalid`, `missing` wait with it.
6. g1-m17, emitter request test: it expects mode `release` to be accepted; live's `PublishedPin` schema allows only `prototype`, and no copy changes the schema.
7. g1-m17, dev command: `./🌐️browser-pack/📦️dwg.ts` is imported and is in no copy and in no journal. Its route line in `🌱️birth` waits with it (live's place is now `🌱️birth/🌐️browser/🟦️.ts`).
8. g1-m20, variants: live and you each wrote `🌐️site/icon.svg` and `🌐️site/🔣️.json` for remodel and nest, with other titles and editors.

## Other machines, driver files (second pass)

| File | Machine | Verdict |
|---|---|---|
| `driver-stages/🟦️.ts` | m22 | joins cleanly, in stage 2 |
| `driver-stages/🟦️.ts` | m02, m08 | contradict each other: `additionalEntries` against `additionalSnapshotRoots` on `captureComponentRunSourceV1`; m02 also restructures `describeComponentsV1` (headroom yield) |
| `📏️core-bounds/🟦️.ts` | m02 | contradicts: a second design of streamed core bounds beside m20's |
| `🔏️retained/🟦️.ts` | m08 | joins cleanly, in stage 2 |
| `run-source.test.ts`, `🧪️tests/🟦️.ts` | m08 | belong to `additionalSnapshotRoots` |
| `describe-source.test.ts` | m02 / m06 | headroom yield / additive rows, m06 in stage 2 |

## Red joint run of 15:03 to 15:06 (driver stages, old sum)

| Test | Cause | Kind |
|---|---|---|
| `✅️held/…/🟦️.test.ts` | g1-m20's `✅️held/🟦️.ts` was not in the stage | (a) added |
| `📤️publication/…/plan.test.ts`, `publication.test.ts` | g1-m20's `📤️publication/🟦️.ts` not in the stage | (a) added |
| `factory-consumer.test.ts`, `retained-browser.test.ts` | g1-m20's `👓️reading/🟦️.ts` not in the stage | (a) added |
| `merge-policy-inventory.test.ts` | g1-m20's `📸️plan/🟦️.ts` not in the stage | (a) added |
| `describe-registry.test.ts` | question 3 | (c) |
| `describe-source.test.ts` | live's taxonomy refuses the gltf folder `🧩️omitted-glb` (duplicate emoji identity) | (b), live side queued |

The second half of that joint run adds: `stage-custody.test.ts` wanted g1-m20's one line in `🧩️component-pass/🟦️.ts` ((a), added); `run-source`, `fresh-site`, `🧪️tests/🟦️.ts` stop at the same taxonomy refusal.

## Since 16:23: g1-m17's reading joined, companion tests added

`👓️reading` of g1-m17 (`cb60779f`) is in the full stage. One line differs from its text: `withPreparedBrowserCompletionsV1` throws only when a given emitter has the wrong mode, not when none is given. Callers and fakes (read): `♻️activation/📥️installation` uses the first two body arguments only; the fake of `retained-reuse.test.ts` passes one and its consumer reads one; identities are built from the same items as the members, so "member required" cannot hit a caller that was served before. The row in `letters-to-send.md` says so too.

The full stage also lacked tests of g1-m11 and g1-m20 whose subjects it carries; 15 test files with their vectors are added. Held back because a program file they need is not in the stage: component-source `renderer-source.test.ts` and `🟦️.test.ts` (m11), `♻️component-product` test, prepared playground test, `capture-report.test.ts`, cargo `🏭️batch.test.ts` (m20).

## Still left out, line by line

| Text | Lines | Reason |
|---|---|---|
| m17 `describe-source.test.ts` | `import emitterCases from "./🔣️describe-emitter.json"` | that file is in no copy, so the whole test file cannot load |
| | `mode`/`rejected` expectation, `emitter` mocks for verify and reserve, `releaseEmitterPredecessor`, the two `expect(calls.includes(…))` | the driver they mock (`withDescribeEmitterPredecessorV1`, `releaseEmitterPredecessor`) is in no copy |
| | test "the held describe binds the verified attempt…" | extracts `withDescribeEmitterPredecessorV1`, in no copy |
| | test "the component driver selects its exact freshly published descriptor" | its code is in the stage's driver, its vectors `🔣️describe-emitter.json` are in no copy |
| m17 `🔣️describe-source.json` | row "live prototype" | **joined** (m06's test reads `mode`) |
| | the two rows with `predecessor` | need the predecessor code above |
| m17 `stage-custody.test.ts` | renamed test, `mapWith(store, leaseDirectory, withIssuedResourceOperationV1, withCompilerWorkspaceSharedWriteV1)`, `run({control,headroomBytes})`, the oracle loop | the driver's stage map also reads `room`, `completion` and `factory`, which this test does not supply |
| | `kept`/`keepProduct` lines of the completion test | part of the same replaced file; the kept test (m20) covers the same functions |
| m17 `stage-custody.json` | seven rows with `headroom` | belong to that test; its "complete" row expects `shared` where the kept test expects `issued` |
| m06 `🧩️component-pass` | the failure message with `compilerDiagnostics.unshown(…)` | `📣️diagnostic.ts` has no `unshown` in any copy |

## Expected red, inferred from reading, not run

g1-m11's line in `👓️reading` (`isPreparedSiteComponentCutV1` on every prepared source) is a name that no copy of any test supplies to the extracted functions. `completion-group` and `reusable-completion` (live) and `factory-consumer`, `prototype-completion`, `retained-browser` (in the stage) should therefore fail with "is not defined". If they do, it is kind (c): a question to g1-m11.

## Runs

Old stages: all red (causes above). The full stage over the snapshot stage is queued as `pairs-driver-stages-JOINT-CHECK-ONLY-stage`: `205cec63-1798730844018` (the 29 files) and `205cec63-1798730844642` (18 files: added tests and four live tests that load `👓️reading`). Not started at 16:28.

## Measured, read, inferred

Measured: stage sums, reach, merge conflict counts, import and export checks over the stage files (no export of live's text is gone), the logs named above. Read: every verdict "contradicts" and "OVERTAKEN". Inferred: unsent companion texts are those of 30 December; if a machine has edited such a file since, the arriving stage sets that newer text aside again. No type check was run; no test was run outside the light line.

## Not done

The stage for the m17 artifacts function and for the m20 dev command with `📜️script.ts` (companions: playground request `checkOnly`, preflight gate, site publish; four of them still clash). `tool-run-panel` of g1-m20 (`toolRunPanelActivitiesV1`) is outside this list. No ticket was opened or closed.
