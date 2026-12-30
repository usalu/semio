# Slice C: heavy pages in pieces

Patch: `3c-pdf-heavy-pages-in-pieces.patch` (live + `wave4.patch` + 1 + 2 + `3a-v2` + this).
If 3b lands first, use `3c-after-3b-pdf-heavy-pages-in-pieces.patch` instead (live + wave4 + 1 + 2 + 3a-v2 + 3b + this). Apply one of the two, never both.
It was resolved against the 3b file with SHA-1 `a889e8c80d4f6e8265c8f5267bf0c7b2ab4146cf`; if 3b changes, redo the merge.

No new operation, no new kind, no new tag.

## How it works
- Marker: `/SemioPending {Length, Digest}` in `page.extra` (operator count, SHA-256 of the program's canonical JSON), set and removed by `set-page-attributes`. Removing the mark is refused unless length and digest match.
- Insert, duplicate, import: append the bare marked page at the END, fill the program in runs of 110,000 bytes of canonical JSON, add annotations one by one, unmark, then `move-page` into place.
- Delete, replace: `move-page` to the end, mark, run the other operations of the edit (retargeting links, bookmarks, labels, forms), then cut annotations and program from the end and `remove-page`.
- A marked page therefore stands last, and leaving it out changes no other page's index. `move-page` refuses to move a marked page away from the end.
- `set-page-content` with empty `base` and `result` fills or empties a marked page only, without digests. Without this every run would hash the whole program (quadratic).
- `PdfSnapshot::without_unfinished_pages` is applied at: page, view-controls, thumbnail, text-layer and panel rendering (editor and viewer), object topology, page actions (incl. export and print), view, presence and pointer work, read-only verbs, authoring, export and compare work, and the encoder. Native save declines and signing refuses with slice A's notices.
- Way out for a page left marked: the thumbnail strip shows "Remove unfinished pages (n)" / "Unfertige Seiten entfernen (n)" (`edit-pages`, `remove-unfinished`), itself in pieces and undoable.

## Where the plan did not hold
1. "Splices of about 110 KB" is not possible with `set-page-content` as it was: each write hashes the whole program two to three times (fixed by the empty-digest form above).
2. "Mark first" alone leaves a hidden page in the MIDDLE, and then every index the editor computes on the shown pages is wrong for the pages behind it. Hence the move to the end.
3. Content splices do not cover annotations; they travel one by one.
4. The splices address pages by index. A marked page has no identity, so concurrent heavy edits can collide; the digest check then keeps the page marked.

## Cases
Nothing is compiled or run. "Yes" means: written and reviewed by reading, with a native test where named.

| Case | Works | Limit | Notice |
| --- | --- | --- | --- |
| delete a page of 206 KB, 1 MB, 3 MB; one undo, redo | yes; test `heavy_pages_are_removed_duplicated_and_imported_undone_and_redone` | see limits below | none |
| duplicate, import such a page | yes; same test (mutation level), `a_heavy_page_travels_in_pieces_through_the_page_actions` (page actions) | same | none |
| replace a heavy page | inferred; no test | old and new travel in one edit, so about half the size | none |
| delete several heavy pages at once | yes; corpus case `remove-two-of-four` | sum of the pages counts against the edit limit | none |
| torn prefix at every cut point (insert, delete, their undo) | yes: whole pages only, staying pages in order | peers only | hidden; strip row |
| export of a torn state | yes; `a_document_with_an_unfinished_page_exports_the_bytes_of_one_without_it` (206 KB) | | none, page left out |
| native save, signing with a marked page | declines, refuses | | `stdio.pdf.save-declined-incomplete`, `stdio.pdf.sign-incomplete` (EN/DE) |
| delete a page left marked for good | yes; `an_unfinished_page_stays_unfinished_until_whole_and_can_be_removed` | | strip row (EN/DE) |
| one operator or one annotation above about 250 KiB (inline picture, huge text array) | refused | single operation bound | `mutation.too-large` |
| heavy `extra`, transition or action entries on a page | refused | not split | `mutation.too-large` |
| large change on a page that stays (delete almost everything, replace all on one page) | refused as before | only whole-page travel is split | `mutation.too-large` |
| program above about 5 MB | unknown, expected to fail | 16 MiB canonical edit (estimate: JSON is about 2.5 times the program) | not traced |

## Undo, order, references
- The inverse operations restore the snapshot exactly: program, annotations, page order, attributes (asserted by equality in the written tests).
- Links, bookmarks, named destinations, labels, open action and form widgets are retargeted by the existing operations of the same edit, so one undo restores them. No test combines them with a HEAVY page.
- Torn delete in a peer: retargeting runs right after the two small move and mark operations. Between the move and the retargeting, links behind the page are off by one, as for any page delete today.

## Proved, inferred, not checked
Proved: the patches apply in order on copies of the live files; the Python list-model oracle accepts the 7 corpus cases (it checks the listed operations, not the Rust code); brackets balance.

Inferred: that it compiles; that per-run application stays fast enough (apply rebuilds the program once per run); that every operation plus inverse stays under 255 KiB (asserted by the tests, not run).

Not checked:
- No Rust parse (rustfmt is not installed), compile or test run; no browser.
- That the store commits all operations of one edit at once (taken from the task).
- The browser burst: a 1 to 3 MB page produces several MB of messages in one turn, while `LIMIT.md` names about 1 MiB unacknowledged (host retention 1 MiB, 64 messages). This is the biggest risk for the running app.
- Cutting the pages (`in_pieces`) serializes them in one turn, without progress or cancel.
- History budget of 64 MiB with several heavy edits.
- The data inspectors (artifact tree, details pane, source view, agent reads of the raw snapshot) still show a marked page.
- Redaction and hidden-information removal work, image placement by an agent, and the encoder's redaction decline still look at the raw page list.
- Concurrent heavy edits from two peers beyond what the refusals above cover.
- A foreign file whose page dictionary already holds `/SemioPending` in this shape opens with that page hidden.

## After merging
Regenerate the schema catalog (the `set-page-content` schema descriptions changed).

## Files (3c)
Under the PDF 1.7 base subset: `🧬️schema/📸️snapshot` (`🦀️.rs`, page model, object model), `🧬️schema/🧬️mutations` (`🦀️.rs`, `✏️set-page-content` + schema, `🧷️set-page-attributes`, `🔀️move-page`, `🧵️append-stream-bytes` one line, unit tests, `📄️page-pieces.json`, `📜️page-pieces-oracle.py`), `🚪️io/📤️export/🧬️encode-and-reconcile`, `✏️editor` (`💾️native-save/🧱️program.rs`, signing, `🎬️actions`, `✍️authoring` + its test, `📤️export`, `🆚️compare`, `🖼️thumbnails`, `🫧️transient/🧵️work`, `🫧️transient/🔭️reader`).

Shared with 3b: `💾️native-save/🧱️program.rs`, `📤️export`, signing, `encode-and-reconcile`, `📸️snapshot/🦀️.rs`, `🧬️mutations/🦀️.rs` and its unit tests.
