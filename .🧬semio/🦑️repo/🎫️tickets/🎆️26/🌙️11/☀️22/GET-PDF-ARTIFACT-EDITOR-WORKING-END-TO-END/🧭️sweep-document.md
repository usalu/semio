# Group B sweep: document-level actions and file transfer

Harness: `sweep-document.ts` (browser steps `docA-*`, `invalid-*`, `inline-*`, `transfer-*`, `large-*`, `fixtures-*`, `encrypt-*`, each en and de), oracle `oracle-document.py` (pymupdf 1.26.7 + pypdf: renders every page, exact xref offsets, structure checks), fixtures `document-fixture.py` (to `🗑️generated/fixtures`: `doc.pdf`, `plain.pdf`, `garbage.pdf`, `encrypted-aes256.pdf`, `encrypted-rc4.pdf`). Evidence: `🗑️generated/sweep-document/` (`journey.json` holds the last step run only; per-run logs `docA-en.out`, `invalid-en*.out`, `misc-en.out`, `chain-de.out`, `transfer-de2.out`, `enc-large-en.out` in `🗑️generated/`).

Important: the live host serves the OLD wasm. Every Rust fix below is covered by a native test but NOT yet verified in the browser. After the wasm rebuild rerun: `docA-en docA-de invalid-en invalid-de inline-en inline-de encrypt-en` with `REBUILT=1`.

## Verdict legend
PASS = verified in the real UI (and oracle where stated) on the live build. NATIVE = fixed in Rust with a passing native test, awaiting wasm rebuild. FAIL = broken, root cause given. NOT RUN = no evidence yet.

## Per action (en, each: applies visibly, undo reverts, redo reapplies; run `docA-en` 2026-11-28 with oracle after all-applied, all-undone, all-redone and a second generation)

| Feature | Entry point | Observed | Verdict | Fix or remaining issue |
|---|---|---|---|---|
| set-info | rail `action.set-info` | Title/Author/Subject inputs change, undo/redo exact | PASS (UI undo/redo, en) | cannot clear a field (empty keeps old value), not changed |
| set-info-field x9 (title, author, subject, keywords, creator, producer, trapped, creationDate, modificationDate) | rail | each input shows value; undo/redo exact; dates D:YYYYMMDDHHmmSS | PASS (UI, en); file check in `en-docA` oracle | none |
| set-language | rail, Text layer Language | `Language: de-CH` visible, undo/redo exact | PASS (UI) ; omitted `text` deleted entry | NATIVE: `text` now required, explicit empty clears (test `omitted_arguments_are_refused_instead_of_clearing`) |
| set-page-layout / set-page-mode | rail | inputs show values, undo/redo exact | PASS (UI); same omitted-text defect | NATIVE as above; fixture page mode is `/UseAttachments`, baseline corrected |
| set-outline | rail | no UI readback of bookmarks (Object pane has no outline tree); saved toc checked by oracle | PASS via oracle get_toc after save/undo/redo (`en-0-set-outline-*.pdf`) | no UI readback exists |
| set-mark-info | rail | Tagged/User properties inputs and `Tagged PDF: yes` | PASS (UI, en); de run only failed on an English-only regex, fixed | none |
| set-metadata (XMP) | rail | XMP field shows packet | PASS (UI) | omitted `text` NATIVE as above |
| set-viewer-preferences fitWindow, numCopies | rail | no UI readback; oracle on saved file | PASS in `en-docA` oracle | |
| set-viewer-preferences printPageRange, direction | rail | live form still requires `x` and has no `text` input, so text-only keys cannot be set | FAIL on live build; NATIVE: descriptor now has optional `x` and a `text` argument; `x` optional for the nine text keys | needs wasm rebuild |
| set-open-action page | rail | no UI readback; oracle checks `[page /Fit]` | PASS (oracle) | page missing silently targeted page 1: NATIVE now required (live descriptor already requires `page`) |
| set-open-action uri / clear | rail | live form requires `page` even for uri | FAIL on live build; NATIVE descriptor makes `page` optional | needs wasm rebuild |
| set-document-id | rail | both inputs show values; oracle trailer /ID | PASS | |
| set-named-destination, remove-named-destination | rail | no UI readback; oracle resolve_names after save/undo/redo | PASS (oracle) | removing an unknown name was a silent no-op: NATIVE now refused |
| set-embedded-file, remove-embedded-file | rail | no UI readback; oracle embfile_get content | PASS (oracle) | unknown id removal NATIVE refused |
| set-output-intent | rail | Save writes it (oracle OK) | PASS save; FAIL reopen: file with `/OutputIntents` refused ("requires the reference reader for Catalog OutputIntents") | ROOT CAUSE: controlled lifter deferred any `OutputIntents` (`controlled/🦀️.rs`). NATIVE: new `Lane::OutputIntents` plus `lift_output_intents`; test `output_intents_without_a_profile_lift_like_the_reference_lifter` passes (2 passed, 0 failed). Needs wasm rebuild |
| set-catalog-entry, set-trailer-entry, set-entry (catalog/trailer), set-extra-entry (info/viewer) | rail | Object pane entry rows show `Marker=Yes` etc., undo/redo exact | PASS for ordinary keys | structural keys (/Pages /Root /Size /Info ...) were overwritten and corrupted the file (Details showed `Root=Foo`): NATIVE `free_entry_key` refuses with localized alert; test `structural_entries_and_missing_removals_are_refused` |
| set-optional-content | rail | no UI readback; oracle get_ocgs rename/off | PASS (oracle) | empty name is blocked by the form (Execute is `aria-disabled`), no alert |
| set-indirect-object | rail | no UI readback; oracle `xref_object(900)` | PASS (oracle) | |
| set-encryption aes128 / aes256 / rc4-128 / rc4-40 | rail (form requires permissions `x`) | action applies; Save File is declined: `file-save-failed` alert, no download | FAIL | ROOT CAUSE: `native-save/💾/🧾️job.rs advance()`: `PinnedPdfGraph::retained_control_extent` is `None` for a trailer `/Encrypt`, `SaveCause::Control` declines and the full rewrite is refused for memory. Not fixed here (browser Save budget); oracle for the encrypted file is implemented and untested. Needs a decision/design for an encrypted full-rewrite Save |
| set-encryption empty algorithm (remove) | rail | no refusal | PASS (UI) | |
| set-form-field with empty object removes whole AcroForm | | | NOT MINE | group C: destructive without guard |

