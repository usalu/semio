ready to land: OV1b, WC1b, L2e, N9c (queue lines 1-4, N9c after L2e; precheck prints OK for all four and for their chained successors ST1, H476d, N9b, N9d). Stage folders: `/Users/ueli/semio-wave-sp/1205/RS49/{OV1b,WC1b,L2e}` and `/Users/ueli/semio-wave-sp/1203/N9/stage` (N9c, unchanged).

# RS49 (12/05): the four stages B023046 refused, restaged and proven on their chain

## Verdicts
| refused | cause | action |
|---|---|---|
| OV1 (stale) | live added `.nx` to `overlay.links` in the land `🔣️.json` (same line OV1 edits) | 3-way merge, hand resolved; `.nx` is also a declared mount, else OV1's own closure check refuses the live `.nx` link: **OV1b** |
| WC1 (red scheduler test) | **WC1 caused it, the test is hermetic.** The batch was green on live without WC1. A peer landed `🧪️tests/🔣️mixed-headroom.json` plus the `eligible` count in the scheduler decline line (02:33, after WC1 was staged). WC1's decline line dropped `, N eligible` and counts `compatible` with the pin left out; the fixture still said `1 compatible (pinned to worker-a)` | merged onto live's `placementIdleCountV1` gate (candidates still decide the decline, `eligible` kept), `compatible` is WC1's pin-free count, fixture summary updated to `2 workers, 2 compatible (pinned to worker-a), 1 with headroom, 0 eligible`: **WC1b** |
| L2d (red) | **not a missing export in another stage.** L2d's `👁️observation/🟨️.mjs` was staged on an older live and imported `fieldValueV1`; live replaced it by `sampleFieldV1` in `🧩️field`. With the stale base the cumulative run took L2d's bytes. The suite-law test (`declared library test birth …`) and the graph inference test (`root statically imports …`) failed only because the graph could not load (same SyntaxError). Also found: the observation roster test `semantic Source observation declaration roster …` is red on live (live exports `observedBoundedSourceTextV1`, the fixture roster lacks it) | 3-way merge of `🟨️.mjs` (live's `sampleFieldV1` kept), `owner-discovery/🟨️.mjs` import line hand merged (`createRoundTableV1` + live's `selectIgnoredOutputContractsV1`), roster fixture gets `observedBoundedSourceTextV1`: **L2e** |
| N9c (red) | **innocent.** Every named failure is the same `fieldValueV1` load error through the cumulative run; its facade-weaving, crate-tree, naming and render tests are green on the L2e chain | requeued unchanged (id N9c, same folder), `after L2e` |

## Queue (one atomic write, queue and train.log re-read first; no touched stage in flight)
- New lines 1-4: `OV1b`, `WC1b`, `L2e`, `N9c … L2e`.
- Afters rewritten: `ST1 → OV1b`, `H476d → LP1b,L2e`. `N9b` and `N9d` keep `N9c`.
- Successors: the stages that had been chained on the old trees (FO1c, FV2b, LB1, GI1f, TC1j, SR2h, H448a9) were already restaged or picked by other lanes while I proved; none of the queued stages holds a base equal to an old OV1/WC1/L2d tree any more. Precheck OK for SR2i, FO1d, ST1, H476d, N9b, N9d.
- Titles 185, 191, 65 characters.

## Proof (overlay chain `boot-RS49` -> `repo stage chain`, nice 15, transpiler cache off, direct bun `--timeout 120000`, pinned python 3.14.4)
- Chains: flight (the batch in flight at the time) + stage; final cumulative overlay `OV1b, WC1b, L2e, N9c` over the flight, 11 stages, 404 files differ from live, 10 merged three-way, 0 forced.
- `--flight` with the real log threw on GR2s1 (title over 200 characters, in flight at the time); I proved the first rounds with a copy of the log that leaves GR2s1 out (`/Users/ueli/semio-wave-sp/1205/RS49/flight.log`), the final rounds with the real log after that batch ended. GR2s1 was refused afterwards for exactly this.
- Cumulative overlay, tests: scheduler/placement/standing/checkout-test (12 files) 118 pass, 2 skip, 0 fail; observation (6 files, incl. exhaustive-hold, round-release, roster) 87/0; inference + script-inputs + admission-memo 26/0; crate-tree + facade-weaving + naming + render 145/0; suites 11 pass 1 fail; owner-discovery 14 pass 2 fail; overlay small files (closure, overlay-update, rust-root, nx-installation, slots, refresh) 25/0; land main 75 pass 1 fail.
- Reds that are not ours, each reproduced without the stage:
  - suites: `every test file of the build library belongs to exactly one suite`: `🧭️implementation-drift/🧪️tests/🟦️.ts` landed on live at 12:31 without a suite row (live red).
  - owner-discovery: the two `body-edits` tests (live red, same as RS29 recorded).
  - land main: `a type error in the overlay refuses the landing with the real compiler` hit its 180 s timeout waiting for a 4 GB compiler reservation (capacity lines in the log); it passed in the earlier rounds. A concurrent-reader test missed `reads > 50` once (49) and passes alone.
- The refusal's own tests: `declared library test birth carries a genuine native build caller grant …` passes, `root statically imports exactly the rostered components` passes (inference 26/0), scheduler `idle answer the build door asks for …` passes (scheduler tests file all green), facade-weaving green.
- Stage-restricted tsc (`landTypecheckV1` on the overlay): OV1b 3 files, 0 errors in them (one error in the in-flight FS1b file `💽️volume/🧪️tests`, an importer); WC1b 5 files passed (27 files, 22 importers) on the cumulative overlay after the last rebase, through `proof-slot.sh` (14:35 rule; earlier rounds ran before it existed); L2e's 3 test files passed; N9c 7 files passed (43 files, 36 importers). The compiler timed out (600 s) twice on the whole L2e set because `🟨️.d.mts` has about 700 importers; the test files are the part that resolves the imports.
- Note: the earlier rounds also stacked the batch B040812 (GR1s1, TY1e, FR1d, H481e, U6) in flight; it was refused at 08:37 and the final rounds use the batch that is in flight now.

## For others
- GI1g (RS51, held) still conflicts on `🪟️overlay/🟦️.ts` and flow and is based on neither OV1 nor OV1b; LB1b chain-conflicts on it. OV1b merged the live overlay builder (`visit`, `synced`) and adds `skip` as the fifth parameter of `landUpdateTreeV1`; whoever restages GI1g must merge there. FS1b (in flight) edits the same builder docstring and `clone`/`update` lines, so OV1b leaves that docstring alone.
- H448a9 (RS38, no longer queued) added `🧪️tests` to `overlay.links`; with OV1's closure check that link must also be in `overlay.mounts`.
- Overlays deleted at the end; the stage folders stay.
