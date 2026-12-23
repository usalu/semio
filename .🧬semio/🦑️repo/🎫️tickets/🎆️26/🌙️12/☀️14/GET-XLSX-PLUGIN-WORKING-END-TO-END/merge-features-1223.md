# 🧩️ Merge of the five XLSX feature stages over layer A (2026-12-23)

`P` = `/private/tmp/claude-501/s/120007659144/scratchpad`. Result: `O` = `P/features` (`tree/`, `base/<sha256>`, `stage.json`,
`log.json`): 1187 files, 23 deletes (those of layer A); `P/features-large`: 1215 files, 23 deletes. Layer A was
still being edited during the last composes (files of 05:16 and 05:17): **run both composes again before compiling.** **Static work only: no cargo, no `repo land`, nothing compiled, the live
tree and the source stages were not edited.** `P` is a session scratchpad; a reboot or cleanup loses inputs and result.

## FROZEN (2026-12-23, about 05:30)

**`P/features-large` is now the single source. Compile and test fixes go directly into `P/features-large/tree`. Do not run
`compose.py` again, with or without `--large`: it rewrites the folder and drops every such fix.** The sections below record how
the stage was made. `P/features` is superseded. A `compose.py --large` run while a conflict is open writes a stage without
`fixes.py`; one such run (05:18) was replaced before the freeze (kept in `P/hold/features-large-0518`).

## Repeat

```
.venv/bin/python -I P/features/compose.py                       # all five, over P/next/a (--a <stage>, --features a,b,…)
sh P/features/tools/check.sh                                    # every check below; `fast` leaves out hunt, bun, oracles
```

`compose.py` merges in the order figures, panels, clipboard, pivot, files. Each file is a three-way merge against that stage's
own `base/`. Then `fixes.py` (semantic ports, every replacement asserts its anchor), the XLSX lock (`tools/lock.py`) and the
pack schema hash. A changed input either merges, carries the recorded resolution (`resolutions/<stage>/<key>/`), or stops with
`UNRESOLVED` and the four sides under `conflicts/`; a moved anchor fails in `fixes.py`. New resolutions: `tools/resolve_*.py`.

## Resolutions (textual)

| Stage | Files | Rule |
| --- | --- | --- |
| figures (made from integration-8) | 15 | A's structure kept, the figures' additions put into it: child lists are `XmlChildren`; shapes and groups are `StatedKind::Fixed`; codec is `payload={json}`; mirrors carry both sides' fields |
| panels | 8 | both; chart fields arm before the shape/spark arm; wrapping row plus shape fields; current leaf constructors in `planning.rs`; view cell class holds sparkline isolation and touch overflow |
| clipboard | 1 | command roster: union in order |
| pivot (made from integration-8) | 21 | token-level merge of long lines; `ChangePivotTable` last in enum, `KINDS` and samples (after `update-formula-results`); `RemoveSheet::of` |
| files | 1 | panel list: macro notice first |

## Semantic ports and fixes (`fixes.py`) that a textual merge does not give

| Item | Decision |
| --- | --- |
| `set-sheet-sparklines` | was a revisioned worksheet address; now `partPath` plus `expected` (groups the author saw). Refused when they changed; not re-placed line by line as sheet rules are |
| shapes | `XlsxObjectSeen.shape`; `insertShape` anchored like a chart; `setShape` refused when the shape changed meanwhile (no field-wise rebase as for charts); shape actions now pass through `seen_in` |
| `change-pivot-table` | worksheet address replaced by `partPath`; staleness rests on the part fingerprints it already carries. Shell snapshot gained `lines`, `source_parts` |
| editors' `context_menu` | figures and clipboard each added one into the same `impl` (merged cleanly, would not compile). One method: figure hit gives object rows; cell hit gives clipboard rows then insert rows; another menu gives clipboard rows |
| pivot detail table | `CreateTable::authored` |
| child lists | `.into()` in shapes and sparklines; `held()` in `reference-places.rs` |
| drawing memo | heap size arms for `Shape(ShapeSpec)` and `Group` |
| `structure.rs` law | builds A's line-named mutations |
| `cell-writes` law | `SortRun::new` takes a step; new: paste special (all+transpose, values, formulas, values and formats) is refused over a report; docstring classifies the other new actions (they are actions of `Drawing`, `Annotate`, `Sheet`; only `Pivot` is a new variant) |
| XLSX root manifest | dev-dependency on the pivot crate (it compiles the mutation laws) |

One contextmenu entry point: the `contextmenu` event (right click, Shift+F10, menu key, long press of the compact grid).
`ChartSeries` literals all have `secondary` and `index`. The clipboard lock row has `semio-framework-value`.
Pack schema hash, computed by `tools/hash.sh` with the repository's `semio_framework_hash::Sha256` over the merged snapshot
protocol (what `native_pack_schema_hash` does): `31c11dc632b9387fc10d4efa7ff2e72c25da730a8889c421ef3fed9bcb23cecb`, equal to
the value in the definition.

## Checks that ran