## Object pane inline fields (`inline-en`, last full run `misc-en.out`)

PASS (commit on Enter shows value): Page layout, Page mode, XMP, Tagged, permanent id, changing id, Add bookmark, Named destination, Catalog/Trailer/Info/Viewer entry add, Text layer Language; undo/redo of the last edit PASS; invalid inline Page layout shows a localized alert PASS; reopen shows fields PASS.
FAIL on live build, NATIVE-fixed:
- Document id: committing the changing id dropped the permanent id (file had `[inlineB, inlineB]`). ROOT CAUSE: each input sent only its own argument. Fix: each field carries its sibling (`document_inputs_carry_their_sibling_values`).
- Open action link address and Page label prefix: nothing happened because the descriptors require `page`/`text` that the inputs do not send (page label also needed the style). Fix: descriptor `page` optional, prefix input carries the governing style and shows the current prefix.
- While fixing, found the UI argument arena grants a page budget: building the argument map twice exhausted it; arguments are now built in one pass (`object_args_with`).

## File transfer

| Feature | en | de | Notes |
|---|---|---|---|
| Open File, Save File, reopen shows title; oracle after Save | PASS | PASS | |
| Open non-PDF (garbage) | PASS: localized alert, document kept | PASS | |
| Open encrypted PDF (aes256, rc4) | PASS as refusal: "password does not open it", localized alert | PASS | feature gap: no password entry, encrypted files cannot be opened |
| Export Document then Import Document restores | PASS | PASS on rerun (first de run: open of plain.pdf gave no notice after two refused opens, intermittent) | |
| Import garbage archive | PASS refused with notice `import-unreadable` | PASS rerun | |
| exportMediaFile "Export PDF File" | not on rail or palette (`in_palette(false)`), reachable only through the action funnel; Save File bytes are the same representation and pass the oracle | PASS (absence verified) | not UI-exercisable |
| Repo fixtures `indirect-length.pdf`, `repair-stream.pdf` open, title edit, save, oracle | PASS | NOT RUN (de) | |
| Bachelor thesis open, edit, incremental save, oracle | FAIL | NOT RUN | open refused: "natural-file decoder retains at least 14,130,203 output bytes ... maximum is 8,388,608"; known open item #1 in `📋️open-items-round-6.md` (decoder output ceiling), not fixed here |

