# Page splices: storable edits on content-heavy pages

**FINAL** (marked 00:55, based on the live tree after the store change of 00:52:47): complete and parse-checked, not compiled.

Patch: `page-splices.patch` (40 files, `git apply` from the repo root; `git apply --check` passed on the live tree).

## Status

**Not compiled, no Rust test run.** Free disk was 7.7 to 8.4 GB against a floor of 8, so no cargo job was started.
Done: every changed `.rs` parses (`rustc -Z parse-crate-root-only`), every changed `.json` loads, the splice corpus passes fast-json-patch 7/7, and a Python port of the splice algorithm passed a random apply check (30 000 cases).
The size limits (under 4 KiB, under 256 KiB) are asserted by new Rust tests and are unmeasured.

After merging:
1. Compile and run the tests of `set-page-content`, the mutations aggregate, the editor page crates and `mutate-pdf-1-7`.
2. Regenerate the schema catalog (`🔣️schema-catalog.json`, `📓️schema-catalog.md`): the `set-page-content` hash changed and `set-page-attributes` is new. It was not hand-edited. One line was hand-added to the schema document index.
3. Run `node <set-page-content>/🧪️tests/🧫️fixtures/📜️oracle.mjs`.

## What changed

- `set-page-content` now carries `{index, base, result, splices:[{at, remove, insert}]}`. The inverse is the same shape with the removed operators. `base`/`result` are SHA-256 of the page program's canonical JSON. Splices are ascending runs over the base program; a run resynchronises on 3 equal operators, within a change of 512 operators (beyond that, one splice takes the rest).
- New `set-page-attributes` (tag 61, proto field 62, 62 kinds): transition, duration, thumbnail, metadata, structParents, group, additionalActions, extra. It replaces `ReplacePage` in page transition, page extras and link retargeting.
- Details pane: an edit inside one page now raises only the changed parts (`page_edits`: boxes, rotation, user unit, program splice, annotations, attributes), not `ReplacePage`.
- Annotation edits, rotation and boxes already had own operations.
- Replace all, stamps and watermarks: already one `SetPageContent` per page in one edit; each is now a small splice.

## Two concurrent editors

Same guarantee as before. A splice is applied only when the page program's digest equals `base`. If the page already equals `result`, it is a no-op. Otherwise it is refused with `mutation.target-mismatch` and the page is untouched. There is no rebase, so two edits of different objects on one page still conflict, as with the whole-program write.
`set-page-attributes` is last-write-wins over the eight attributes together. `ReplacePage` before it overwrote the whole page including the program, so this is strictly narrower.

## Still above 256 KiB (not addressed, read, not measured)

- Operations carrying a whole page: `ReplacePage` (merge-replace, blank page: the inverse holds the old page), `InsertPage` (merged or duplicated heavy page), `RemovePage` (inverse).
- A change that itself exceeds the bound: rewriting most of a heavy page (move everything), or pasting more than about 128 KiB.
- Whole edit total: the backbone batch decoder (`decode_document_backbone_envelopes_bounded`) caps all envelopes of one batch at 256 KiB (atomic group: 2 MiB). Per-page operations pass the per-operation limit; an edit over many hundred pages may still exceed the batch. This belongs to the store.

## Merging a 5 MB PDF today (out of scope, for the blob store)

One edit holds each carried object (images, font programs) in an `InsertObject`/`SetImage`/`SetFont` operation, each attachment in `SetEmbeddedFile`, and each added page whole in `InsertPage`. Any single image, font, attachment or page program above about 256 KiB (encoded) makes the edit unstorable, and the sum of all of them meets the batch bound. A 5 MB PDF is therefore expected to merge in memory and fail to store.
