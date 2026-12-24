# Layout coordination

Agreed with the session "Layout plugin production readiness" (ticket 26/12/22/LAYOUT-CARD-EXTENSIONS).

- Ours: `✳️any/🚪️io` of layout and its io entry registration (drawing, document, image hub edges).
- Theirs, do not edit: `✏️editor` (including `⚙️engine/📤️export`), `👁️viewer`, `🔨️modules/🃏️card`, `🧬️schema`, `🌎️hub/🧩️compositions/📏️layout`.
- The drawing edge reuses `export_document` / `layout_snapshot_to_scene`, which flattens card frames.
- Keep the signature and codes of `export_losses(doc, format)`; the editor's export report reads it. Message them before any change.
- The DXF/DWG y-flip lives only in the two drawing codecs (`CARD-EXPORT.md` in their ticket). An edge must not flip again.
- They build from the live tree: never leave layout `🚪️io` uncompilable, and tell them when the edges compile.
- They message us about fixes needed inside `🚪️io` instead of editing there.
- Exception inside `🚪️io`: their agent edits the grammar specs (ebnf, g4, json, graphql) in `✳️any/🚪️io/📝️text/🧬️mutations/`. Do not edit that subfolder.
- Second exception: their agent owns the mutation codec folder `✳️any/🚪️io/💾️binary/🧬️mutations/` for the `delete-layer` record (tag 61, checked free). Do not edit that subfolder.
- Third exception: they own the card-export findings (unverified when reported) in `✳️any/🚪️io`: `📤️export/🃏️card-scene/`, `🔀️interchange/📕️pdf/🦀️.rs`, `🔀️interchange/📐️step/🧵️export/🦀️.rs`. Findings: refused card jobs export without a typed loss; the PDF path ignores the prepared card map; O(N²) card cursor; O(C²) STEP contours. Do not edit those files; call them through their public functions.

## Leads from their audit, unverified, in files we own

1. `🦀️.rs:167-180, 217`: the registry returns `IoPayload::Binary` for every kind except svg, but DXF is text.
2. `🦀️.rs:11-16`: `import_stdio_kinds()` and `export_stdio_kinds()` have no callers.
3. `🦀️.rs:87-92`: `layout_snapshot_to_format` passes empty `CardDrawings`; `layout_snapshot_to_format_with` has no callers. Card frames may be drawn from scratch synchronously.
4. `🔀️interchange/🦀️.rs:82-92`: `export_losses` emits `image-placeholder` only for svg, png, dxf, dwg, not for pdf, step, idml. Extending when it is emitted is fine; signature and existing codes stay.
5. `🔀️interchange/🦀️.rs:61-80`: `import_document` has no arm for the package zip that `exportPackage` writes. We add it.

Their new user command calls `import_document` for idml, json, pdf, dxf, dwg, svg: keep its signature.

## Frame groups (agreed 21:50, not landed yet)

They add `Page.groups: Vec<FrameGroup { id, name, parent_id?, frame_ids }>` in one step, including `🪶️sqlite/📸️snapshot/`, `📝️text/📸️snapshot/`, the binary snapshot unit test, and one `groups: Vec::new()` line each in `🔀️interchange/🦀️.rs`, `🔀️interchange/🧪️tests/🦀️.rs` and `📥️import/…/🧿️semio/🏗️draft/🦀️.rs`. After it lands, our drawing edges map groups both ways.

Mutation changes from them: `DeleteLayer` (tag 61) replaces `CreateLayer { remove: true }`; `ReorderFrame` becomes `{ page_id, frame_id, to_index }` in place of `forward: bool`.

## New loss codes (final names, reported 22:05, not compiled then)

- `layout.export.card-refused.<card issue code>`, subject: card frame id. Returned by `export_losses` for svg, png, dxf, dwg, pdf, step, idml. Match the prefix. Our edges pass it on unchanged. Waiting for their message that it compiles, then add a refused-card test.
- `layout.export.other-pages-omitted`, subject: exported page id. Only from the editor's export job; edges never see it.

## Order after the io crate compiles (agreed 22:36)

1. We tell them; they run the central Layout build and send us errors under `🚪️io` outside their three paths.
2. They confirm `📕️pdf/🧪️tests/🧬️parent-frames` passes; only then we remove `layout.export.parent-frames-dropped`.
3. After their build, not before, we regenerate the layout descriptor under `🌎️hub` (about 20 new editor commands go in).
4. They land frame groups; then we map groups in the drawing edges and add the refused-card test.