## Invalid inputs (localized role=alert), en `invalid-en*.out`, de `chain-de.out`

PASS en: set-info-field unknown field and bad date, set-page-layout/-mode unknown, set-outline page 99, set-viewer-preferences unknown key, set-open-action page 99, set-named-destination page 99, set-output-intent without identifier, set-entry unknown family and without key=value, set-extra-entry unknown owner. The three earlier "silent" failures (bad date, layout, mode) were a harness defect: the generic notice text was already announced, so the harness (which de-duplicates notice lines) saw nothing new; the check now reads the live alert element and dismisses stale notices first. The refusals use the generic coded `stdio.pdf.page-edit` text ("The edit could not be applied"), localized but not specific.
FAIL on live build, NATIVE-fixed: remove-named-destination/-embedded-file unknown name, structural catalog/trailer keys. Blocked by the live form (not refusals): set-open-action uri/unknown kind (form needs `page`), set-optional-content empty name (required text), set-encryption bogus algorithm (needs `x`; harness now fills it, not rerun). de results mirror en except the same rebuild-dependent set.

## Changed files
- `✏️s/…/🧱️base/✏️editor/🖼️page/🪟️windows/🦀️.rs` (descriptors)
- `…/🖼️page/🎬️actions/🦀️.rs` (required `text`, viewer value, open-action page, existence and structural guards)
- `…/🖼️page/🎨️resource-edits/🦀️.rs` (`existing_named`)
- `…/📄️document/🦀️.rs` (`free_entry_key`)
- `…/🖼️page/✍️authoring/🦀️.rs` (`set_entry` guard)
- `…/🖼️page/🔎️inspector/🦀️.rs` (sibling companions, single-pass arguments, `page_fields` and `InspectorField` now `pub`)
- `…/🖼️page/🧪️tests/🔬️unit/🦀️.rs` (3 new laws, trailer test key changed from `Info` to `Foo`)
- `…/🔨️modules/⬇️lift/📚️catalog-and-page-mode/🦀️.rs`, `…/🧩️lifter-and-document/🧭️document-lift/🧭️controlled/🦀️.rs` and its `🧪️tests/🔬️unit/🦀️.rs` (OutputIntents lane)
- ticket: `sweep-document.ts`, `oracle-document.py`, `document-fixture.py`, `run-document-rust.sh`, this file

## Native test results
- `sh native-cargo.sh test -p semio-s-artifact-stdio-pdf-mut-family-11 -p …-testkit --lib -- output_intents_without_a_profile real_world_documents_lift_like`: exit 0, 2 passed (before the later inspector edits; re-run not needed for that crate).
- `sh native-cargo.sh test -p semio-s-artifact-stdio-pdf-page-editor-tests --lib`: exit 0, 74 passed, 0 failed (after final edits).

## Needs wasm rebuild, then re-verify
1. OutputIntents lift (reopen of a saved `set-output-intent` file; `en-docA` reopen verdict).
2. Descriptors: set-viewer-preferences text keys, set-open-action uri/clear without page, set-mark-info/-indirect-object/-optional-content labels, required `text` of language/layout/mode/metadata.
3. Refusals: structural catalog/trailer keys, unknown named destination or embedded file removal.
4. Inline fields: document ids, Open action link, Page label prefix.
Then rerun: `PDF_JOURNEY_OUT=sweep-document REBUILT=1 bun sweep-document.ts docA-en docA-de invalid-en invalid-de inline-en inline-de`.

## Open, not fixed by me
- Encrypted Save (set-encryption) is declined in the browser (root cause above); encrypted PDFs cannot be opened (no password entry).
- Bachelor thesis does not open (8 MiB output ceiling, known item #1).
- set-info cannot clear fields; refusals are the generic `page-edit` text for unknown values.
- NOT RUN: de for fixtures and thesis, de inline fields, `inline-de`, a full `docA` pass after all harness corrections.
