# 🧭️ Order of the persisted schema changes (coordinator, 2026-12-22)

Nothing here is written in the schema yet. It starts only after the coordinator reports that the draw libraries and their test targets compile. One batch is open at a time; each must compile before the next starts.

| # | Batch | Owner |
|---|---|---|
| 1 | Artboards with name and background, symbols and `instance`, persisted path kind (`🗂️document-structure`) | main session, agent ad844b0f1cd5f98ae |
| 2 | Guides (`📏️guides-plan`) | main session, agent ac8e761b51ea9258b |
| 3 | `swatchGroups` with its events | session draw-colour-export-view |
| 4 | Paint batch: `swatch?` on solid, gradient stop and stroke, **together with** `StrokeStyle.widthProfile?`, so stroke constructors change once | session draw-colour-export-view; draw-paths-tools supplies type, validation and fixtures of `widthProfile` |
| 5 | `corners?` on the path body, carried by the geometry mutation beside `segments` | session draw-paths-tools |
| 6 | `adjust?` on the image body | session draw-colour-export-view |

Both designs (`🧵️paths-tools-design`, `🎨️colour-persistence-design`) are accepted with these rules:

- **Links under concurrency.** An event may carry a paint link made before another user recoloured, un-globalled or deleted the swatch. Applying it must not fail or leave an invalid document: the paint takes the swatch's current colour; if no global swatch with that id exists, the link is dropped and the carried colour stays. This holds for every event that carries paint (create, paste, replace fill or stroke, style transfer, undo inverses). Add a shared fixture with both orders of `recolor-swatch` and `replace-layer-fill`, and of `delete-swatches` and `replace-layer-fill`.
- **Recolouring many layers** is bounded work per turn and reports progress; it must respect the existing limits on edit size.
- **Corners** are validated against the segments in the same event: ordinals strictly ascending and in range, radii finite and not negative.
- **Width profile** stops: `at` strictly ascending within 0..1, factors finite and not negative, a fixed maximum count.
- Absent optional fields keep today's canonical bytes, so existing fixtures and digests stay valid.

## Gate before batch 1 (added 23:40)

1. **Recorded bytes.** With the unchanged code, encode a shared set of drawings (solid, gradient, pattern and stroke variants, path, text, image with and without crop, group, mask, effects) as canonical JSON, text, binary and SQLite, and store bytes and digests as fixtures. Recorded after a change they would prove nothing. Every batch must keep them, unless the batch changes a layout on purpose; then the change is named here and the fixture is replaced once, by hand.
2. **Field after a `paint` block.** Prove that a field following `paint` can be written and read back in the text form. Batch 4 depends on it.
3. New persisted fields are only appended, because the position of a field sets its stored id.

Owner: main session, agent a1a6fa0ee0903358a, as soon as the draw test targets compile.

Same rule for exports: PDF digests (`🖼️paints-masks-effects`, stroke operators) are recorded from the unchanged writer before the helpers shared with EPS move out of it, and before batch 1. Owner: a3a3576a60ee14d2c.

## Before batch 1: document copies (decided 2026-12-23)

By reading, every published mutation copies the whole layer tree three times and all image pixels twice (`🏔️large-drawings.md`, "Document copies"). Owner afadb27e96d331104, in this order, each step measured before and after:

1. Apply in place: check first, then edit one copy; real memory bounds in the store preparation.
2. `move-layer`, `ungroup` and node drag with one working copy.
3. Image pixels as shared pages, persisted bytes unchanged.
4. Layers in `PersistentList` with shared pages. It lands before batch 1, because the batches touch the same places.

Recording today's bytes still comes before all of these. Display limit (1,024) and edit limit (4,096) rise only after step 4.

Correction (2026-12-23): step 4 does not use `PersistentList` (it cannot be dropped plainly and does not decode). Instead a small copy-on-write handle `Shared<T>` in the value crate, as `PagedList<Shared<DrawingLayerNode>>` and `Shared<PagedList<PathSegment>>`. One working copy per edit: `🧩️prepared-copies/apply-one-copy.py`, after `apply.py` and after the store repairs of step B.

Recording bytes: today's commands are recorded before any change. Commands that are new in phase B are recorded only after all of phase B is applied, because their order (all directly below `textEditCancel`) can still move.

Batch 0 (decided 2026-12-23), after the shared pages and before batch 1: list operations for many layers (`🚚️large-edits.md`, owner aae0e2f3a9f80a185): delete, create, opacity, fill, stroke, visibility, lock, blend mode. New events only, no existing event changes its bytes. Together with it: the ordinary batch grows to 8 MiB, `🧭️edit-lane` is removed, one size limit for shared and unshared drawings.

Batch 0b (decided 2026-12-23), after batch 0 and before batch 1: image assets hold a content reference `{width, height, root}` instead of inline pixels (`🖼️picture-transfer.md`, owner ade985947885aad60). No conversion of old files; fixtures and examples are updated by hand in the same batch (list in that plan) and opening an old file gives a clear message. Native upload lands before this batch. The transfer itself (type, hub checks, browser, native) lands before it and changes no persisted bytes. This also settles step 3 of the document copies (image pixels as shared pages): pixels leave the document.

Batch 2b (entered 2026-12-23), after guides, owner aa3cfb07400378c9a (`🔤️fonts-plan.md`): `DrawingFontAsset{family, style, weight, italic, root, byteSize}` (`root` 64 hex characters); `DrawingSnapshot.fonts` (map, appended last, omitted when empty); `DrawingTextFont{family, weight}`; `DrawingTextBody.font?` appended after `path`; `DrawingDiff.fonts`; `DrawingLayerPatch.textFont`; events `importFontAsset`, `removeFontAsset`, `replaceTextFont`. Needs batch 0b (content references).

Event tags are assigned only when a batch lands, in the order of landing. Numbers written in plans (for example 33 to 35 for fonts) are placeholders, because several batches append events.

Batch 0b, detail (2026-12-23): the image asset names the original file by content; compressed tiles only for pixels edited in the app. Position, serial numbers, owner names, thumbnails and comments are removed from the file on import, before the content hash; orientation and colour profile stay.

Batch 2b, trap (2026-12-23): `replaceTextFont` has no retained inverse and decision yet, and catch-all arms let the tree compile without them. Do not call the batch done before both exist and a law test proves undo and publication of a font change. Best remedy: replace the catch-all arms for mutations by explicit ones, so that the compiler names every missing case.
