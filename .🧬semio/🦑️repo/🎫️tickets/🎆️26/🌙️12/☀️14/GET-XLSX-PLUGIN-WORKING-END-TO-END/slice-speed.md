# Edit speed: one edit costs its cells, its dependents and the window

Stage `Z/speed` (`Z` = `/private/tmp/claude-501/s/738254330466/scratchpad`), made from integration-8. Shared files, merge notes, patches, manifests and locks: `Z/speed/registration.md`. Every file: `Z/speed/files.md`. **Nothing Rust was compiled or run.** The stage lands only together with `Z/xlsx-multi-user`.

## What is built
| Part | Before | Now |
|---|---|---|
| Child lists of XML elements (`XmlChildren`) | a `Vec`, copied whole with every snapshot | shared pages of up to 64 nodes; a clone copies one pointer, an edit copies one path; quoted, funded and retired in steps |
| Sheet facts (`vocabulary/📇️sheet-facts`) | cell index, used range, array areas and shared-string counts read from the whole sheet | summaries kept on the pages and folded again only for changed pages |
| Revisions | hash over the whole worksheet | per cell, area and row, over content only; format changes do not collide with typing (agreed with the multi-user session) |
| Recalculation (`🕸️dependencies`, new crate) | every formula of the workbook | dependency index kept with the workbook part; one edit visits its dependents, including names, tables, structured references, spills, 3-D references, `INDIRECT`/`OFFSET` and volatile formulas |
| Outdated results | could stay unnoticed after concurrent edits | marked in the file with `ca="1"`, value kept; calculated locally for display |
| Line inserts, deletes, sorts | read and calculated the whole workbook | shift the lines after them, calculate only what reads the area; line-step field for concurrent edits |
| Window | rebuilt cell texts, rules and layout | only changed rows and newly visible cells; rules and calculated values kept per instance, bounded |
| Values parsed from other parts (styles, theme, names, sheets, comments, drawings) | parsed per edit or render | parsed once per version of their part, kept on its pages |
| Calculation settings | 128 KiB copied without being declared | one funded edit; allocation declared |
| Clock | only cell edits had one | the reading of the starting invocation reaches copy, cut, paste, export, detail pane and shared documents in the browser |
| Saved, exported, copied, printed | the stored result | the displayed result; what cannot be calculated keeps the stored one and asks for full calculation on load |

Events stay the only truth: every derived value is built from the snapshot and can be rebuilt at any time. No CRDT.

## Laws
Random edits, undo and redo equal a rebuild from the re-parsed file; counting laws compare one edit at 1,000 and 100,000 cells. Work is counted, never timed. Independent oracles (Python, openpyxl, `fsum`) cover addresses, line contents, line steps, the reference visitor, dependencies, 16 review cases, exact sums and exports.

## Test targets
All of integration-8's `-p` list (`integration-8.md`, section with the package list), because every crate above XML is rebuilt. New or changed laws are in:

| Package | Targets |
|---|---|
| `semio-framework-value-equality` | `sequence_indexed` |
| `semio-s-artifact-stdio-xml-snapshot-document` | `--lib` (child list, digest, page values) |
| `semio-s-artifact-stdio-xlsx-base-dependencies` | `dependency_index_laws`, `--lib` |
| `semio-s-artifact-stdio-xlsx-base-vocabulary` | `sheet_facts_laws`, `worksheet_overlay_laws`, `worksheet_text_laws` |
| `semio-s-artifact-stdio-xlsx-base-inferences` | `worksheet_cursor_laws`, `--lib` |
| `semio-s-artifact-stdio-xlsx-base-model` | `central_diff_owner`, `--lib` |
| `semio-s-artifact-stdio-xlsx-base-numeric-batch` | `original_numeric_journal`, `original_numeric_receipt`, `original_numeric_lexeme` |
| `semio-s-artifact-stdio-xlsx-base-shared-formula` | `shared_formula_laws` |
| `semio-s-artifact-stdio-xlsx-base` | `performance_laws`, `line_step_laws`, `mutation_laws`, `array_mutation_laws`, `formula_mutation_laws`, `mounted_store`, `editor_laws` |
| `semio-s-artifact-stdio-xlsx` | `formula_cache_laws`, `array_mutation_laws`, `formula_mutation_laws` |
| `…-base-mutations`, `…-base-line-edit`, `…-base-cell-value`, `…-base-rules`, `…-base-clipboard` and the other editor crates | `--lib` |
| Word artifact | `owner_limit_tests` |
| framework plugin | `natural-file-reserved-job-laws`, `ops/media`, `surfaces/context-cursor` |