| Check | Result |
| --- | --- |
| `complete.py` (files, functions, types, fields, variants, constants, laws, strings each stage added) | 8303 items, 0 unexplained; 15 absent ones are the ports above |
| binary tags, opcodes, action ids, roster, proto numbers | tags unique (highest 60), opcodes to 21. 9 findings, all identical in layer A (proto numbers of 8 old kinds, order of `KINDS`) |
| duplicate definitions | 1, false (`&'static str` field) |
| exhaustive matches over extended enums | 1, false (a match with a wildcard arm). Heuristic, not the compiler |
| struct literals, changed signatures across stages | none found |
| manifests, markers, includes, JSON/TOML, `rustfmt` parse | layer A's 7 findings plus the serif font crate "not a member" (path dependency of the root workspace) |
| XLSX lock | reconciled; the 11 "no lock entry" rows are layer A's |
| `compile-rules-check.py` | 0 errors, 48 notes |
| crate limits | none over; closest: worksheet-edit 256904/262144 bytes, calculation 573231/589824 |
| `hunt.py` against layer A | `features` 94 candidate lines, `features-large` 107; read by group: variant declarations, imports inside functions, name collisions, crate aliases, macro-declared names. No missing name found |
| TypeScript | 176 bun tests pass (cell grid, formula input, natural representation, preview, rich lanes, XLSX SQLite snapshot); 107 (`features-large`: 110) staged files transpile. No `tsc` |
| Python oracles | 66 run and pass (`features-large`: 67), 6 skipped: two read files a Rust law writes, one takes stdin from a TypeScript test, three are untouched terminal UI tests |

## Only a compiler or a run can show

- All Rust types, borrows, trait bounds, visibility, derives, unused imports left by the ports, every Rust law. The ports were
  written by reading signatures only.
- `cell-writes`: whether typing into a report cell with an empty target refuses as pivot or as a stale target.
- DOM, browser, touch, screen reader, Excel.

## Decision: a PivotTable report takes formats

Paste special `formats` over a report is allowed, as in Excel: it checks sheet protection only (`refuse_protected`), and a
merged area of the copied table that would touch a report is refused. Values, formulas, values with number formats and the
four arithmetic operations stay refused. `cell-writes` states both sides. There is no format painter in the editor.

## The drawings structure law

Earlier this note expected it to fail. **That was wrong; neither the law nor the inverse needs a change** (read, not run).
Layer A's own law (`planning.rs`, random edits) compares whole snapshots, line steps included, after undo: the inverse of a
line insert or delete carries `restore` and removes the step it recorded, and a sheet without steps is dropped from `lines`.
Sheet removal restores every changed root element from its former copy, so severed sparklines return.

## `P/features-large`: the large-workbook stage on top

`compose.py --large` (sources: `P/feat-large`, `large_fixes.py`, `large_assets/`). `P/features` stays as it is and compiles
first. `feat-large` merged without a textual conflict.

| Change | Content |
| --- | --- |
| Defect of the stage | `NaturalFileEncodeCursor` was implemented twice for `XlsxSaveCursor`; one removed |
| Stepped paste | replaced: `paste_special` is prepare plus `PasteRun`; one turn is the run with one block. Turns: cells in blocks of 200 rows (never splitting an array written or written over), formats, follow-ups, one recalculation. So plain text, HTML tables, own copies and cuts, transposition and arithmetic are all stepped; the sheet is recalculated once, not per block |
| Laws | `steps`: plain text, HTML table with a merge across the block border, own copy and cut, each equal to one turn. `mounted-store/turns.rs`: paste cancelled at every turn, one edit, undo and redo; export cancelled before every poll, equal to the whole writer, unchanged members byte for byte against an openpyxl-written workbook (`🧫️fixtures/🪜️turns`) |

Limits: reading and placing the clipboard is one turn (16,384 cells at most); formats, follow-ups and recalculation are one
turn each. A paste of formats alone, or of fewer than 201 rows, is not stepped.

Assumptions of the new laws that only a run can show: `completed_units` of the operation is the published `applied_progress`;
the paste operation is listed after its first turn; the export publishes at least one checkpoint for 16,000 cells; content
types and relationship members come out byte for byte.

## After landing

- Lock files of the other workspaces that resolve the new crates (`✏️s`, `🌎️hub`): `repo cargo`. The hub lock could not be
  reconciled by the script (a live manifest of the draw plugin is missing).
- Regenerate the trusted stdio catalog and receipt (XLSX hash and format claims) with the repo tool.
- `feat-large` goes on top; it is not part of this merge.

## Compile loop of features-large (2026-12-23, about 05:30 to 05:51)

`check-merged.sh` ends with exit 0: the 64 XLSX packages and all their test targets pass `cargo check`. Nothing was run: no
test, no browser build. `O` = `/private/tmp/claude-501/s/120007659144/scratchpad/features-large`.

### Landing data

- Every file in `O/tree` has a base in `O/stage.json`, and every base has its content in `O/base/<sha256>`. Each base is the
  live file the stage copy was really merged with.
- Another three-way merge (live, recorded base, stage) is needed at landing for:

