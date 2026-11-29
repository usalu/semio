# 🔎️ STAFFAGE Open Items Sweep (2026-11-29)

Read-only sweep of every ticket folder whose slug contains STAFFAGE (24 folders, 23 with `🎫️ticket.json` and 1 without). Sources: each `🎫️ticket.json` (status, summary, description) and the ticket's own notes where the summary points to them. Coverage (c) was checked by keyword search over the summary, description, goal and title of all ticket records. No `📌️important/📝️.md` exists in any STAFFAGE ticket.

Status: all 23 registered STAFFAGE tickets are `closed`. None is open.

## Per-ticket table

| # | Ticket (path under `🎆️26/🌙️MM/☀️DD/`) | (a) Status | (b) Items marked not done / open / follow-up | (c) Covered by a later closed ticket? |
|---|---|---|---|---|
| 1 | `🌙️10/☀️29/ARCHITECTURAL-STAFFAGE-ARCHIVE` | closed | Video exports not re-measured | No. Only the site, exports and catalog validity are carried (by `☀️17` and `☀️29`). Video is not. **Uncovered** |
| 2 | `🌙️10/☀️30/STAFFAGE-ACTIVE-CHROME` | closed | none | n/a |
| 3 | `🌙️10/☀️30/STAFFAGE-CATALOG-SUITABILITY-PASS` | closed | none | n/a |
| 4 | `🌙️10/☀️30/STAFFAGE-DESKTOP-GRID-SCROLL` | closed | none | n/a |
| 5 | `🌙️10/☀️30/STAFFAGE-REACT-RENDER-LAG` | closed | none | n/a |
| 6 | `🌙️11/☀️01/HANDCRAFTED-STAFFAGE-IN-ARCHITECTURE-COURSE-CLIPS` | closed | "No full narrated rebuild claimed" | Not a work item; no action. n/a |
| 7 | `🌙️11/☀️01/TOP-FRONT-AND-SIDE-VIEWS-FOR-EVERY-STAFFAGE` | closed | Full suite not rerun after the `walking-commuter` redraw | Yes: `☀️22` umbrella final matrix (94,038 cells, 0 fail) and 128 suites green on final code |
| 8 | `🌙️11/☀️02/STAFFAGE-MULTIVIEW-TOP-FRONT-SIDE-COVERAGE` | closed | none | n/a |
| 9 | `🌙️11/☀️05/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END` | **no `🎫️ticket.json`** (unregistered) | Its own verification note says the work was carried to `☀️29`; no open item of its own | Yes: `☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END` (closed) |
| 10 | `🌙️11/☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE` | closed | Not re-measured to the end on 2026-11-23: course Python environment not provisioned; `repo run` did not reach tests in 300 s | Partly. `☀️14` closed the 3D work (catalog-silhouette 385/385). The Python environment gap is not mentioned by any later ticket. **Uncovered** (environment) |
| 11 | `🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE` | closed | Stated debt: (i) `bamboo-clump` passes through raster-fitted squares; (ii) leaves of `agave`, `hosta-clump`, `date-palm` are slab stacks, exact only in the default pose; (iii) several people and `wheelchair-user` pass exactly at the limit; (iv) `weeping-willow` file 9.5 MB; (v) engine requests in umbrella `requests.md` | Partly. The umbrella `🏁️closing-final.md` lists thin margins only for `lombardy-poplar`, `city-car`, `european-beech`. Items (i), (ii), (iii) and (iv) are not covered. **Uncovered** |
| 12 | `🌙️11/☀️17/STAFFAGE-CATALOG-SILHOUETTE-GUARD-PASSES-FOR-EVERY-ASSET` | closed | Caveats: some results at the limit (`tower-crane` 1:100 front 0.0300 vs 0.03; `rollator` 1:50 plan 15.0 mm); large SVGs (`dairy-cow`, `horse`, `scots-pine`, `english-oak`; `sectional-garage-door` 285 MB SVG) | Partly. `☀️14` (385/385) supersedes the pass. Limit cases and the 285 MB SVG are not covered. **Uncovered** (SVG size) |
| 13 | `🌙️11/☀️17/STAFFAGE-WEBSITE-CDN-REDEPLOY-READINESS` | closed | "Release artifact ready for owner publication" (owner action, not a ticket item) | n/a. Release snapshot later re-verified in `☀️29` |
| 14 | `🌙️11/☀️20/OPTIMIZE-STAFFAGE-AND-ARCHITECTURE-COURSE-FOR-PHONES` | closed | "Authored geometry issues tracked separately, recorded in verification report" | Yes: silhouette 385/385 in `☀️14` |
| 15 | `🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS` (umbrella) | closed | Closing "Still open": (i) routing `repo ticket purge` (Rust) through the local-output worker needs a policy decision; (ii) hub wasm finals owned by the wasm split ticket. Also engine requests in `requests.md` (many, not ticketed) | (i) No later ticket found. (ii) Search for "wasm split" in ticket summaries found none. Both **Uncovered** (not staffage-specific) |
| 16 | `🌙️11/☀️22/RECLAIMED-BUILDING-COMPONENTS-STAFFAGE-COLLECTION` | closed | Rows 23 to 40 never started (dev order: finish started rows only); not every sheet opened | No. **Uncovered** |
| 17 | `🌙️11/☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE` | closed | 7 never started: `hotel-receptionist`, `carer-pushing-wheelchair`, `yoga-practitioner`, `inline-skater`, `window-cleaner`, `security-guard`, `gardener-with-wheelbarrow`; print range-end findings; not every sheet opened | Silhouette red (22 of 47) is covered by `☀️14` (385/385). The 7 unstarted people, print findings and sheets are not covered (keyword hit is only in this ticket). **Uncovered** |
| 18 | `🌙️11/☀️22/STAFFAGE-PLANT-COLLECTION-WAVE` | closed | 18 of 27 PW plants keep volume-rule findings (cross-scale crowns); weakest drawings `fig-tree`, `honey-locust`, `dawn-redwood`, `english-yew`, `european-beech` top; silhouette not measured to the end for plants | Partly. `☀️14` silhouette 385/385 covers the silhouette guard for all assets. The volume-rule findings are not restated later. **Uncovered** (volume-rule findings) |
| 19 | `🌙️11/☀️22/STAFFAGE-THERMODYNAMIC-FLOW-VIEW-INSTEAD-OF-AIRFLOW-CONES` | closed | Not done: playgrounds carry no flow; comparison panes have no air controls; model-batch suite did not finish in 10 min; React typecheck 2 errors in framework ui module | React typecheck: covered by `☀️29` (typecheck clean). Model-batch: covered by umbrella (`model-catalog` 36 of 36 shards green). Playground flow and comparison air controls: **Uncovered** |
| 20 | `🌙️11/☀️22/USED-HOUSEHOLD-OBJECTS-STAFFAGE-COLLECTION` | closed | Rows 36 to 40 never started; reference tables not re-researched; not every sheet opened | No. **Uncovered** |
| 21 | `🌙️11/☀️22/USED-HVAC-COMPONENTS-STAFFAGE-COLLECTION` | closed | Scope cut by the dev from 40 to 18 authors (22 not started); failures in catalog-physics, breathing, multiview, silhouette runner, model-catalog listed in `summary.md` | Failures: covered by umbrella (0 fail, 36 of 36 shards green). The 22 unstarted HVAC authors are not covered. **Uncovered** |
| 22 | `🌙️11/☀️22/USED-MUSICAL-INSTRUMENTS-STAFFAGE-COLLECTION` | closed | 19 rows never started; not every sheet opened | No. **Uncovered** |
| 23 | `🌙️11/☀️22/USED-PARK-OBJECTS-STAFFAGE-COLLECTION` | closed | Rows 30 to 40 never started (11 rows); engine requests (`followedWidth` on slender tubes, open strokes on a turned part) in `requests.md` | No. **Uncovered** |
| 24 | `🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END` | closed | none. Summary is complete (typecheck, React suite 394 passed, release build 375 modules, browser smoke) | n/a. Its own predecessor is `☀️05` (row 9) |