Also:
- TypeScript: `host-clock-shells-check` (new target of the React renderer package) and the `🧾️app-channel/🕰️host-clock` test.
- Exported files against openpyxl: run the shown-export law with `XLSX_SHOWN_DIR=<folder>`, then `compare.py check <folder>`.
- Benchmark, not a test, from `✏️s/🔌️plugins/🗄️stdio` (command not tried):

```bash
repo cargo --store=shared --configuration=release -- test --release -p semio-s-artifact-stdio-xlsx-base --test performance_laws -- --ignored --nocapture --test-threads=1 benchmark_edit_latency
```

## Checked so far
| Check | Result |
|---|---|
| rustfmt over all 371 staged Rust files | all parse; six notes about trailing spaces in two framework tests, all in lines that integration-8 has too |
| crates check over the composed stage | no dependency cycle; 18 findings: two name the line-identity crate of the multi-user stage, the others are older |
| `compile-rules-check.py` | one error: inferences at 4,268 of 4,000 lines; solved by the split in the multi-user stage |
| Python oracles | addresses, line contents, line steps, sheet facts, reference visitor, dependencies (8 states), review cases (16), exact sum, child list and the openpyxl comparison script agree with their fixtures |
| TypeScript | shell clock test 7 of 7 and host clock 16 of 16 on a scratch copy; `host-clock-shells-check` itself was not started |
| Path length | at most 170 characters |

## Unverified
- Everything a compiler or a test run would show: types, borrowing, macro output, allocation counts, all Rust laws, all timings.
- The target of at most 16 ms per edit; no benchmark has run.
- The effect in the app, in the browser and with two users.
- Some existing tests look as if they did not compile before this stage either: `XB/…/🧬️retained/🧪️tests/🔬️unit/🦀️.rs` (lines 13–167) and `🌳️tree/🟰️equal/🧪️tests` (`effect.rs`, `actual.rs`, `🦀️.rs`).
- The native clock tests check the functions that attach the reading, not each place that must use them.
- One existing check in `document-backbone-worker-wire` expects "hot byte limit" and gets "invalid format"; the file with this check was only changed in another place.

## Known limits
Cost:
- Volatile formulas (`NOW`, `RAND`, `INDIRECT`, `OFFSET`) and their dependents are visited on every recalculating edit.
- A `SUM` over a whole range reads that range; running totals (`SUM(A$1:A n)`) cost the square of their length when all are calculated.
- Rows without a number or in the wrong order in the file take a slow path; their row formats are read again on each open.
- One render passes all rows of custom height to the grid, because the grid takes the whole list.
- An edit inside the area of a conditional format evaluates the visible cells of that rule again.
- The status sum calculates cells without a stored result per slice of 20,000 cells and may read precedents more than once. One cell with very many precedents runs to its end inside its slice; cancelling takes effect afterwards. Changing that needs an evaluator that can pause.
- Binary parts of the file (images) are still copied on a commit.
Behaviour:
- A format edit, an undo or somebody else's edit brings no clock reading of its own: `NOW` keeps the time of the last calculating edit. After a refused edit, the next change from elsewhere takes over its reading.
- Two people who open the same workbook may see different `RAND` or `NOW` results until an edit stores one.
- `EXP`, `LN`, `SIN` may differ in the last digit between platforms.
- The format command no longer refuses because of an invalid value in another cell.
- Word counts the length of its lists and not their spare capacity; the old count refused valid documents.
Code:
- `…-xlsx-base-worksheet-edit` uses 98 % of its byte limit.
- Two copies in worksheet routes that nothing reaches are still undeclared (`sparse-swap.rs` `children_mut`, `successor_attributes_mut`).

## Reviews
Five independent read-only reviews, repeated until no blocking finding was left: `Z/speed/work/review-{port,core,recalculation,editing,window,clock}.md`.