| File | Why | Expected |
| --- | --- | --- |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs` | the base is layer A's old one on purpose: live's chunked reads use a field and a trait method that did not exist at 05:40, so the stage leaves those hunks out | one conflict; take live's side once `CommandHistory::chunked_read` and `PluginApp::age_chunked_read` exist |
| `🧰️framework/🔨️modules/🛂️manifest/🧱️app-surface/🧭️layout-and-action-resolution/🦀️.rs` | live changed at 05:50 (adds `args_require_staged_form`) | merges cleanly |

- Live moves all the time: rerun the base comparison right before landing.
- Landing checklist, type check: `python typecheck-stage.py <stage> <overlay with a current full tree> <repo>` (ticket folder) must
  report `0 new`: no TypeScript error that live does not have too. Refresh the overlay's sources from live first; the run takes
  about 2 minutes to refresh and 20 s to check, 1.7 GB of memory.
- Four other framework files that layer A would have reverted are merged into the stage with their current live base: MCP
  dispatch, `wasm-program-exchange`, `channel-adapter/🟦️.ts`, `media-transfer`.
- Overlay only, neither stage nor live (`scratchpad/pins/overlay-only.txt`): the re-export `parse_decoded_document_spr_observed`
  is removed from the store's text `🦀️.rs`, and the call of the undefined `A::clipboard_emit` in the plugin's command routes is
  `unimplemented!()`. A build of the live tree needs the definitions from their authors.

### Errors fixed

About 66, counted once per library and test pair: mismatched types 14, missing method or variant 7, unresolved name 8, unknown
field 7, argument count 7, missing initializer field 4, private item 3, missing trait 3, borrow 2, associated type 2, other 9.

### Behaviour changes made for the compiler

1. `xlsx_admit_gesture` uses live's `ArtifactStoreOneItemFootprint::for_gesture_iter`, because `admit_sync` belongs to the
   atomic-gesture layer, which is not in this stage. The limit on target segments is **no longer checked at authoring**; the row
   limit is now checked. Put `admit_sync` back when atomic-gesture lands.
2. Viewer: the figures layer got the worksheet part path where a sheet id is read, so sparklines could not show. It now gets the
   sheet id, which is also the scope of the figures.
3. The cache check of three-argument `SUMIF` and `AVERAGEIF` called a method of an unmounted module. It now anchors the value
   range with the current rule (`anchored_value_area`).
4. Undo of a line edit records the index of the removed step.
5. A calculated column places its formula without a host cell and translates it by rows itself, as before.
6. The refusal of the reading of `plugin-app-impl` state parts is as in live without chunking; `document_archive` calls live's
   method on the child composition.
7. New small functions: `XlsxWorksheetAuthority::bound_parts`, `WorksheetAttributeCursor::advance_cell_type` (the unmounted
   numeric-semantic crate called them; neither live nor HEAD had them) and `worksheet_index_in`.

### Test changes

Ported to the current signatures. One law changed shape: `array_creation_matches_independent_group_and_undoes` forged a whole
`sheetData`; a restore now lists places, so the second forgery puts a cell outside the array instead of an unrelated attribute,
which the same check refuses. `native-post.rs` (not in any stage before) got the `heap` field its producer now takes.

## Review findings 7 to 12 and suspicions, in features-large (2026-12-23)

Written, not compiled; no Rust test has run. The Python oracles named here ran and agree.

| Finding | Change | Law |
| --- | --- | --- |
| 9 | `XlsxCalculationEnvironment::notation` (point or comma) is the language of the person whose edit calculates (`XlsxHostContext::at`); stored results change only when their formula is calculated again. Without a notation, a text both notations do not read alike leaves the formula uncalculated. Text with a comma after the decimal point is no number any more. | `calculation/🧪️tests/🔬️unit/number-notation.*` |
| 7 | Legacy VML is parsed with `<br>` closed; if it is still not XML it stays a binary part and notes on that sheet are refused. Source bytes are written back. | `🚪️io/🧪️tests/🔬️controlled-import/🗺️legacy-vml.*` |
| 8 | A command whose text XML 1.0 cannot hold is refused before planning; cell entries, import and replace are spelled `_xHHHH_`. The XML writer is unchanged. | `🧭️edit-rules/🧪️tests/🚫️control-characters.*` |
| 10 | Row heights are found by halving; the preview plan is kept per document revision. | `🖨️print/🧪️tests`, `🧮️plan-work.json` |
| 11 | Validation title 32 and message 255, header and footer 255, note and comment 32767, link tip 255, link address 2079, defined-name formula 8192 are refused. | `📏️limits`, `📏️header-limit`, sheets tests |
| 12 | A date before 1904 stays text in a 1904 workbook (typed, filled list, import, paste, replace). | `🔢️typed-entry/🧪️tests` |
| merged areas | Written by one `set-sheet-layout` mutation (`moreAreas`), overlaps found through an index by top row. | `📐️set-sheet-layout/🧪️tests` |
| thread ids | A duplicated sheet points its legacy notes at its own threads. | sheets tests |
| page breaks | Breaks a deletion brings together become one. | line-edit tests |
| reload | Done by the queue's owner (asks before unload; not persisted). | bun |

New dev-dependency of the sheets crate (`sheet-annotations`); the XLSX lock in the stage is reconciled.

## Landing check (`P/features-large/landing-check.py`)

One run lists what stands between the stage and the live tree (moved, unrecorded, stale, base content, deletes, paths over 256, comments added inside functions, debug prints, files over 1 MiB) and exits 1 when a blocking list is not empty. Last run: no blocking entry; 1,424 files, 779 new, 266 deletes. The three files that had moved in live (grid window main, editor unit laws, wgpu chrome-overlay laws) are merged three ways and keep live's change (command descriptions, `every_declared_action_has_a_handler`, the `PointerKeyboard` import). Over 1 MiB: only the `large-array` fixture. Run it again immediately before landing; the stage is still being edited.

## Second landing

- The notice "results were left out" (`omittedResults` on the media descriptor) is shown by the React shell only. The wgpu shell
  and MCP exports show nothing.

- Save scrub, record after a reload. `XlsxSources::named` (the shared strings a cell named in the opened file or an earlier state) lives only as long as the process, so text whose cell was removed before a reload is written again. Design: on load, where the stored original package is at hand, compute the set as the indices named by the cells of that original and add it to the record (no new persisted field, one pass with progress); where only the document is stored, persist the set beside the source members in the pack and SQLite forms and migrate nothing (greenfield). Law: open, delete a text cell, save the document, reload, export: the text occurs nowhere.
- `insert-cell`: its recursive `value` union is one opaque input in history; give the cached value a non-recursive scalar schema so the variant is edited field by field.

## Ignored until the second landing

- `mounted_store` `cancellation_tests::registered_array_cancel_preserves_workbook_and_allows_identical_retry` (`#[ignore = "second landing: stepped arrays"]`): creating an array finishes in one turn, so it has no progress or cancel yet.

