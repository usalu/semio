# 🔎 UNPROVEN Audit of Acceptance Run r77

Read-only audit of `🗑️generated/r77-e2e.log` (37 `UNPROVEN` lines, 3 `FAILED` lines) against `🗑️generated/a-5qfv60/report.json`, `acceptance-features.json`, `acceptance.ts`, `acceptance-coverage.mjs`, `connected-pdf-evidence.mjs`, `sweep-content.ts`, `sweep-document.ts` and `journey-kit.ts`.

## Method

- The coverage verdict is `unproven` when a feature has at least one step pattern with zero matching verdicts and no failing verdict (`acceptance-coverage.mjs`).
- Each missing pattern was matched against the literal verdict string its emitter writes. Every missing pattern has an emitter in the code, so no harness gap (class B) was found.
- A step aborts only its own suite entry. `runSteps` in `journey-kit.ts` catches a thrown step, records one `FAIL <step>` verdict with the error, and continues with the next step. So `props-en`, `props-de`, `docA-en` and `docA-de` stop at the failing point, while the other suite steps still run.
- The r77 run was `e2e` only. The log has no `RUN gates ...` lines, and the report has no `native` or `connected` suites. Both are gated by how `acceptance.ts` is invoked (`stages.includes("gates")`, and `PDF_ACCEPTANCE_CONNECTED_REPORT` at `acceptance.ts:203`).

## Failure points

| Ref | Failure | Evidence | Consequence |
|---|---|---|---|
| F1 | `props-en`, `props-de` throw at `set-page-label`, because the `[id$=".set-page-label.arg.page"]` input never appears | `sweep-content.ts:381`, report verdict `props-en` (TimeoutError) | Everything after `set-page-label` in `pagesProps` is lost, including the `props-* visible` save and reopen, `set-page-extra box.trim`, and the transition block |
| F2 | Paste action absent: `clipboard-en/de` copy leaves `count=1`, and `paste` pressed `absent`, submitted `no form` | `sweep-content.ts:657-658` early return, report verdict `clipboard-en: copy preserves...` | The `cut` verdict and the `paste restores` verdict are never emitted, and the `cut` save and reopen are skipped (`sweep-content.ts:666-669`) |
| F3 | `docA-en/de` throw at case 24/36 `set-named-destination`, because `.set-named-destination.arg.page` is missing | `suite-document.log` (`[docA-en] case 24/36 start set-named-destination`, no result), `sweep-document.ts:182-209` | Cases 24 to 36 are lost, and so are the `en-docA`, `all-undone`, `all-redone`, reopen and `second-generation` saves (`sweep-document.ts:194-209`) |
| F4 | `large` step stalls on `bachelor-thesis.pdf` (command ingress stall) | report verdicts `en/de: open the bachelor thesis` | Not in the 37 UNPROVEN features; it causes the `large` FAILED line |
| F5 | Native gates not run in this invocation | No `gates` lines in r77 log; no `native` suite in report | `native:` verdicts are never produced |
| F6 | Connected report not supplied | `acceptance.ts:203` reads `PDF_ACCEPTANCE_CONNECTED_REPORT`, which is unset; no `connected` suite in report | `connected:` verdicts are never produced |

## Table

Class key: **A** collateral (the step aborted at a failure point; the direct step is listed as A-direct), **B** harness gap, **C** other (not run in this invocation, or missing input).

