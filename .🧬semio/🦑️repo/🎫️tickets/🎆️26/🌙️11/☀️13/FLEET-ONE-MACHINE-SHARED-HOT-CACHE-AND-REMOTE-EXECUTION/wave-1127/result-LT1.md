# LT1 result: live tsc errors (59 from TG7, plus 2 scheduler test errors from RL1)

Method: live `tsc` over the 31 files of TG7 (tsconfig of the repo product, `T/🗑️generated/LT1/tsconfig.json`, 59 errors reproduced), then an overlay checker (`🧰️scripts/LT1/overlay-tsc.mjs`, TypeScript compiler API with stage trees read instead of live files) with TC1p+TC1q (queue head) overlaid.

## Result: 48 of the 59 are already fixed by queued TC1p/TC1q (TC6 "every live type error fixed")
With TC1p+TC1q overlaid only 11 of the 59 remain. Nothing to do for these 48 (all test-file typings in birth, hub, lazy, wgpu, cad-budget, schedulers, resident, typecheck, tool-setup, cargo graph/unit-cache, playground-engines, binding, parallelism, broker, reservation-shrink incl. the sliceQuietSinceV1 import). They stay red in live until TC1p lands.

## The remaining 11
| error | cause | fix | stage |
|---|---|---|---|
| death-note 78 TS2352 (cast string[][] to tuple list) | schema const is `string[][]`, cast was the only bridge | no cast: `policy.reasonKinds.find(row=>new RegExp(row[0],"u").test(reason))?.[1]` | LT1a |
| completion/reading 46, 59, 68 (implicit any[] `items`) | untyped accumulator | `type Item` from the types of the called functions (`ReturnType`/`Parameters`/`Awaited`), `items:Item[]` | LT1a |
| warden 211 TS2322 (`kind` "postLink" not in "library"/"final") | admission ceiling gained `postLink`, warden type and texts did not | `kind:CompileBudgetKindV1`; schema `Ceiling.kind` enum + en/de `ceilingKinds.postLink` (otherwise the text table index fails); based on CM2h tree | LT1b, after CM2h,TC1p |
| host-capacity tests/progress 38 TS2741 (`startMs` missing) | `HostGrantV1.startMs` is required | holder gets `startMs:1` (like the other tests); based on TC1p tree | LT1b |
| test-file 212 TS2552 (`TestFileCargoSelectionV1` unknown) | live edit at 07:17 (`testFileCargoOrIncludedV1`) forgot the type import | import `type TestFileCargoSelectionV1`; base = live (no queued stage contains that edit; the queued test-file stages FX9d, FV1a2, FV2a3, FV2b3, FQ2b, SK1a, SK1c carry older bases) | LT1c |
| manifest app-definition 7 TS2724 (`WindowEngagementUtilityRequest`) | gitignored generated `🤖️generated/🪪️manifest/🟦️.ts` was stale (Nov 27); the Rust schema rows already define the type | regenerated in live with `🧰️scripts/LT1/render-manifest.py` = `render_typescript` re-implemented (verified: against the old file the only differences are the new type, the changed `WindowEngagement` row and the header); no stage possible (ignored file). The Rust test `exports_typescript_bindings` compares against this file | live write |
| remote scheduler test (RL1 report) 83, 161 TS2769 | `readActionResult` is `Uint8Array|undefined` vs expected `...|null`; sqlite `.values()` rows are binding unions | `??undefined`; `Number(index)` | LT1d |

Excluded as instructed: RL1b server 52 (`failurePhase`, 2 errors), cargo preparation 99 (1 error); AW1c bless test not in the list.

## Proof
- Overlay tsc (TC1p, TC1q, H445A0j, CM2g, CM2h, LT1a-c): none of the 8 fixed errors remain; the remaining errors in the 31 files are only the RL1 ones plus warden noise from CM2g/CM2h predecessors not overlaid (missing `📒️ledger`, an `agent|background|land` arg at 498, both from the partial chain, not live).
- Scheduler test file with RL1b+LT1d overlaid: 0 errors in the file.
- Tests (repo stage test, proof slot): death-note 12 pass 0 fail; completion tests (4 files) 6 pass 0 fail (stage LT1a).
- Precheck (`conflicts.py` 400): LT1a, LT1b, LT1c, LT1d OK.
- NOT run: progress test and warden tests of LT1b (need the TC1p / CM2g,h chains in the overlay; `repo stage` overlays live plus one stage), test-file tests for LT1c, LT1d scheduler test not run (cold overlay build over 700 s, stopped).

## Counts
fixed by queued TC1p/TC1q: 48; fixed by LT1 stages: 7 (death-note 1, completion 3, warden 1, progress 1, test-file 1) plus manifest 1 live regeneration; RL1-owned left: 3; scheduler test errors added: 2 (LT1d).

## Notes
- The test-file feature is a live edit still being worked on by a peer (texts json changed 07:35); LT1c only adds the missing import.
- Follow-up: the manifest generation is stale in every checkout that did not run `repo run @semio-tech/framework:generate`; a cheap staleness gate against `render_typescript` would catch it.