## Landing checklist: memory admission (safety before size)

Landing condition, on the final component, in the browser:

- [ ] The factor is measured again (growth of the guest linear memory over the booted component, per unpacked XML byte, after open, edit, save and reload; books of 1,000 / 10,000 / 30,000 cells and the largest admitted one). Add the rows to `🧮️budget/🧫️fixtures/📏️guest-memory.json` and set `XLSX_GUEST_MEMORY_FACTOR` (`🚪️io/📥️import/🧮️budget/🦀️.rs`) to the worst case plus 10 %.
- [ ] 100,000 numeric cells (3,076,892 bytes of sheet XML) are admitted and stable: open, edit, save, reload.
- [ ] One file above the limit is refused with its message (en and de), the instance stays and the open workbook is unchanged.
- [ ] If the second point cannot be reached, land with the honest lower limit and say so in the landing report.

State before that measurement: factor 219 = 199 measured at 30,000 cells (merged-3, debug component, open only: ad263265d60ebfbde) plus 10 %. At 219 the component admits at most about 1.75 to 2.0 MB of sheet XML, roughly 57,000 to 66,000 numeric cells; **100,000 numeric cells are refused**. Before the factor, 100,000 cells trapped during open (guest at 363 MiB, then an allocation of 64 MiB failed). Native builds keep 115 (no linear memory), so native laws over large workbooks are unchanged and say nothing about the component limit. Measurement still missing: edit, save and reload, which may raise the factor.

## Follow-up after the landings

- Remove the panicking `ArtifactPack::encode_pack` from the trait so that only the fallible encode exists: 392 call sites, 60 of them outside tests, in all plugins; a separate mechanical stage. Today the two product paths that reached it with user documents (`document_load_emit`, catalogue load) use `document_pack_or_refusal`.

## Landing checklist: the ceiling law

- Once per landing candidate, alone (it may need over 1 GB): `"$T/run-built.sh" ceiling <overlay> <minutes> mounted_store a_workbook_at_the_edit_ceiling --ignored --nocapture`. It opens the largest workbook edits are admitted against, encodes, stores and reopens it, and must be green with no refusal. It prints cells and MiB (`CEILING ...`): copy them here.
- If red: either the edit limit (`XLSX_EDIT_MEMORY_BYTES`) goes below what can be stored, or the open path (store initialization runtime) and the pack query (`plugin-app-impl`) become fallible in the same landing.

## Frozen build overlay

While `xlsx-next` is frozen (no rsync from live), every file that lands in the live tree must also be copied into `/Users/ueli/.l/3f08/xlsx-next`. Missed once on 2026-12-23: four `feat-fallback` files (plugin `🗃️document/🦀️.rs`, `📥️paged-parent.rs`, `🏪️store/🚪️io/🦀️.rs`, XLSX binary snapshot), so `whole_pack_reopen` did not compile.

## Maximum size (ceiling law, build 10:49): RED

- A workbook at the edit ceiling: 616,416 numeric cells, memory estimate 378 MiB, XML 19.9 MiB, pack 17.3 MiB (18,155,495 bytes). It encodes and is refused on load: `plugin.document-load.too-large`, "archive exceeds its declared byte bound" (18,155,737 > 16,777,216).
- The bound is `semio_os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES` = 16 MiB (document load, sync actor, mailbox). The pack holds the binary parts as they are and the history adds to the archive, so the edit admission (memory estimate only) lets a workbook grow past what reopens. Not covered by making a call fallible.

## Archive ceiling: what 64 MiB would need (read, nothing built)

Verdict: not a change of constants plus checks. Nothing was built (`P/feat-archive-bound` does not exist).

Is the archive held in one piece? Partly. It travels in pages (shell ingress 64 KiB frames / 4 KiB pages, browser worker 64 KiB, cold pair 64 KiB, hub bootstrap, portable file, native folder read 4 KiB), but it is one `Vec<u8>` / `Uint8Array` in: encode and decode, the sync actor message and mailbox, the browser folder writer and its held copy, the kept document of an undoable load, and the whole-pack receiver that XLSX reopens through.

Paths are under `🧰️framework/`, `OS` = `🛍️products/💻️os/🔨️modules`.

