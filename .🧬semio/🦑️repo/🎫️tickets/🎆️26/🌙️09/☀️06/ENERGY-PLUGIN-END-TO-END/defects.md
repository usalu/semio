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
