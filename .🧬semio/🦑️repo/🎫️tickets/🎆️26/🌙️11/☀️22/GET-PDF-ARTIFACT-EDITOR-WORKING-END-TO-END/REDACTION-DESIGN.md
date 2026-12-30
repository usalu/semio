# 🧽️ PDF 1.7 redaction and hidden-information removal

## State before
Only the `Redact` annotation round-trips (create/edit subtype). Nothing applies it, nothing sanitizes. Save appends to the original file, so deleted content survives.

## Model
- One engine over `PdfSnapshot` (base crate, `🖼️page/🧽️redaction`): snapshot (+ `Redact` marks) in, cleaned snapshot or typed refusal out. No new mutation kinds.
- Redaction = removal of covered content **and** the full hidden-information removal, so no side channel (metadata, old revision, attachment) keeps the text.
- Reseal (`rewritten_whole` in `🖼️page/✍️authoring`): drop trailer, stream roles and encryption, encode, decode. An empty trailer makes the encoder lower the document from the typed lanes only, so no retained object survives; the retained graph is read only to resolve referenced image and font bodies. Encryption settings are put back for the next save.
- The result replaces the document with `Effect::LoadDocument` (empty edit log), not with mutations: removed content must not live on in the event history. Consequence: the removal **cannot be undone** in the editor.
- The rewrite subsets embedded TrueType programs (`EncodeOptions::export`).
- Native Save sees a changed digest and writes a whole file.
- `RemovalWork` (`🖼️page/🫥️removal`): inspect, one step per page, rewrite; progress and cancellation between steps. The rewrite itself is one step.

## Confirmation
- The first dispatch of either verb emits only `Effect::OpenDialog` (`removal_dialogs`); the dialog's submit re-sends the seeded `confirmed: true`. Cancel has no action, so nothing changes.
- The body is the seeded `report_en`/`report_de` (`dialog_body_with_seed`, wgpu shell and React `UIDialog`): what goes (counts), "cannot be undone", lost conformance, what keeps the content, font and repeated-text limits.
- The verbs are not marked `destructive`: the declared-verb law requires a destructive verb to discard document content when settled, and the first phase only asks. A scripted or agent caller can pass `confirmed: true`; an agent's whole-document replacement still goes to human approval.

## Conformance
| Declared | Redaction | Hidden information |
|---|---|---|
| PDF/A-1b, 2b, 2u, 3b, 3u, 4 (no overlay text) | XMP replaced by a minimal identification packet, output intents and document id kept; validator advised | lost |
| PDF/A level a, PDF/UA | lost (structure tree cannot survive the rewrite) | lost |
| PDF/A with overlay text | lost (Helvetica overlay is not embedded) | lost |
| PDF/X, PDF/VT | lost (rich XMP/Info, DPart) | lost |

A kept identification is a claim the engine does not validate.

## Recoverability in the app (read from code, not run)
| Place | After a removal | Evidence |
|---|---|---|
| Editor undo, event log, export/shared archive of this instance | only the cleaned document: `LoadDocument` carries an empty log and the load has no members | `🗄️stdio/📇️registry/🧬️contract/🪟️window-kit/🦀️.rs:486-489` `empty_document_spr(schema, schema)`; `🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs:1086` `members: Vec::new()`, `:1102` archive reads the current stores |
| Document id | unchanged, so it is the same document to folder and hub | `🧵️instance-root/🦀️.rs:22-29` `stamp_document_spr_identity(&spr, &identity.artifact_id, ..)` |
| Linked folder copy | keeps the old archive until the next published edit: the load is not flagged as a selected-file replacement | `📥️document-load-effects/🟦️.ts:79` `onCommitted: selected === undefined ? undefined : ...`; `🎟️selected-file-operations/🟦️.ts:79-80` `if (!entry \|\| !current()) return undefined;` |
| Hub history, checkpoints, other participants | keep the original; no send of the replacement was found (only mutation batches go out) | `📎️hub-port-and-document-backbone/🟦️.ts:201` `message: { kind: "documentBackbone" ...`; `:236-270` load retires the port, loads and rebinds |
| Opened `.pdf` on disk, earlier copies | unchanged until overwritten by Save | native save writes only on request |

Nothing deletes history. Only a PDF saved or exported after the removal is clean; the confirmation says so. A shared document is not redacted by this: the shells refuse the replacement and hand over the cleaned PDF (React: new local document, wgpu: download); see `SHARED-REPLACEMENT.md`.

## Redaction
| Content | Rule |
|---|---|
| Areas | each `Redact` annotation: bounds of each quad, else its rect |
| Glyphs | glyph box overlaps an area → dropped, replaced by an equal `TJ` displacement; invisible (render mode 3, OCR) text too, outside the areas it stays |
| Paths | subpath outside: kept; inside: dropped; partial: flattened and clipped to the area complement (fill), segments clipped (stroke) |
| Images | inside: paint dropped; partial: decoded, covered samples cleared on a private copy (soft and stencil masks too) |
| Forms | recursed into; changed forms are copied |
| Marked content | `ActualText`, `Alt`, `E` removed |
| Annotations | overlapping ones and the marks themselves removed; widget, popup and reply indices remapped, field values cleared |
| Cover | fill boxes (interior colour, default black) appended, with overlay text if given |
| Strings elsewhere | removed text (4+ characters) blanked in outlines, annotation contents, form values, page label prefixes |

## Hidden information
Info, XMP (document and pages), document id, attachments, extra catalog entries (structure tree, names, JavaScript), mark info, open action, page and annotation extras, thumbnails, additional actions, non-navigation actions, file/sound/movie/screen/3D/unknown and hidden annotations, content of layers switched off (then layers flattened), unused resources.

## Refusals (nothing changes)
Signed document (points to Remove Signatures); no marks (redaction); text in a marked band whose font cannot be measured or whose operand cannot be re-encoded; singular text matrix; vertical writing; text clipping modes with removed glyphs; unbalanced `Q`; unknown operator; XObject name resolving to nothing; tiling pattern with text or images, or mesh/function shading, painted across an area; undecodable image, soft mask in data, unknown or 4-component artifact colour, mask chain too deep, sample length mismatch; recursive or deeper than 16 forms; unevaluable layer membership (OCMD); overlay text Helvetica cannot show; rewrite that fails to encode or decode.

## Limits
- Fonts: unused TrueType outlines are emptied, but `cmap`/`post`/`ToUnicode`/widths still name covered characters; CFF, Type1, OpenType and editor-staged subsets keep their outlines.
- Claim detection reads XMP element or attribute forms with the usual prefixes (`pdfaid`, `pdfuaid`, `pdfxid`, `pdfx`, `pdfvtid`) and output intents.
- Kit subset editors run a removal in one step, without progress or cancellation.
- Invisible (OCR) text and visible copies of the same words outside marked areas are kept.
- Type3 glyph procedures, pattern cells and named destination names are not scrubbed.

## Proof
`🧪️tests/🔬️unit/🧽️redaction`: `🧪️redaction.json` (source objects, secrets, expected run, samples, rectangle, refusals); Rust tests searching every decoded stream with lopdf; `📜️redaction-oracle.py` (pypdf decompression, MuPDF's own redaction as reference, and `saved.pdf redact|hidden` to search a file the tests write to `SEMIO_REDACTION_OUTPUT`).