| Place | Depends on | Held | At 64 MiB |
| --- | --- | --- | --- |
| `OS/📡️spr/🧵️channel/📦️archive/🧬️schema` (+ TS `🔨️modules/🪢️wire-contracts`) | the constant, encode / decode refusal | whole | constant |
| `.../📦️archive/🧭️reopen-route` | contiguous reopen = constant / 4 | whole below it | would become one 16 MiB uncancellable step: give it its own 4 MiB constant |
| `OS/🔌️plugin/🗃️document/🗄️document-archive-load/📥️whole-pack.rs` | refuses `length x paged_snapshot_expansion > 448 MiB`; XLSX declares 18 | whole Pack, then whole decode | **blocker**: XLSX above 24.8 MiB saves but cannot reopen. Needs a content-aware estimate (`XlsxSizes`: file x2 + binary + xml x18) or a stepped receiver |
| `.../📥️paged-parent.rs` | `PackLimits` = constant, constant x expansion | paged source | follows |
| `.../🗄️document-archive-load/🦀️.rs` | history limits (file, records = constant / 11), 2x allocation | parent SPR whole | follows; 128 MiB allocation ceiling to check against wasm |
| `.../🧵️instance/.../🚪️ingress` (genesis), `🏃️run/.../generation` | byte sum check | whole | follows |
| `OS/🏪️store/🔄️sync` actor message, `📬️artifact-mailbox` (constant + 64 KiB) | size check, byte budget | whole, one message | follows; one queued archive then holds 64 MiB |
| `OS/🏪️store/🚪️io/📝️text/📥️kept-document` | inflate limit = constant; previous document kept compressed in the SPR | whole, deflate in one call | follows, but compression blocks, and kept + new document share the ceiling |
| `OS/🏪️store/👷️worker` folder write, `🧊️cold-pair` (TS) | constant | whole, plus a held copy for equality | follows (2 x 64 MiB in the worker) |
| `🔨️modules/🎠️kernel/📥️cold-pair`, `🔨️modules/🎭️actor/📥️cold-pair` (Rust + TS), `OS/🔌️plugin/⚛️reactor/📥️cold-pair` | **own** constants: 16 MiB, 256 pages of 64 KiB | paged, reserved whole | constants: 64 MiB, 1,024 pages; without it a hub document above 16 MiB does not open |
| `.../📎️local-folders/📥️restore.rs` | **own** constant: 8 MiB | paged read | constant. Already below the 16 MiB ceiling today: a native desktop folder document between 8 and 16 MiB saves and does not restore on native startup (defect by reading, not run; fix in this landing) |
| `📺️renderer` wgpu document effect, ShellHost transfer / backbone, `🧱️worker-wire`, `📦️portable`, dev folder mirror | constant | whole (portable and worker-wire paged) | follows |
| `🔨️modules/📡️replication` bootstrap | own 64 MiB, 16,384 chunks | chunked | already enough |
| hub server | no archive constant (events only); `DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES` = 256 KiB per operation, batch 1 MiB | per event | independent of the ceiling, but a photo above 256 KiB does not sync as one mutation (to be proven by a law) |
| fixtures | `📦️large-archive` `ceiling`, `🧭️reopen-route` `authority` / `contiguousMaximum` | - | update by hand with the constants |

Wasm memory at 64 MiB: reopen holds the ingress pages, the collected Pack and the snapshot at once; save holds snapshot, Pack, archive and (for loads) the deflate output. Estimate, not measured: with binary-dominated workbooks about 250 to 350 MiB of 512; with XML-dominated ones the XLSX admission (448 MiB) already refuses first. No law has measured it.

Recommendation: do 64 MiB as one framework change in the second landing, in this order: (1) content-aware reopen estimate (without it the raise loses documents), (2) the cold pair and native folder constants derived from `DOCUMENT_ARCHIVE_MAXIMUM_BYTES` instead of repeated, (3) the contiguous threshold as its own constant, (4) raise, fixtures, and the ceiling law with a photo-heavy workbook (reopen through the paged route) with its peak memory recorded. Fix the 8 MiB native folder limit already in this landing. Media blobs remain the real answer: photos then leave the archive.

## One bound on every open path (stage `P/feat-restore-bound`, over live, lands with feat-fallback-2; not compiled)

Own limits found and replaced by `DOCUMENT_ARCHIVE_MAXIMUM_BYTES` (16 MiB): native folder restore (`📎️local-folders/📥️restore.rs`, 8 MiB), the reactor's folder ingress (`🚪️lifetime/📥️folder-load.rs`, 8 MiB archive and Pack, 4 MiB SPR), the MCP hub pair (`🧩️pair`, 4 MiB verified, 8 MiB cache). Laws at 12 MiB: shell restore (bytes checked by Bun's SHA-256) and reactor ingress admission.

Left: cold pair has its own constant of the same value (kernel and actor crates sit below the constant; derive with the 64 MiB work); backbone genesis message 4 MiB is not used to open a document (hot transport refuses genesis). Memory at 16 MiB on native: fine, the reopen estimate is at most 16 MiB x 18 = 288 MiB of the 448 MiB admitted.

## History is unbounded (found 2026-12-23)

The archive is the genesis snapshot plus the whole event log; nothing folds history, so a small document outgrows 16 MiB by being edited (a 700 KB picture costs about 0.93 MiB per insert or replace). Past the bound edits are accepted and no longer stored. Stopgap: stage `P/feat-history-fold` (notice "archive-capacity", closing asks; TS laws green, Rust not compiled). Fold (B): pure generic fold (pack, spr) -> (new genesis, tail), trigger and atomic verified switch, undo end stated in the UI; multi-user fold point as a hub event (design). Growth law: `history-growth.rs` (numbers pending).