| # | Feature id | Feature | Class | Missing verdict(s) | Emitter (file:line) | Reason |
|---|---|---|---|---|---|---|
| 1 | set-page-rotation | Set Page Rotation | A (F1) | `content: props-en/de visible: Save File ...`, `visible: reopen ...` | `sweep-content.ts:140-148`, called at `:383` | Its apply/undo/redo passed; the `visible` save comes after F1 |
| 2 | set-page-size | Set Page Size | A (F1) | `props-en/de visible: Save File ...`, `visible: reopen ...` | `sweep-content.ts:140-148` | Same as above |
| 3 | set-page-box | Set Page Box | A (F1) | `props-en/de visible: Save File ...`, `visible: reopen ...` | `sweep-content.ts:140-148` | Same as above |
| 4 | set-page-user-unit | Set Page User Unit | A (F1) | `props-en/de visible: Save File ...`, `visible: reopen ...` | `sweep-content.ts:140-148` | Same as above |
| 5 | set-page-label | Set Page Label | A (F1, direct) | `props-en/de set-page-label: apply, undo, redo`, `props-en/de visible: ...` | `sweep-content.ts:381` (pcycle), `:140-148` | The failing step itself; the `arg.page` input is missing |
| 6 | set-page-extra | Set Page Extra | A (F1) | `props-en/de set-page-extra box.trim: apply, undo, redo`, `visible: ...` | `sweep-content.ts` pcycle after `:381` | Follows the F1 step |
| 7 | set-page-transition | Set Page Transition | A (F1) | `props-en/de: Save File output with Trans, Group and MyKey`, undo, redo, reopen, `editing the reopened transition...` | `sweep-content.ts:389-406` | Entire transition block sits after F1 |
| 8 | import-local-image | Import PNG Samples | C | `native: PNG import publishes the RGB samples ...` | `acceptance.ts` gates stage (`verdicts.push` native loop) | Gates stage not run in r77 (e2e only). Not a harness gap: the string matches exactly |
| 9 | set-info | Set Document Info | A (F3) | `document: en/de: en-docA / all-undone / all-redone / second-generation saved file passes the oracle`, `reopen of the saved docA file` | `sweep-document.ts:96-99`, `:198-209` | Its case 2 apply passed; the saves and reopen are after case 24 |
| 10 | set-language | Set Language | A (F3) | same as 9 | `sweep-document.ts:198-209` | Only the final saves are missing; the apply passed |
| 11 | set-page-layout | Set Page Layout | A (F3) | same as 9 | `sweep-document.ts:198-209` | Same |
| 12 | set-page-mode | Set Page Mode | A (F3) | same as 9 | `sweep-document.ts:198-209` | Same |
| 13 | set-outline | Set Outline | A (F3) | same as 9 | `sweep-document.ts:198-209` | Same |
| 14 | set-mark-info | Set Mark Info | A (F3) | same as 9 | `sweep-document.ts:198-209` | Same |
| 15 | set-metadata | Set Metadata | A (F3) | same as 9 | `sweep-document.ts:198-209` | Same |
| 16 | set-viewer-preferences | Set Viewer Preference | A (F3) | same as 9 | `sweep-document.ts:198-209` | Same |
| 17 | set-open-action | Set Open Action | A (F3) | same as 9 | `sweep-document.ts:198-209` | Same |
| 18 | set-document-id | Set Document Id | A (F3) | same as 9 | `sweep-document.ts:198-209` | Same |
| 19 | set-named-destination | Set Named Destination | A (F3, direct) | `document: en/de: set-named-destination: applies visibly, undo reverts, redo reapplies`, plus saves and reopen | `sweep-document.ts:147`, cycle at `:64-101` | The failing case 24/36 itself |
| 20 | remove-named-destination | Remove Named Destination | A (F3) | `remove-named-destination: applies...`, plus saves and reopen | `sweep-document.ts:148` | Case 25, after F3 |
| 21 | set-embedded-file | Set Embedded File | A (F3) | `set-embedded-file: applies...`, plus saves and reopen | `sweep-document.ts:149` | Case 26, after F3 |
| 22 | remove-embedded-file | Remove Embedded File | A (F3) | `remove-embedded-file: applies...`, plus saves and reopen | `sweep-document.ts:150` | Case 27, after F3 |
| 23 | set-output-intent | Set Output Intent | A (F3) | `set-output-intent: applies...`, plus saves and reopen | `sweep-document.ts:151` | Case 28, after F3 |
| 24 | set-catalog-entry | Set Catalog Entry | A (F3) | `set-catalog-entry: applies...`, plus saves and reopen | `sweep-document.ts:152` | Case 29, after F3 |
| 25 | set-trailer-entry | Set Trailer Entry | A (F3) | `set-trailer-entry: applies...`, plus saves and reopen | `sweep-document.ts:153` | Case 30, after F3 |
| 26 | set-entry | Set Entry | A (F3) | `set-entry catalog: applies...`, `set-entry info: applies...`, plus saves and reopen | `sweep-document.ts:154-155` | Cases 31 and 32, after F3 |
| 27 | set-extra-entry | Set Extra Entry | A (F3) | `set-extra-entry info: applies...`, `set-extra-entry viewer: applies...`, plus saves and reopen | `sweep-document.ts:156-157` | Cases 33 and 34, after F3 |
| 28 | set-optional-content | Set Optional Content | A (F3) | `set-optional-content: applies...`, plus saves and reopen | `sweep-document.ts:158` | Case 35, after F3 |
| 29 | set-indirect-object | Set Indirect Object | A (F3) | `set-indirect-object: applies...`, plus saves and reopen | `sweep-document.ts:159` | Case 36, after F3 |
| 30 | set-info-field | Set Info Field | A (F3) | docA saves and reopen only | `sweep-document.ts:198-209` | Its field cases 3 to 11 passed; the final saves are after F3 |
| 31 | cut | Cut | A (F2) | `content: clipboard-en/de: cut removes the selected text`, `Save File output`, `reopen shows` | `sweep-content.ts:657-658`, `:666-669` | Early return when paste produced no second row (paste action absent, F2) |
| 32 | exportMediaFile | Export PDF File | C (F6) | `connected: chrome Save runs the native PDF export ...` | `connected-pdf-evidence.mjs:56`, gated by `acceptance.ts:203` | `PDF_ACCEPTANCE_CONNECTED_REPORT` not supplied. String matches exactly |
| 33 | set-page | Set Page Text | C (F5) | `native: revision-guarded page draft applies, undoes, redoes and refuses stale input` | `acceptance.ts` gates stage | Gates stage not run |
| 34 | presence-pointer | Show Pointer to Peers | C (F6) | `connected: authenticated PDF peer sees the pointer on its page` | `connected-pdf-evidence.mjs:52` | Connected report not supplied |
| 35 | presence-pointer-leave | Hide Pointer from Peers | C (F6) | `connected: authenticated PDF peer pointer disappears after the pointer leaves` | `connected-pdf-evidence.mjs:53` | Connected report not supplied |
| 36 | presence-caret | Show Caret to Peers | C (F6) | `connected: authenticated PDF peer sees the caret on its text surface` | `connected-pdf-evidence.mjs:54` | Connected report not supplied |
| 37 | presence-caret-clear | Hide Caret from Peers | C (F6) | `connected: authenticated PDF peer caret disappears after the text surface blurs` | `connected-pdf-evidence.mjs:55` | Connected report not supplied |

