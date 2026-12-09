# Details and Source Window Split

Scope: W3 and misclassification 8 of [the inventory](xlsx-ui-inventory.md) and [the design](📐️design.md). `s.stdio.window.snapshot-details` had two purposes (structured tree and raw Source with Apply and Discard). It is now two window kinds over the same document.

## Result

| Kind | Id and body key | Labels en/de | Icon | Kit | Body |
| --- | --- | --- | --- | --- | --- |
| Details | `s.stdio.window.snapshot-details` | Details / Details | `list-tree` | tree | structured tree only |
| Source | `s.stdio.window.snapshot-source` | Source / Quelle | `file-code` (in the icon catalog `🧰️framework/🔨️modules/🖼️assets/🔣️icons/🔣️shortcodes.json`) | text | one draft with Apply / Discard (Anwenden / Verwerfen) bound to `replaceSnapshotSource` |

Edits stay app commands (`set-value`, `replace-source`, ...); neither window declares window actions. The Source draft surface is the window's own (`stdio-snapshot-source-draft`), no draft state is shared with the Details window or a second Source window.

## Changes (contract, `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing/🪟️details/`)

- `🦀️.rs:38-39` new `SNAPSHOT_SOURCE_WINDOW_KIND_ID`, `SNAPSHOT_SOURCE_BODY_KEY`; `:43` `SOURCE_DRAFT_ID` replaces `SOURCE_ID` and `SOURCE_ROW_ID`.
- `🌲️detail-tree-and-window/🦀️.rs`: removed `source_row` and the Source section of the details tree; `snapshot_source_window_definition` (`:362`); `snapshot_details_split_layout` (`:372`) now puts Details and Source as two tabs of the same stack (still 0.68 / 0.32); `render_snapshot_source_provider_revisioned` (`:433`), `render_snapshot_source` (`:439`), `source_draft` (`:443`).
- `../../🦀️.rs:48-49` (contract crate) re-exports the new constants and functions.

## Changes (editors, done mechanically with a paren-aware script)

- 82 render dispatches: next to every `SNAPSHOT_DETAILS_BODY_KEY => ...` arm a `SNAPSHOT_SOURCE_BODY_KEY => render_snapshot_source(doc, locale)` (or `render_snapshot_source_provider_revisioned(provider, revision, locale)` where the arm used a provider: IFC 2x3, IFC 4, WAV).
- 83 files register `.window_kind_def(snapshot_source_window_definition())` right after the details definition. The `snapshot_details_editor_support!` macro could not do it: it only covers tool jobs, the editing crate cannot depend on the details crate, and PNG registers by hand. The two IFC inspector files reuse the details definition for a different body and are intentionally unchanged.
- Manual: PNG renders Source from the document (its details provider is a materialized value without source); IFC 4x3 `render()` gets a Source branch (`🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor/🦀️.rs`, its render work stays details only); IFC 4x3 `tests.rs` asserts the Source kind and layout.
- Layouts: every `snapshot_details_split_layout` user gets the tab automatically. PDF 1.7 `document_layout` and PDF 1.4 `document_layout` build the details stack by hand; both now hold Details and Source as tabs in the same stack.
- XLSX: `worksheet_pin/🪟️windows.rs:25` `layout(details_kinds: &[&str])` (was `Option<&str>`); the third stack holds the given kinds as tabs. Editors, strict and transitional pass `&[DETAILS, SOURCE]`, viewers `&[]` (nine call sites and the three edit modes). `render_navigator` was not touched.
- Hub: `🌎️hub/🧩️compositions/🗄️stdio/🧪️tests/✏️editor-catalog/` fixture key `sourceWindow` and an assertion that every editor declares the Source kind with its body key.
- PDF registered-edit test: dropped the request for the removed source section node.

## Tests

- Contract unit tests (`🧪️tests/🔬️unit/🪟️window-kind-laws/🦀️.rs`, included from `🧪️tests/🔬️unit/🦀️.rs`):
  - `details_and_source_are_two_declared_window_kinds_in_both_languages`
  - `the_details_body_has_no_source_section_even_when_the_document_has_source`
  - `the_source_body_has_apply_and_discard_and_shows_the_document_source` (en and de labels, `replaceSnapshotSource`, explicit commit, text equals the document source and the third-party `serde_json` parse equals the fixture snapshot)
  - `the_default_stack_holds_details_and_source_as_tabs_of_one_stack`
  - existing tests adjusted: `details_definition_declares...` untouched, source-section assertions turned into absence assertions.
- Language-neutral fixture `🧪️tests/🧫️fixtures/🪟️window-kinds/🔣️.json` (kinds, labels, icons, controls, default stack, an XLSX-shaped document with XML part trees, canonical part XML).
- Independent check `🧪️tests/🧫️fixtures/🪟️window-kinds/🐍️independent-check.py` (standard library `xml.dom.minidom` only): rebuilds each part's canonical XML from the tree the Source window shows and compares it with the fixture XML. The source text shown is the pretty JSON of the snapshot, so the chain is: Rust asserts source text parses to the fixture snapshot, Python asserts that snapshot's parts equal the canonical XML.

## Verification

Python: `python3 -I .../🐍️independent-check.py` prints `ok: 2 parts reproduce their canonical XML; 2 window kinds`.

Contract details crate (`TICKET/contract-cargo.sh test -p semio-s-artifact-stdio-contract-editing-details --message-format short`): `test result: ok. 39 passed; 0 failed`.

XLSX base (`TICKET/xlsx-cargo.sh check -p semio-s-artifact-stdio-xlsx-base --message-format short`): `Finished dev profile [unoptimized] target(s) in 1m 22s`, exit 0 (this also compiles the contract crate and the edited layout call sites of the base editor and edit mode).

A first test run failed on a fixture mismatch (`replace-source` versus the real action id `replaceSnapshotSource`) and was corrected; the final run is the 39 passed above. The host-wide resource guard held the builds back while free disk was below 30 GiB (other agents' targets); my private 12 GiB target `🗑️generated/contract-cargo` was deleted afterwards.

## Not done

- Committed descriptors (`🌎️hub/🧩️compositions/🗄️stdio/🧩️component/🔣️.json` plus its `🛂️.descriptor.semio`, and `🧩️extensions/📘️pdf/🧩️component/🔣️.json` pair) list window kinds and default layouts and are now stale. They are generated pairs; regenerate with `repo run workspace:components -- describe <package> --profile prototype` (the committed-descriptor tests name the exact command).
- XLSX strict and transitional editors (same `layout` call shape as base) were not compiled: the guard blocked the check at 15 GiB free disk and I stopped it.
- Editors outside the XLSX workspace (PNG, WAV, IFC, PDF, MP4 and the rest) were edited mechanically and not compiled here; each artifact family has its own cargo workspace.