## Landing preparation (2026-12-23, about 14:05; live read only, nothing applied)

`P` = `/private/tmp/claude-501/s/120007659144/scratchpad/features-large`.

### 1. Files that moved in live

- Now: none (`P/landing-check.py` exits 0). Merged three ways today without conflicts, all others' work: framework plugin crate (`reactor/turn/event-dispatch`, `reactor/runtime/exchange/plugin-exchange`, `instance/plugin-app-impl` twice, the crate root, `instance/render/staging/interaction`), grid window main, editor unit laws, wgpu chrome-overlay laws. No real conflict so far.
- Repeat: `python3 P/landing-merge.py` (merges what is trivial, logs to `P/landing-merge.log`, leaves conflicts); a background run repeats it hourly while the preparing session lives.

### 2. Live web shell

- The two reported breakages are gone in live: `ShellHost/🌉️agent-artifact-route/📖️guest-calls` exists, `windowUiBodiesV1` and `agentDispatchAnswerV1` are exported.
- `bun build` of `ShellHost/🟦️.tsx` on live resolves every module and export (Vite-only `?raw`/`?url` imports and `node:` kept external). That is a static check, not a start: nobody has started the live shell for this.
- The landing needs nothing further of it. It does need descriptors at the current channel (below), else no playground boots.

### 3. App channel and descriptors

- Live channel: 26 (`🧾️app-channel/🔢️request-sequence/🟦️.ts`). Committed descriptors: 73 state 25, 2 state 26 (among them `stdio-media`). All other stdio descriptors (`stdio`, office, pdf, cad, text, bim, mesh, semio, image, binary) state 25, as do flow, process, cad, playbook, imperative, sourcing and the hub ones (blockers g1-m16-636, -638).
- Plan, after the apply and a green native component build, from the repository root:
  - `repo run workspace:components -- describe stdio stdio-office` (writes the committed pairs; ids as `components describe --help` lists them, add `--profile release` for the release pair)
  - then the catalog is regenerated by the run that boots the playground (`📇️registry/🩹️readmission`).
  - `describe --all` would re-describe every owner's plugin; that is not ours to land. Their owners are told through the two blockers.
- The XLSX prototype component has no committed descriptor of its own; the browser runs used a catalog kept from 22 December.
- Not run: `describe` builds components and was not started while others build.

### 4. Apply order (dry run done)

- Script: `P/landing-apply.py ROOT [--check] [--plan DIR] [--live]`. Checks every base, writes new files, then changed, then deletes, in sets of at most 250, restores on any failure. The live tree is written only with `--live`. Never `repo land batch --dry-run`: it applies.
- Dry run on a copy of the touched live files: 801 new, 693 changed, 266 deletes in 9 sets, 1,760 paths applied, 0 differing afterwards; `--check` on live: nothing refused. Path lists per set in `P/landing-plan/`.
- Claims: before set N, `repo claim add <the paths of set-N> --agent=<applier> --note="XLSX landing set N"` (MCP `claim_add`, at most 256 per call); after the whole apply and its check, `repo claim release <paths> --fixed --agent=<applier>`. A refused claim names the holder: stop, do not write that set.
- Emptied directories of deleted files stay; remove them by hand.

### 5. Laws the approval table requires

Latest result in any `🗑️generated/laws-*.log` (a result older than the last change of the code under it does not count; the logs do not say which change that was). Generated from the table in `review-data-safety-1223.md` plus the five laws a29f named afterwards.

