# Energy static site: defects (2026-12-25)

| # | Blocking | Found by | Defect | State |
| --- | --- | --- | --- | --- |
| 1 | yes | `finish-component.ts` (describe) | Plugin assembly refuses the component: `foreign output routes must read artifact-owned source dialects`. The IDF, ZIP and epJSON export entries in `🔋️model/…/🚪️io/🦀️.rs` (lines 199, 200, 202) also read `s.stdio.json`; `composer_identity_claims` (plugin `🪪️identity`, line 333) allows only the artifact's own dialect | reported to the coordinator 00:37, source not changed |
| 2 | yes | diagnostic component (coordinator), `description-census.py` | `rename-model` and `change-version` have no `x-semio-energy-operation.labels` in their input schema, so the editor's command list panics | reported; coordinator fixes |
| 3 | no | `description-census.py` | About 50 mutation commands break the catalog's description law (cells under 24 characters in one language, shared English text); describe does not check it, the MCP bootstrap does | open |
| 4 | yes, fixed | probe | Site bundle booted no plugin with the generic entry; the energy variant's own Vite config and entry are used now (`site/bundle.mjs`) | fixed 01:25 |
| 5 | no | build | The generated playground row of energy has no `devContribution` (BIM's has), so generic tooling boots the generic entry | open |
| 6 | no | first start | "● Unsaved changes" shows on the untouched example | open |
| 7 | no | first start | Structure tree shows `vashrae-140-5.2` and raw field names (`zones: 1`, `fenestrations: 2`); simulation panel shows action ids (`set-simulation-settings · set-result-field · set-run-period`) and `mod+enter — Start` | open |
| 8 | no | first start | Zones table shows the volume unrounded (`129.60000000000002`) | open |

## Site acceptance, export-3 (2026-12-25, 01:45–02:25)

| # | Blocking | Found by | Defect | State |
| --- | --- | --- | --- | --- |
| 9 | yes | `add.ts`, 72-authoring | Nothing can be created: `create-entity` refused, "original Zone scalar preparation lost its original source or candidate path"; the user sees no notice | reported |
| 10 | yes | `edit.ts` | Editing a value (site latitude) kills the plugin actor: "derived operation requires its installed semantic factory"; energy's editor has no `build_document_store_owners` (BIM, note, raster have one) | reported, cause inferred from the code |
| 11 | ? | 09-site, 84-german, 78-draw, 50-exchange | Example/edit after reload, switch to German, drag draws a zone, "open file offered" failed; several may follow from 9 and 10 | to recheck |
| 12 | script | 72, 30 | The suite built panel row ids without `framework.panel.`; fixed in `acceptance/model.ts` | fixed |
| 13 | script | 99-console | The one console error is the answer `09-site` cuts on purpose | to except |
| 14 | yes | `edit.ts`, export-4 | Editing a value now faults with "original lifecycle child receipt differs from its whole producer receipt"; the re-created actor panics "sealed source requires original granted handback" (shared-issuance `🦀️.rs:175`) | reported 02:40 |
| 9 | yes | `add.ts`, export-4 | Unchanged: `create-entity` refused "original Zone scalar preparation lost its original source or candidate path" | reported 02:40 |

## export-5 (2026-12-25, 03:00–04:02)

Fixed since export-4: 9, 10, 14 (create, edit, delete, undo, redo, reload and recovery pass in `history.ts` and `recovery.ts`).

| # | Blocking | Found by | Defect | State |
| --- | --- | --- | --- | --- |
| 15 | yes | 72-authoring | Long session: panic "sealed source requires original granted handback" (shared-issuance `🦀️.rs:175`, job completion); the restarted actor panics again while restoring | reported 03:46 |
| 16 | no | 84-german | Refusal `energy.gesture.too-few-points` is logged as an undeclared console error; some texts to recheck; "annual run" | open |
| 17 | ? | 78-draw | Drag draws no zone; camera projection check | open |
| 18 | no | 30-edit | After a reload the artifact tree shows "None" for about a second although the shell is ready | reported |
| 19 | no | 09-site | First click on a zone row selects it but the inspector stays empty | reported |
| 20 | yes | 80-results, export-9 | Results window cannot change section, series or period: "window config emission requires one exact captured ViewModel window authority" | reported 05:19 |
| 21 | no | run-after-example | After choosing an example the navbar picker keeps the focus, so the run chord opens the picker list | reported 04:56 |
| 22 | yes | `draw-command.ts`, export-9 | "Draw zone by values": filled form, Execute, no zone and no message | reported 05:45 |
| 17 | yes | 78-draw, export-9 | Drag still draws no zone (no page error) | reported 05:45 |
| 21 | no | reading | Cause: the select trigger took Control/Meta+Enter as Enter. Fixed in `🔽️Select/🟦️.tsx` (live and site copy) with a test; test not run | fixed, to verify |
| 19 | ? | reading | Cause not found: at the failure the inspector panel had no rows at all, so the panel was not mounted rather than the selection lost; the check now takes a picture and records the tab states | recheck |
| 22 | - | `draw-command.ts`, export-10 | Fixed: Execute creates the zone (table, 3d view, history) | verified |
| 17 | yes | 78-draw, export-10 | Drag previews (14 marks) but makes no zone, no console error; z tool shows no cursor mark | open |
| 20 | ? | export-10 | Not rechecked: the capacity gate could give only 598 MB | open |

## Exports 11 to 17

| Defect | Cause | State |
| --- | --- | --- |
| 15 redo of a created load ended the plugin | the native diff dropped a displaced document instead of retiring it | fixed in 11 |
| A run started right after another example was chosen ended the plugin | the run closed its half-built progress display through an effect without a Source (`with_original_effect` in `🎞️tick/🛬️native`) | fixed in 15, 8 changes in a row pass |
| Every edit took a second, a 40-zone model four | each edit received the whole document through the bounded receiver, about 13 ms a row | fixed in 17: rows are built directly (`🧳️state/🏗️direct`), unchanged branches are shared |
| A damaged document ended the plugin | the bounded receiver panics when it refuses | fixed in 17, refused by field name |
| Escape kept the corners of an open outline | the shell disarmed the tool without the gesture's own cancel | fixed in 16 |
| Old corners came back after a zone was drawn | a pointer event answered beside the edit wrote its older state back | fixed in 17: a gesture carries the stamp of its building |
| Bundled cases reported three missing layers | `add-layer` declared only opaque materials | fixed in 14 |
| 17, 20, 22 | see above | fixed in 10 and 11 |
| An undo given within a moment of an edit undoes the step before it | the history step does not wait for an edit that is still being published | open, needs `reserved-routes` in the framework |
| The zone table waits until a run ends | the run takes the turns first, the inspector and the document do not wait | open |

## Exports 18 to 25 (2026-12-25)

| Fault | Cause | Fix |
| --- | --- | --- |
| A file opened by the visitor was gone after a reload, the example came back | The kept document was stored but nothing opened it on start; the main tree already remembers the last document | Site copy: `🗂️local-catalog/🔖️last` remembers the kept document and opens it when the program is ready |
| The plugin died after a long session ("original metadata receiving scope refused"), reproduced three times after about 480 edits and two whole-year runs | The decoder ledger counts every admission for the life of the plugin and was never credited, so it ran into the 2 GiB address space | Site build: a resting ledger is credited between two turns. The main tree credits every retired command (`release_decoder_ownership`) |
| A document with many undone and redone edits did not open again ("native construction exceeds original Job grant") | `NativeSupersessionFold` quoted its exact need but received with `with_native_receiving_quoted`, so a held remainder shrank the grant: 3,257 copy bytes for a need of 3,326 | `with_native_receiving_exact` in `🏪️store/🔁️replay/🧬️supersession` and in `advance_registry_birth` of `🏗️initialization/🔁️replay`, both in the main tree; the first also in the site build |
| A model with 100 zones could be opened but not exported or saved | The extent of a carried field was limited to 65,536 items | `ENERGY_MODEL_EXTENT_ITEMS` |
| `.idf` files were not offered to the energy editor | The natural format's own extension was not part of the open-with route | `openExtensionRouteV1` |

### BESTEST on the shipped build (export 23, `acceptance/bestest.ts`)

Whole Denver year per case in 7.7 to 9.0 s. Annual heating and cooling differ from the committed EnergyPlus 25.2 runs by at most 5.6 % (heating of case 940, 1,126 against 1,067 kWh); peaks by at most 3 %, except the heating peaks of the two setback cases, 640 (5.11 against 4.61 kW, 11 %) and 940 (3.70 against 3.14 kW, 18 %). All referenced annual and peak figures are inside the tolerances of `acceptance.json`. Cases 630, 650, 930 and 950 have no committed reference. The free-floating cases 600FF and 900FF ran, but their temperatures were not compared.

### Tools added

`acceptance/`: `bestest.ts`, `run-again.ts`, `kept-edit.ts`, `kept-example.ts`, `reopen.ts` (opens a stored document), `break-at.ts` (breakpoint at a wasm offset with memory reads), `finalize-probe.ts`, scenario `98z-stored`. `link/`: `function-at.py`. A text address can be loaded before the check it belongs to, so a hit there does not prove a refusal; break on the refusing branch.

## Exports 26 and 27 (2026-12-25), 27 delivered

| Fault | Cause | Fix |
| --- | --- | --- |
| An annual schedule could never be created | seven reference fields offered any schedule although only daily ones are accepted, so the first constant one was taken | `dailySchedule` in the schemas of `📆️year-schedule` and `🗓️week-schedule` |
| "The action's data is not valid" instead of what is missing | the shell showed the text of the code, not the app's own words | `faultNotice` / `fault_notice` tell a fault worded in both languages in those words (TypeScript tested, Rust test written, not run) |
| No selection while another window than the model is in front | only the model window declared the selection domain | all five windows declare it |
| From about 120 zones the editor broke, and export 25 opened such a file again on every load | the scene text exceeded what a world window carries | `🎬️scene/📏️budget`: fewer digits, the rest left out with a notice; only a file that stayed shown is remembered. 1,000 zones open, reload and can be left again |

Regression on 27: long sequence 478/481, results 73/73, upgrade from 25 22/22, drawing 26/29. Every remaining failure was looked at except the three in drawing, which are the same since export 18, and the keyboard and multi-edit ones of the mixed run.

Open:
- Limits of a daily schedule cannot be set in the inspector: the model takes both limits together, the inspector sends one.
- An edit the model itself refuses still says "could not be shown in time" (the framework drops the message).
- The notice about parts not drawn is mostly covered by the window tabs; an open artifact panel covers the menu bar.
- The guidance of an empty model is reported missing by 94-guidance (9 checks); not looked into.
- 60/82/86/91 in one page: keyboard (86) and multi-edit (91) checks failed, not repeated in isolation.

## Exports 28 and 29 (2026-12-26), 29 delivered

| Fault | Cause | Fix |
| --- | --- | --- |
| A field silently ignored every further input after an undo within about 250 ms of an edit | the draft waited for the publication of a commit the undo had overtaken, and the queue behind it waited too | `✍️input-views`: an applied commit that is not shown within 2.5 s is let go |
| Undo right after an edit undid the edit before it | the undo overtook the edit | `🧭️input-funnel` waits up to 800 ms for pending edits |
| The notice about parts not drawn lay behind the window tabs | caption without the clearance of the frame | rule in `🖌️ui/🎨️.css` |
| Shift+arrow and Ctrl+Space did not select in the tree | roving focus only moved | `🌳️Tree/⌨️roving` |
| Multi-edit, bundles, hide and isolate, plan view, findings, arrange zones and the guidance of an empty model did not exist in the program | the finished files were in no crate | mounted, see `mount-plan.md` steps 3, 4, 5a, 7, 8, 9, 11 |
| Plan view and every chosen projection zoomed far too close | shapes with baked geometry all sit at the origin, and only their places were framed | `⏳️fit-arrival` `worldShapedContentBoundsV1`; 18 tests |

Regression on 29: long sequence 488/492 (the four follow from a test that undid a creation where a reference had one possible target; the test is corrected), upgrade from 27 22/22, mounted features used once each in `acceptance/mounted.ts`.

Fixed after 29, in both trees, not compiled:
- Copying, mirroring and stacking zones is refused ("maxHeatingCapacityW, found Null"): an unlimited system has no capacity value, and a limited one would have lost its limit (`🗂️catalogue` `stated_presence`).
- "No example" fails: `example_model("")` answers the empty document.
- An outline that crosses itself is told as too small: a bow tie has no area (`📐️geometry` `untangled`).
- Limits of a daily schedule can be set; an edit the model refuses says why.
- An own weather file could not drive a run on the site: nobody answered the plugin's request to read a linked file (`🔗️linked-artifact-source`, 13 tests).
- A screen reader heard "[object Object]" at every change of the drawing tool.
- Units SI and IP, schedule profile, chart hover, EPW binding: mounted.

Open: whole-workspace `cargo check` and the Rust tests of the live tree (no machine of the fleet has 12 GB free); an open artifact panel covers the menu bar.

