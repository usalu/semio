ready to land: TC1m (was TC1l; queue head, solo, HOLD-PV2 removed, precheck prints `TC1m OK`)

## What changed in the stage (TC1l -> TC1m)
- The first complete stage-restricted tsc over the chain found 3 errors, all in `remote-operation/🧪️tests/cad-budget.test.ts` (live bytes, which TC1l had dropped): `options.stages` possibly undefined (57,219), `onSpawn`/`onEnd` possibly undefined (61,108 and 61,174). TC1l's "live type errors fixed" claim was therefore false, and the land gate would have refused it again.
- Fix: the file is back in the stage (base = current live bytes). `watch` now reads `const first=options.stages?.[0];if(first)budget=first.budgetMilliseconds`, and the test calls `begun.onSpawn?.(…)` and `await begun.onEnd?.(…)`. It is type-safe and does not throw when `stages` is absent, so it avoids the flake that made TC1k's strict version red. `expect(budget)` still fails if the hook never runs.
- `stage.json` id is TC1m with 32 bases. Queue and `solo.txt` are renamed. Every `after` naming TC1l is rewritten (U6e, LR1b, H445A0o, FR1e, A2f). `HOLD-PV2` is removed, in one atomic write.

## Proof (`repo stage chain` through boot overlay `boot-PV2` holding ST1; nice 15 via proof-slot.sh; transpiler cache off)
- Chain: 7 stages in flight or ahead plus TC1m, 368 files differ from live, 9 merged three-way, 0 forced. Chain passed in 386 s (first, TC1l) and refreshed with TC1m. The overlay is `st-TC1b-4ce6fc`.
- Typecheck (27 stage `.ts` files): `typecheck: passed, 44 files (17 importers), 0 declaration drifts, 301 s`. The TC1l version failed with the 3 cad-budget errors above. So tsc is complete and green for the first time.
- Tests (direct bun, `--timeout 120000`, pinned python 3.14.4), 25 stage test files plus a format-stamps test: 20 green. `cad-budget` is green in 3 of 3 runs. The red files were all run on plain live too:

| test file | overlay | plain live |
|---|---|---|
| build-producer (3 fails) | red | red, same 3 |
| birth hub.test (1) | red | red |
| available broker (3) | red | red (3 + 1 more) |
| typecheck tests: declaration scanner, DRIFT LAW, one real run (120 s timeout) | red | red, same 3 |
| format-stamps (1: exitIfStaleImplementationV1 wiring) | red | red |
| playground-engines (git ls-files) | red | green on live |

  - These reds are live reds and not caused by the stage.
  - Playground-engines is an overlay artifact: "not a git repository". The land runs it on live after the apply.
  - DRIFT LAW and scanner: live has 48 drift rows, the overlay 45. The 3 rows that TC1l removes are `sliceProgressTextKeyV1` and `sliceQuietSinceV1` in `service/host`, and `renderEditRestartV1` arity in `format-stamps`. The remaining 45 are in `slice-pool/reap` (`listProcessesV1` arity), `coordinates`, `generations/messages` and `generations/assembly` (`assembleGenerationStreamV1`). Those `.d.mts` and `.mjs` files are byte-identical to live and no TC1l file touches them. This is a live red for another lane to fix. TC1l adds no drift row.
  - `requirePinnedImplementationFactsV1` is declared, and no observation drift row remains.
- Suite-law and capacity-skipped tests of the TC1k land: scheduler submission, units/command plan, settled and step-progress are all green on the overlay (they were NOT RUN for capacity then). Broker and the overlay-worker transport are live reds. TC1l adds none.

## Cleanup
- Overlays `boot-PV2` and `st-TC1b-4ce6fc` deleted. No live file edited. Plain-live test runs were read-only runs from the checkout. Scratch is in `/Users/ueli/semio-wave-sp/1205/PV2`.