| approval | law | before this base (not counted) | on the base of 19:50 | missing |
| --- | --- | --- | --- | --- |
| Save scrub (shared strings, pivot caches) | `inline_text_preserves_whitespace_in_each_conformance_class` | green (laws-B4.log, 14:51) |  | run |
| Save scrub (shared strings, pivot caches) | `cell_mutations_encode_escaped_text_in_each_conformance_class` | green (laws-B4.log, 14:51) |  | run |
| Save scrub (shared strings, pivot caches) | `no_saved_workbook_changes_the_text_of_a_cell` | green (laws-B4.log, 14:51) |  | run |
| Save scrub (shared strings, pivot caches) | `text_of_a_removed_sheet_and_of_an_overwritten_cell_is_nowhere_in_the_saved_file_until_undo` | green (laws-A4.log, 13:52) |  | run |
| Save scrub (shared strings, pivot caches) | `a_cell_wrapped_in_alternate_content_keeps_its_text` | green (laws-A4.log, 13:52) |  | run |
| Save scrub (shared strings, pivot caches) | `a_pivot_cache_a_slicer_still_names_stays_when_the_sheet_of_its_table_is_removed` | green (laws-A4.log, 13:52) |  | run |
| Export filter, duplicate revival, deleted-sheet parts | `a_removed_sheet_takes_its_own_pictures_charts_and_comments_out_of_the_file_and_undo_brings_them_back` | green (laws-A4.log, 13:52) |  | run |
| Export filter, duplicate revival, deleted-sheet parts | `a_removal_and_a_duplication_of_the_same_sheet_keep_what_the_copy_shows_in_either_order` | green (laws-A4.log, 13:52) |  | run |
| Export filter, duplicate revival, deleted-sheet parts | `a_sheet_whose_drawing_names_a_missing_picture_can_still_be_duplicated` | green (laws-A4.log, 13:52) |  | run |
| Export filter, duplicate revival, deleted-sheet parts | `a_deletion_and_a_duplication_of_the_same_picture_keep_it_in_the_file_in_either_order` | green (laws-A4.log, 13:52) |  | run |
| Export filter, duplicate revival, deleted-sheet parts | `a_saved_file_keeps_every_part_an_opened_file_carries_whatever_its_casing_or_reach` | green (laws-A4.log, 13:52) |  | run |
| Export filter, duplicate revival, deleted-sheet parts | `a_large_loaded_picture_is_deleted_in_one_small_operation_that_undo_brings_back_and_no_file_keeps` | green (laws-A4.log, 13:52) |  | run |
| Export filter, duplicate revival, deleted-sheet parts | `a_replacement_is_all_or_nothing` | green (laws-A4.log, 13:52) |  | run |
| Export filter, duplicate revival, deleted-sheet parts | `deleting_the_sheet_of_a_large_picture_needs_no_bytes_for_undo` | red (laws-A4.log, 13:52) |  | run |
| Growth bounds and admission | `the_real_growth_of_bounded_gestures_never_exceeds_their_bounds` | green (laws-ap1920-2.log, 19:55) |  | run |
| Growth bounds and admission | `typing_over_a_shared_formula_master_stays_within_its_bound` | green (laws-u1.log, 11:14) |  | run |
| Growth bounds and admission | `a_cell_entry_and_a_paste_past_the_ceiling_change_nothing_and_saving_still_works` | green (laws-A2.log, 12:43) |  | run |
| Growth bounds and admission | `a_sheet_duplicate_past_the_ceiling_changes_nothing` | green (laws-A2.log, 12:43) |  | run |
| Recalculation driver and refused calculation | `a_refused_calculation_leaves_no_result_silently_old` | green (laws-b1.log, 12:04) |  | run |
| Recalculation driver and refused calculation | `a_range_read_defers_all_its_uncalculated_cells_at_once` | green (laws-c6.log, 09:41) |  | run |
| Arrays (clipping, UNIQUE, limits, large-array undo) | `a_product_of_whole_columns_is_calculated` | green (laws-c6.log, 09:41) |  | run |
| Arrays (clipping, UNIQUE, limits, large-array undo) | `whole_column_arguments_give_the_results_of_the_filled_rows` | green (laws-c6.log, 09:41) |  | run |
| Arrays (clipping, UNIQUE, limits, large-array undo) | `filter_sort_unique_fixture_evaluates_bounded_array_owners` | green (laws-A4.log, 13:52) |  | run |
| Arrays (clipping, UNIQUE, limits, large-array undo) | `unique_case_folding_and_filter_error_preservation` | green (laws-A4.log, 13:52) |  | run |
| Arrays (clipping, UNIQUE, limits, large-array undo) | `a_spill_past_the_gesture_budget_is_typed_saved_and_reopened` | red (laws-t-spill.log, 19:24) |  | run |
| Arrays (clipping, UNIQUE, limits, large-array undo) | `a_large_spill_is_resized_by_one_source_edit_and_undone` | red (laws-A3.log, 14:52) |  | run |
| Circular components | `circular_cells_and_their_values_do_not_depend_on_where_a_cycle_is_entered` | green (laws-A4.log, 13:52) |  | run |
| Circular components | `cycles_of_any_size_and_number_iterate_on_a_small_stack` | green (laws-c6.log, 09:41) |  | run |
| Circular components | `circular_references_are_named_or_iterated` | green (laws-A4.log, 13:52) |  | run |
| Codec growth, XML and OPC (aafa) | `an_entry_typed_as_a_large_workbook_opens_reaches_its_dependents_in_one_undo_step` | green (laws-A2.log, 12:43) |  | run |
| Fifth round: export receipt | `a_natural_export_is_counted_cancellable_at_every_boundary_and_keeps_unchanged_parts` | red (laws-A2.log, 12:43) |  | run |
| Stage feat-fallback-2 mounted | `large_workbook_shell_archive_keeps_original_pages_through_instance_close` | green (laws-sh1.log, 13:36) |  | run |
| Stage feat-fallback-2 mounted | `wide_shared_strings_use_original_close_authority` | green (laws-sh1.log, 13:36) |  | run |
| Fifth round: reload close | `mounted_array_edit_requests_calculation_and_reopens` | red (laws-ap1920-4.log, 19:56) |  | run |
| Fifth round: array stage | `a_plain_formula_of_a_file_keeps_its_result` | green (laws-A4.log, 13:52) |  | run |
| Fifth round: array stage | `every_readable_formula_is_entered_as_an_array_with_its_value_or_its_error` | green (laws-u1.log, 11:14) |  | run |
| Fifth round: validation and row cache | `a_reader_of_an_input_without_a_stored_result_has_no_inputs_revision` | green (laws-b1.log, 12:04) |  | run |
| Fifth round: validation and row cache | `formulas_without_a_stored_result_are_calculated_before_aggregating` | green (laws-A4.log, 13:52) |  | run |
| Paste bound by wire bytes (aafa) | `a_mounted_dense_cut_changes_nothing_until_its_paste_moves_the_cells_in_one_edit` | green (laws-A2.log, 12:43) |  | run |
| Paste bound by wire bytes (aafa) | `a_large_paste_is_counted_and_cancellable_at_every_turn_and_one_undo_step` | green (laws-A2.log, 12:43) |  | run |
| One item per turn (aafa) | `mounted_xlsx_relationship_publication_reopens` | green (laws-A2.log, 12:43) |  | run |
| One item per turn (aafa) | `mounted_xlsx_calculation_properties_reopen` | red (laws-ap1920-5.log, 19:56) |  | run |
| Failed encode refused (aafa, helper only) | `a_document_past_the_pack_ceiling_is_refused_in_both_languages_without_a_panic` | not ignored; framework unit test, so no XLSX suite runs it: `repo cargo test -p semio-plugin-decl-natural-file-media --lib -- a_document_past_the_pack_ceiling` |  | run |
| feat-fallback (agreed 09:30, log fallback-3.log) | `a_text_artifact_reopens_from_its_pages` | green (laws-B4.log, 14:51) |  | run |
| feat-fallback (agreed 09:30, log fallback-3.log) | `a_binary_artifact_reopens_from_its_pages` | green (laws-B4.log, 14:51) |  | run |
| feat-fallback (agreed 09:30, log fallback-3.log) | `a_zip_artifact_reopens_from_its_pages` | green (laws-B4.log, 14:51) |  | run |
| feat-fallback (agreed 09:30, log fallback-3.log) | `an_xml_artifact_reopens_from_its_pages` | green (laws-B4.log, 14:51) |  | run |
| feat-fallback (agreed 09:30, log fallback-3.log) | `a_workbook_reopens_from_its_pages` | green (laws-B4.log, 14:51) |  | run |
| Typed entries across a replaced document | `entries.test.ts`, `retirement.test.ts` | author reports 35 passing; not in laws-*.log |  | see state |
| A failed encode never panics anywhere in the product (not approved; deferred to the stage after landing) | none exists | condition asked for now: a law that the largest admitted workbook opens and encodes |  | see state |
| Fifth round: ordered command queue (agreed after the dialog fix) | `commands.test.ts`, `entries.test.ts` | author reports 45 passing; not run by me |  | see state |
| Fifth round: sort and filter of unstored formulas | fixed in the code (`calculated_kinds` in sort and filter); laws `sorting_and_filtering_formulas_without_stored_results_decide_by_what_they_calculate_to` and `sorting_and_filtering_formulas_do_not_depend_on_whether_their_results_are_stored` (absent / present / outdated; oracle pandas + openpyxl: 0 differences) | not yet run |  | run |
| Stage history-fold A (agreed after race fix) | archive-capacity, native sync, history-growth laws | not run |  | see state |
| Stage feat-fallback-2 with whole-pack.rs 11:35 (agreed) | 8 `whole_pack_reopen` laws, two shell archive laws | green (laws-fb7, laws-fb8) |  | see state |
| feat-history-split cut rules and Load handling | split laws incl. an_import_after_the_cut_keeps_its_way_back | not run (not compiled) |  | run |
| features-large deletion admission and namedStrings (agreed) | what_takes_away_is_admitted_with_no_memory_free, a_cell_is_cleared_undone_and_redone_with_no_memory_free, what_does_not_fit_in_the_free_memory_is_refused, growth_stops_at_the_ceiling_and_saving_still_works, removed_text_stays_out_of_the_file_after_a_reload | red (laws-B4.log, 14:51) |  | run |
| feat-fallback-4 read-back and save shortcuts (agreed) | a_read_back_of_held_events_parses_no_pair_and_heals_damage, 8 whole_pack_reopen, both shell archive laws | not run on this change |  | run |
| Memory admission and stored named strings (a29f, after the table) | `what_takes_away_is_admitted_with_no_memory_free` | no result in any laws-*.log |  | run |
| Memory admission and stored named strings (a29f, after the table) | `a_cell_is_cleared_undone_and_redone_with_no_memory_free` | green (laws-ap1920-3.log, 19:55) |  | run |
| Memory admission and stored named strings (a29f, after the table) | `what_does_not_fit_in_the_free_memory_is_refused` | no result in any laws-*.log |  | run |
| Memory admission and stored named strings (a29f, after the table) | `growth_stops_at_the_ceiling_and_saving_still_works` | red (laws-B4.log, 14:51) |  | run |
| Memory admission and stored named strings (a29f, after the table) | `removed_text_stays_out_of_the_file_after_a_reload` | no result in any laws-*.log |  | run |
| Compare-and-append for archives (a29f, both sides; counts when green) | `🧷️folder-archive-conflict/🟦️.test.ts` (8 laws, store worker) |  |  | run on this base |
| Compare-and-append for archives (a29f, both sides; counts when green) | `📇️archive-compare-and-append/🟦️.test.ts` (corpus and writer interleavings, dev server) |  |  | run on this base |
| Compare-and-append for archives (a29f, both sides; counts when green) | `🗄️folder-hub-durability/🟦️.ts` (7 laws, store worker) |  |  | run on this base |
| Compare-and-append for archives (a29f, both sides; counts when green) | `an_archive_is_appended_only_over_the_one_it_is_built_on` (with the `💾️durability` laws of the native store) |  |  | run on this base |
| Compare-and-append for archives (a29f, both sides; counts when green) | `🧰️wait-helpers-and-folder-external-edit` (native actor laws of folder external edits) |  |  | run on this base |

Also required, not laws of that table: the memory-admission browser checklist above, the type check (0 new of this work; 2 new in `parked-width.test.tsx`, another author's), and the descriptors of section 3.