## Counts

- **A (collateral): 30**. Of these, 7 are F1 (props), 1 is F2 (clipboard, `cut`), and 22 are F3 (docA). Two of the F3 features (`set-named-destination`, and the F1 `set-page-label`) are the failing steps themselves (A-direct).
- **B (harness gap): 0**. Every missing pattern has a matching emitter in the sweep or acceptance code.
- **C (other): 7**. Gates stage not run (`import-local-image`, `set-page`), and connected report not supplied (`exportMediaFile`, `presence-pointer`, `presence-pointer-leave`, `presence-caret`, `presence-caret-clear`).

## Notes

- The F1 and F3 sweeps are not fully stopped. Only the containing entry (`props-*`, `docA-*`) stops; other steps in the same suite still run and emit verdicts. This is why `copy`, `paste` and the rest of the content suite appear in the report.
- Fixing F1 and F3 (the `.arg.page` inputs for `set-page-label` and `set-named-destination`) and F2 (paste action) will likely clear 30 of the 37 features in one run. Running with `gates e2e` plus `PDF_ACCEPTANCE_CONNECTED_REPORT` will clear the 7 class C features.
- The 3 FAILED lines (`copy`, `paste`, `large`) are out of scope. `paste` and `copy` share the F2 root cause. `large` is F4.