Count: 24 folders. Rows 1 to 8 and 10 to 24 have `🎫️ticket.json` (23 registered); row 9 has none. Rows 2 to 6, 8, 13, 14 and 24 have no open items.

## Folders with STAFFAGE in slug and no `🎫️ticket.json`

| Folder | Note |
|---|---|
| `🎆️26/🌙️11/☀️05/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END` | Has `🌐️verification-2026-11-29.md` and `📝️research.md`. Superseded by `🎆️26/🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END` (closed, registered). Only this one folder is unregistered. |

## Uncovered open items (summary)

1. Video exports of the architectural staffage archive were not re-measured (row 1).
2. Course Python environment not provisioned, so the engine 3D tests were not run to the end (row 10).
3. Perfect-3D debt: `bamboo-clump` raster-fitted squares; `agave`, `hosta-clump`, `date-palm` exact only in default pose; several people and `wheelchair-user` at limit; `weeping-willow` 9.5 MB file (row 11).
4. Limit cases of the silhouette guard and the 285 MB `sectional-garage-door` SVG (row 12).
5. Human wave: 7 unstarted people (`hotel-receptionist`, `carer-pushing-wheelchair`, `yoga-practitioner`, `inline-skater`, `window-cleaner`, `security-guard`, `gardener-with-wheelbarrow`) and print range-end findings (row 17).
6. Plant wave: volume-rule findings on 18 of 27 PW plants (row 18).
7. Thermal flow: no flow in playgrounds; no air controls in comparison panes (row 19).
8. Unstarted collection rows: reclaimed rows 23 to 40 (row 16), household rows 36 to 40 (row 20), HVAC 22 of 40 authors (row 21), musical instruments 19 rows (row 22), park objects rows 30 to 40 (row 23).
9. Umbrella still-open: `repo ticket purge` routing policy decision; hub wasm finals owned by a wasm split ticket not found (row 15).
10. Unregistered folder `☀️05/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END` (no `🎫️ticket.json`; superseded by `☀️29`).
