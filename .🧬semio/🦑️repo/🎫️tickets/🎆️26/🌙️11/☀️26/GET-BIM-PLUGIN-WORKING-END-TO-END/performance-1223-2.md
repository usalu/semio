# ⚡️ BIM speed, second round (2026-12-23)

## State in one line
No target is shown to be met: every change of this round is uncompiled, and no new timing was measured. The numbers below are the earlier measurements.

## Targets and measurements

| What | Target | Before (measured) | After (measured) | Source and load of "before" |
| --- | --- | --- | --- | --- |
| First open of Family House, usable plan | < 3 s | 28 to 46 s (component 1223c) | not measured | `browser-findings-1223.md` |
| First open, complete | < 10 s | same; 38.5 s of it inference, about 32 s inside `BlockingTurns` | not measured | same |
| Tool key visible | < 100 ms | 219 ms median after the tree-state fix, load 11 to 14 (366 before it); production React 161 to 168 ms, load 13 to 16 | not measured for this round | `browser-findings-1223.md`, "First gain", "Renders per tool key" |
| Ordinary edit on the house | < 200 ms | "Add Material" 528 to 579 ms visible, load 8 to 10 | not measured | same, "Turns" |

All "before" numbers are from a development build (`opt-level "s"`, debug assertions) unless said otherwise. A production React build alone takes about 70 to 100 ms off a tool key (measured, same source).

## Changes in live, none compiled or run

