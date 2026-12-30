# References in verbatim content on write

State: `reference-translation.patch`, placed directly after `hardening.patch`. Not compiled, no test run (`BUILD-HOLD`). The defect is confirmed by reading the code only.

`B` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base`. Line numbers are those of the tree without the stack.

## Affected routes (before the patch)

| Route | Where | Defect |
| --- | --- | --- |
| Fresh lowering (export profile, no retained graph, redaction) | `B/🚪️io/📤️export/🧬️encode-and-reconcile/🦀️.rs:56-57` | objects renumbered from 1, verbatim entries and trailer extra copied unchanged |
| Regeneration | same file `:302-327` | kept objects rewritten, lowered verbatim entries not; numbers of removed objects stay dangling or are taken |
| Graft (also the appended save) | `B/🚪️io/📤️export/🪡️graft/🦀️.rs:99-101` | `adopt` retargets every number that coincides with a scratch number |
| Graft, raw entries | same file `:480`, `:508` | info and catalog extra enter as written; a missing number can be allocated |
| Streaming writer | `B/🚪️io/📤️export/🌊️streaming-and-builders/🦀️.rs:28,59,77,88` | same as fresh lowering |
| Appended save, grown font | `B/✏️editor/💾️native-save/🧷️increment.rs:426` | keeps the retained numbering; needed only the new mark removed |
| Merge, replace from PDF | `B/✏️editor/🖼️page/✍️authoring/🦀️.rs:1298`, `:1555`, `🧳️carry/🦀️.rs` | imported entries address another file; in the target they name the target's objects |
| Extract | `B/✏️editor/🖼️page/✍️authoring/🦀️.rs:1517,1534` | writes a graphless snapshot holding source numbers |
| Redaction | same file `:96` | fresh lowering; dropped objects' numbers reused |

The 1.4 writer is not affected: its page holds only width, height and text. `🧬️graph.rs` (native save, unchanged graph) keeps the numbering.

## Rule

A reference in verbatim typed content is an address in the snapshot's retained graph `objects`. A reference a lowering pass creates carries generation 65535 (`ObjRef::UNUSABLE_GENERATION`), so both are told apart without any number range. Content is kept from holding that generation where it enters (next section). One `Translation` (`B/🔨️modules/⬆️lower/🧷️references/🦀️.rs`) resolves them:

1. minted: the mark is removed;
2. retained object that a typed lane writes (page, annotation, resource, catalog, page tree root, info): its written number;
3. page or annotation the document no longer has, `/Page`, `/Pages`, `/Catalog` objects without a counterpart, staged and PNG source objects: `null`;
4. other object in the retained graph: carried (new number after fresh lowering, own number on regeneration), its references translated the same way; the binding is made before the visit, so shared objects stay single and cycles close; lookup is by number and generation;
5. anything else: `null`.

Per route:
- Fresh lowering, regeneration, streaming: the whole output passes the translation. The retained graph is lifted for rule 2 only when a retained address is actually present.
- Graft and appended save: the numbering is the source's, so nothing is translated. `adopt` rewrites minted references only, and the graft never allocates a number that the graph or the typed page entries name without holding an object (that reference reads as `null`). The appended route scans only its seed rows; no extra whole-graph pass.
- Merge and replace: the source's verbatim entries are translated at import; needed objects are added to the target with `insert-object` under free numbers. An import within one graph (page duplicate) keeps its addresses.
- Redaction uses `encode_pdf_forgetting`: nothing is carried.

Mixed content after import is unambiguous: references added by a direct edit address the retained graph; references from another file are translated when they enter.

## The marker stays private

A file or an edit can spell `7 65535 R`. One function, `PdfObject::admitted` (object model), reads such a reference as `null`; the generation names no object (ISO 32000-1 §7.3.10, §7.5.4).

| Entry | Where admitted |
| --- | --- |
| Parsed content: reference and controlled import, object streams, trailer, graph projection | both places the lexer builds a reference (`🔤️lexer`, `🧱️containers`) |
| Cross-reference entry or object header claiming the generation | the row becomes free (`XrefIndex`), recovery skips the header: missing object |
| Pack, JSON, DSL decoding (snapshots, mutations, persisted diffs) | `PdfObject::from_value`, plain and controlled |
| SQLite snapshot | the COS row reader |
| Raw mutations built in process | the diff builders of `insert-object`, `set-object-value`, `set-dict-entry`, `set-catalog-entry`, `set-trailer-entry`, and `PdfValueDiff::Ref` |
| Object id with the generation | refused: `validate_objects_diff`, `PdfWriter::object` |

Last check: `write_object`, the one serializer all writers (including native save) use, writes `null` for such a reference.

A separate type for lowered references was not used. Lowering produces `PdfObject`, the schema type every writer consumes; a second reference kind means a generic parameter on it or a new variant with an arm in every exhaustive match and in the JSON, proto, TypeScript and SQLite mirrors, which cannot be verified without a compiler. Remaining gap: Rust code that builds a typed record (not a raw object) with such a reference in `extra` and applies it without ever encoding it. No input can do that.

## Keeping the appended save after a merge (not built)

A merge that brings objects adds rows to `objects`. The increment plan measures the retained graph by digest, so it answers `Compact::Baseline`. It would need:

1. A baseline that separates rows the file holds from rows added since. The mechanism exists for staged font subsets (`IncrementPlan::staged` drops trailing rows from the digest); it would have to cover any added tail.
2. The added rows written into the appended section, numbered above the file's `/Size` and every earlier appended section (import allocates above the highest object only, so the plan would renumber, or import would have to know the floor).
3. Page slices seeding those rows (as `carried` does for restated fonts), and `next` starting above them.
4. Their bytes counted in the retained room and the graph quote, their stream roles admitted, and the custody digest of the saved file covering them.
5. Undo after such a save: the added numbers become unreferenced rows; `restore` would have to leave them or free them.

## Behaviour changes

- Export and regeneration now keep objects they silently lost or mis-bound (for example `/StructTreeRoot` in the catalog extra).
- Regeneration writes `null` where it left a dangling number before.
- A merge that brings objects changes the retained graph, so the next Save of that document is a full write, not an appended one.

## Tests (written, not run)

- `B/🚪️io/📤️export/🧪️tests/🔗️references/🔣️.json` and `🦀️.rs`: 18 probes (shared, cyclic, generation 2, missing below and above the highest number) over retained, export, four grafts, regeneration and streaming; redaction write; references added after import; `7 65535 R` in page, annotation, catalog and trailer content (probes, all routes); an `insert-object` mutation with one; an xref entry claiming the generation. The lexer test that expected `42 65535 R` now expects `null`. The COS output fixture (`🛫️cos-output.json`) wrote a reference of generation 65535 and now uses 65534. The TypeScript codecs still pass such a reference through; they write no PDF. Read back and compared by content with lopdf (`reference_targets` in `B/🔮️oracles/🦀️.rs`).
- Authoring test `imported_pages_bring_the_objects_their_verbatim_entries_name`: extract, merge into a graphless and into a retained document.

Run after the hold, one at a time: the io-export tests, the authoring tests, the native-save tests.

## Unproven and limits

- Compilation: only a parse of every patched file. Stack check: hardening, this patch, features 1 to 6, page-tools and page-spread all apply; landing steps 23 to 36 touch none of its files.
- The fixture has not been read by our importer or lopdf yet (generation 2 object, field without widget).
- `insert-object` on a retained target re-projects the graph once per carried object (existing diff behaviour); cost of a merge with many carried objects is not measured. Its stream role admission for carried streams is untested.
- Merge and extract write `null` for a verbatim reference to a page of the imported selection; a copied annotation is a copy of the source annotation, not the imported one.
- Streaming maps annotations by copy, not to the written annotation.
- Appended save: a dangling number at or above the file's `/Size` in a row the graft never reads could still be allocated; such a file breaks ISO 32000-1 §7.5.5.
- The appended route is not covered by the new tests (the graft it shares is).
