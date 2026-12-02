# Panels P2 and docs D12 on hub 9e42ffcc (status: fixes written, NOT rerun)

The coordinator stopped all browser runs for the hub rebuild. Tag p1 (port 9561) sat 3800 s in the capacity queue and was then SIGTERMed. Rerun `V=p1 PAIRS="panels:9561 docs:9562" ./run-actions.sh` once the new hub is published.

## Panels P2 (and the P3-P10 cascade): harness
- Manifests (`✏️s/🔌️plugins/🏭️process/🧩️extensions/*/🧩️component/🔣️.json`, topicContributions payload) still list 7 metal, 7 concrete, 5 robotic machines, which is exactly the scenario's EXT list (19). The product has no rename or removal.
- Report P2 labels end at `6-Axis Robotic Mill`. The Workshop tree is virtualised, so the last four robotic rows were not in the DOM. The cascade came from the same cause: P3 `expand ROBOTIC` timed out, the Waterjet row was never reached, P4 to P10 followed.
- Fix, `actions-preload.js`: new `h.scroller()`, `h.allLabels()` (scrolls through the tree and collects every label) and `h.seek(label)` (scrolls until the row is in the DOM).
- Fix, `gen-actions-panels.py`: P2 expands each section via `seek` and asserts on `allLabels()`. P3 finds the row or section with `seek`. P9 asserts `Waterjet` through `allLabels()`. ROW() uses `seek`. `__installed()` resets the scroll to the top so the installed list is read from the top.
- Open risk: P4 and P10 read the Catalogue via `document.body.innerText`, which is also virtualised. If `Chop Saw — Chop` is missing after the rerun, switch those two steps to `allLabels()`.

## Docs D12: product suspicion plus harness fix
- Picker shows `Demo` while the forest document is active (D5, D9, previous runs h1315, hx4d, l4, m0500 too), so D12 re-selecting `Demo` is a no-op in the controlled Radix Select. The failure is not new with this hub.
- Cause found: the navbar lists only manifest examples (Demo, Concrete Forest; no label for plate). The action form (`Set Active Example…`) offers demo/plate/concrete-forest. After a form pick the shell does not move the navbar picker: `input-funnel/🟦️.ts:243-258` only sets `SET_ACTIVE_EXAMPLE_ID` when `focused` and the example is not older than the remembered `inputSeq`, and the `panel-hosting/🔶️brand/🟦️.tsx:56` effect resets ids that are not navbar options. Not confirmed at runtime and not changed (shell code, hub rebuild running). Follow-up: drive D6/D8 and read the picker after the rerun.
- Harness fix, `gen-actions-docs.py` D10-D15: navbar pick `Concrete Forest` (differs from the shown `Demo`, so it fires) with picker and forest asserts, then navbar pick `Demo` with the timber asserts. D16 onward unchanged.

## Results
No run completed. Previous report (m0500): panels 13 steps, failures P2 to P10 (harness as above); docs D12 only.

## Navbar picker defect (stale `Demo` after an action-form load): static root-cause work
- Navbar and form both pass through the one funnel `input-funnel/🟦️.ts:243-258`, which sets `SET_ACTIVE_EXAMPLE_ID` after an applied `setActiveExample`. Static reading cannot show which guard (`active`, plugin handle identity, `previous.inputSeq`, `focused`) swallows the form route, so the runtime cause is NOT confirmed.
- Confirmed static defect: the funnel dispatched the requested id raw. The navbar offers only manifest examples (Demo, Concrete Forest); the form also offers `plate`. A value the picker does not offer renders blank, and `panel-hosting/🔶️brand/🟦️.tsx:56` only repairs it when the options change.
- Fix: `offeredVisibleExampleIdV1` in `🛠️ShellHelpers/🔩️plumbing/🔀️example-switching/🟦️.ts`, applied in the funnel (`input-funnel/🟦️.ts:257`): an offered example shows itself, any other shows No example.
- Law: `🧪️tests/🔒️shell-option-locks/📚️example-offers-and-switching/🟦️.ts`, first test (offered ids, plate to empty, navbar and action-form route with the same selection input). Red before is structural (the export did not exist). The gated red run was cancelled after 590 s waiting for capacity, so there is no recorded red run. Green run: `🗑️generated/p1-law-green.txt`.
- Docs scenario keeps the original path as assertions: D5b (plate via form, picker shows No example) and D9b (forest via form, picker shows Concrete Forest). If D9b still fails on the rerun, the swallowing guard is in the funnel or in `focused`, and needs a runtime probe.

- Law result: green via the aggregator `🧪️tests/🔒️shell-option-locks/🟦️.ts` (vitest, 1 passed, `🗑️generated/p1-law-green2.txt`). Running the child file alone declares tests but runs none, so always run the aggregator.

## Results on hub 9a1955d1a3f6 (acceptance n0810)
- Panels: 13/13 passed (`🗑️generated/n0810-panels-report.json`), P2-P10 green with the `seek`/`allLabels` helpers; P4/P10 needed no change.
- Docs: only D5b and D9b fail (`ASSERT picker Demo`), as expected: this hub has no picker fix.

## Navbar picker root cause (confirmed statically, supersedes the funnel hypothesis)
- The action-pane form executes commands through `command-bar/🔸️command/🟦️.tsx` `onCommand`, which calls `dispatchDirectBrowserActorCommand` or `plugin.handleCommand` directly. It never enters the input funnel (`input-funnel/🟦️.ts:243-258`), the only place that records the active example and sets `SET_ACTIVE_EXAMPLE_ID`. The navbar route uses `onAction`, so it works.
- Fix (one path for every route): `onCommand` now sends `setActiveExample` through `onActionStable` (the funnel) with its command address (`🔸️command/🟦️.tsx`, before `dispatchViewState`; `onActionStable` added to the callback deps). The funnel dispatches the command and records the example (plus `offeredVisibleExampleIdV1` for non-offered examples such as plate, which show No example).
- Verified: aggregator vitest green (law for the offered-id mapping). NOT verified: typecheck of the `.tsx` change and the browser result; D5b/D9b are the acceptance for it on the next hub.
- The viewer-config `active_example_id` note concerns the procedural plugin (Rust). The process editor keeps its example in shell state, so no Rust change was made here.

## Fix verified (run p2, docs, live shell via the dev server on 6022)
- `repo typecheck` on the touched files: passed.
- Docs `V=p2`: passed, 25+ steps, 0 failures including D5b (plate via form shows No example), D9b (forest via form shows Concrete Forest), D12 and D15 (navbar Concrete Forest then Demo). `🗑️generated/p2-docs-report.json`.
- Component-level law added to the aggregator `shell-option-locks`: `commandRoutesThroughInputFunnelV1` (pure routing predicate used by `onCommand` in `🔸️command/🟦️.tsx`) plus a source assertion that the command bar sends it through `onActionStable`. Aggregator vitest green (`🗑️generated/p2-law.txt`).