| Patch in this folder | What it removes | In 1223e |
| --- | --- | --- |
| `inference-rehash-1223` | hashing again every computed node on each background slice | yes |
| `edit-hash-1223` | rehashing all checked nodes after every edit | yes |
| `pending-kept-1223` | a recorded change lost by abandoned runs | yes |
| `view-copy-1223` | per-field protocol turns of every view-state copy; 3^depth quoting of options and boxes | yes |
| `regions-turns-1223-live-corrected` | one-element retirement turns of region scratch vectors | yes |
| `per-edit-topology-1223` | building both interaction topologies on every edit with nothing selected | yes |
| `ifc-import-staged-1223` | quadratic insertion of unsorted ids on IFC import; first version dropped openings, fixed, law added | yes (with the coordinator's correction) |
| `outliner-zones-deferred-1223` | the outliner pulling all quantities and solids before the first picture (1.2 s of the profile) | next build |

Review of the last five for lost data: no fault after the two fixes (openings, one test caller).

Shell (TypeScript, live, not run): the footer no longer re-renders on a tool key or a history change (stable panel tab builder, stable peer list, memoised `Footer`). Law `🧪️tests/🎞️window-frame-render-isolation`, written after the change, so not yet shown to fail without it. Expected, not measured: 1 footer render instead of 6 over the law's six steps. Navbar and open panels still re-render. No redundant dispatch was found.

Test files to run in one batch, under `…/📺️renderer/🧑‍🎨engine/`: `🧪️tests/🎞️window-frame-render-isolation/🟦️.tsx`, `🧪️tests/🎛️app-navbar/🟦️.tsx`, `🧱️elements/🛠️ShellHelpers/⏪️time-travel/🧪️tests/🕰️history-body/🟦️.tsx`; under `🧰️framework/🔨️modules/🖱️ui/`: `🧱️elements/📐️Layout/🧪️tests/🧩️component/🟦️.tsx`, `🧱️elements/🎛️ToggleGroup/🧪️tests/🧩️component/🟦️.tsx`, `🎨️styling/🧪️tests/🧩️suite/📐️geometry/🟦️.ts`; plus a TypeScript typecheck.

## Double derivation
By reading `~/.frz/bim-1223e`: status line, chrome, renders and the background job derive nothing twice on opening, and windows come before panels and checks. Not proven by a run. `lend_handle` uses a throwaway session if the registry is busy or closed; not expected on single-threaded wasm.

## Why the targets are not yet shown, and what measurements already say
- Tool key: with the guest's own command at about 72 ms and the dev React render at about 100 ms, 100 ms is not reachable in the development build. In a production build the measured 161 to 168 ms still exceeds it; the remaining cost is the command decode and view copy (`view-copy` not yet measured) and renders.
- Edit: decode was about 109 of 588 ms of "Add Material", retiring 50, publishing 50 (earlier CPU samples). Fixing the decoder alone cannot reach 200 ms.
- First open: the split of 32 s in `BlockingTurns` between calculation and accounting is what `region_turns_benchmark` will show. Not run: no compile slot (memory).

## Open
1. Compile and run: all patches above. Benchmark, one command from the repository root, `-j1`: `bash "<ticket>/regions-turns-1223-benchmark.sh"`. Then the decision table of `regions-turns-1223.md`, and a turn-count law for the retirement chunk (needs the measured numbers).
2. Browser measurements of the four targets on 1223e.
3. Status percentage moves only when the job ends: `ArtifactCommandWorkStep::Progress` carries no UI scope (framework retained command).
4. Models with design options still pull all quantities before the first picture (`OptionScope` in the plan, section and 3D demands).
5. Command decode: fused actions in the record receiving machine (design in `edit-turns-1223.md`); a second unstepped decoder is not acceptable.
6. One `ViewModel` copy per surface; removing them needs a split into a shared body and per-surface fields.
7. Large models, still linear per edit: snapshot compare, `touched_between`, previous-snapshot clone (needs shared pages in `RetainedOrderedMap`), topology with a selection, `chrome::facts`, hidden count.
8. Live `play-app/🦀️.rs` did not compile at 19:46 (older signatures after the 14:43 reset); reported to the sessions restoring it.

## Third step: patches only, not in live, not compiled
| Patch | What | Applies to |
| --- | --- | --- |
| `decode-fused-1223.patch` | fused actions in the record receiving machine (open point 5); the stepped machine stays the only decoder. Action counts in `decode-fused-1223.md` are estimates. Laws are in the patch; apply the test files alone first: corpus and cancel laws should pass, both count laws fail. No new law for byte-level hostile cases (handled by the Pack parser, untouched) or for the tight-work fallback | live and 1223e (dry run) |
| `option-scope-deferred-1223.patch` | design options no longer pull all quantities before the first picture (open point 4) | live (dry run) |
| `option-scope-deferred-1223-frz.patch` | same | 1223e (dry run) |

A second agent looked for lost data and compile errors by reading: one fault in the option-scope test fixture (a wall the house does not have), fixed.
Open point 7: `large-model-edit-1223.md`. Estimate from reading, not measured: 0.4 to 1 s per edit at 50,000 elements against 200 ms; shared pages would remove about half.
The footer law has still not been run, so it is not shown to fail without the change. Targets have to be measured with production React and the component as users get it; a development build cannot show the 100 ms.

## Fourth step: patches and measuring script, not in live, not compiled
| File | What |
| --- | --- |
| `scene-lane-arm-1223.patch` | arming a tool replaces the moved 3D scene lanes only (law counts lanes encoded) |
| `one-plan-1223.patch` | one inference plan per unfinished run for driver, demand and live |
| `probe-no-clone-1223.patch`, `-frz.patch` | no model copy on area-tool clicks and annotation commits (pointer moves never cloned) |
| `browser-acceptance/targets.ts` + `targets-README.md` | measures the four targets on a production React build; only its statistics test has run |

No. 11 (`storey_of_row`) needs no patch: restored in live.

Apply order that a second agent applied without rejects (before the helper move in the probe patch; its dry run was repeated afterwards):
- live: `decode-fused`, `one-plan`, `option-scope-deferred`, `probe-no-clone`, `scene-lane-arm` (`outliner-zones-deferred` is already in live)
- 1223e: `decode-fused`, `outliner-zones-deferred`, `one-plan`, `probe-no-clone-1223-frz`, `scene-lane-arm`, `option-scope-deferred-1223-frz`

Its one finding, a crate size breach (coordination unit tests, 407 bytes over), is fixed by moving `refused_beside` to the gesture session.
Test units already over the 262,144 byte limit before these patches, so new tests in them cannot run: `bim-model-v1` (holds the scene-lane law `moved_pose`), `dispatch-context` (area probe law), `bim`, `gestures-tests`; on 1223e also `incremental-tests`. Splitting them is open.

## Fifth step
- Test crates over the source limits: confirmed with the build's own reader and split in `~/.frz/tests1223` (`split-tests-1223.patch`, `.md`, `-names.md`; rows in `registry-rows-1223.md`). 2479 test functions before and after. Not compiled; live code unchanged.
- Measuring script, outside check: as first written only the material edit reliably timed what an author sees, and dropped samples could flatter the median. Both fixed in `browser-acceptance/targets.ts`; numbers from the earlier version are not comparable. Still not run against a server. Open there: whether the result chip is visible at first open, whether the plan holds still for 1.5 s, and HTML/SVG overlays are not read. The 3D window is not watched by either open target.

## Hand-over, 2026-12-23 22:50 (usage pause until 01:00)
No speed target is measured for any of this work. Nothing below is compiled; live applications are only dry runs on copies.

### Ready (order of application is also in `after-1223e-batch.md`)
1. After the link, first: `load-failed-no-overwrite-1223-react.patch` (blocker g1-m15-427). Its folder law ran: 8 fail without the fix, 12 pass with it. Then `load-failed-no-overwrite-1223-wgpu.patch`, then `load-failed-wgpu-notice-1223.patch`.
2. Framework batch, `patch -p1 --binary -E -F0`: `history-id-guard`, `split-durable-group`, `history-copy`, `history-rescue`, `history-rescue-rest` (all `-1223.patch`), `large-coordinates-1223-framework`, `regions-origin-1223`, `large-coordinates-shared-1223`, `tree-reveal-framework-1223`; then regenerate the two TypeScript files (`tree-reveal-rebase-1223.md`, step 4). Registry rows: `registry-rows-1223.md`. Frozen variants: guard-frz, copy-frz, rescue-frz.
3. BIM chain: `entities-split-live-1223`, `converge-1223e-0`…`-4`, `split-tests-1223-after-converge`, `room-bim-1223`, then `tree-reveal-bim-1223`.
4. Speed patches of this session not yet placed in a batch: `decode-fused`, `one-plan`, `option-scope-deferred`, `probe-no-clone`, `scene-lane-arm` (order above under "Fourth step").
5. Not connected to anything: `identity-table-1223`, `history-open-measure-1223`.

### Open
- Load generation on the wire: see `load-generation-1223.md` (stopped at a clean point; `.held` if incomplete). Its tests may not add to `semio-framework-replication-history` tests without moving a subject (280 B spare).
- Rescue of a hub document that will not open, and of the native shell: `history-rescue-rest-1223.md`.
- React engine tests, vitest and `tsc` wait for the coordinator's signal.

### Next command (when the coordinator says the link is through)
From the repository root, after applying the React patch:
`bun test 🧰️framework/🛍️products/💻️os/🧪️tests/🧪️folder-read-back/🟦️.ts`, then vitest on `unloaded-document`, `folder-archive-owner`, `document-observer`, `document-status`, `document-size` and `tsc`.
Speed: `bash "<ticket>/regions-turns-1223-benchmark.sh"` (-j1) in a quiet window, then `browser-acceptance/targets.ts` on production React.

From `bim-browser` for the tree reveal (items 2 and 3 above): tell the energy session before applying it; `dispatch-context` tests are then at 3991 of 4000 lines.

Load generation finished at 22:5x: `load-generation-1223.patch` (+ .md, rebuild scripts `-base.py`/`-edit.py`) is complete, dry-runs on top of the stack, applies last in the history batch after `load-failed-wgpu-notice-1223.patch`; not compiled. Open: appends carry no generation; `semio-os-mcp-workspace` looks over the size limit already without it (282,025 B by a rough walk, confirm with the real check).

## Static site (2026-12-24)
One first visit (site after the finisher change, throttled server in `T/site/measure.mjs`) took 40.6 s against 19.2 and 20.1 s on reruns; load average about 8 to 10, free memory low; not reproduced, cause unknown. Watch for it when `deployments.mjs` or `measure.mjs` runs again.

## Family House on site 6332, component 1223e (2026-12-24 12:30–12:46, measured by the browser session, provisional)

React production, `browser-acceptance/targets.ts`, 10 samples, energy compiling meanwhile. Source: shared note `browser-times-1224.md`.

| Measure | Median (quartiles) | Load (1 min) | Target | Largest share (one traced run, load 7–13) |
| --- | --- | --- | --- | --- |
| Open until the plan | 11.4 s (10.8–12.5) | 8–23, median 16 | < 3 s | guest worker busy 10.4 of 12.5 s |
| Open until complete | 11.4 s (10.8–12.5) | same | < 10 s | same; no earlier first picture |
| Tool key | 452 ms (388–533) | 18–19 | < 100 ms | shell main thread 244 of 408 ms, guest worker 190 ms |
| Wall edit until drawn | 1.57 s (1.18–3.0), first change 1.33 s | 15–25 | < 200 ms | guest worker 3.5 s busy over the whole aftermath, main thread 0.5 s |

All four targets are missed. These runs show where the time goes on 1223e under load; they do not show that a target cannot be reached, and they are not an "after" for the changes above. 1223e lacks `outliner-zones-deferred` and the memoised footer (both in live and `ccx`); `decode-fused`, `scene-lane-arm`, `option-scope-deferred`, `one-plan` and `probe-no-clone` are still patches only. The script counts the wall samples invalid only because its delete check fails.

## What went into `ccx` before round 5 (2026-12-24, nothing compiled, tested or measured)

In: `one-plan`, `scene-lane-arm`, `option-scope-deferred`, `plan-once-fingerprint` (plan drawn once only; fingerprints not done), `section-deferred` + `section-state` + `section-never-started` (section view computes in the background, marked while updating or not up to date), `run-counters`, `graph-deps` (stale-value fixes, also live). The three section patches come out together with `section-deferred-remove-1224.sh`.

Left out: `decode-fused` and `probe-no-clone` (data risk; decoder test: `decode-fused-test-1224.sh`), `refresh-scope-diff` (stale panel risk, small gain), `early-cutoff` (unsafe BIM opt-in, see `early-cutoff-1224.md`). Release build rejected (`release-build-assessment-1224.md`). Cause of the second refresh: open (`second-refresh-1224.md`), the counter is to settle it. Wall edit analysis: `wall-edit-recompute-1224.md`, `wall-edit-profile-1224.md` (no function names until a link map).
