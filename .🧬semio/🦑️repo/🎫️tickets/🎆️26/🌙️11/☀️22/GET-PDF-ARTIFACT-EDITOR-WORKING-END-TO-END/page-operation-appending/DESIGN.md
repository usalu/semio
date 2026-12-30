# Appending page operations (design, implemented 2026-12-23)

Operations: insert, delete, reorder, rotate, duplicate. Rotation already appends.

## What the editor already decides
The typed mutations settle every reference before Save (`PageShift` in `✏️editor/🖼️page`): outline items and named destinations that point at a deleted page lose their destination or name, link and catalog actions are retargeted or dropped, `/PrintPageRange` and page labels follow their pages, form widgets of a deleted page leave their field and a field without widgets or children is removed. Save must only state the result; it decides nothing.

## Route
A page-sequence change is `snapshot.pages.len() != leaves.len()` or a kept page at another position. Today this ends in `Compact::Tree`.

1. **Page map** (new stage, one leaf per turn, inside the existing per-turn budget): lift each original leaf as `lift_page` does and record a digest. Match typed pages to leaves like `Graft::graft_pages`: equal at the same position, then equal anywhere (each leaf once, so a duplicate keeps one original and adds one new page), then the leftover leaf at the same position as a patched page, else a new page.
2. **Page tree**: reuse the root node's object number and state it flat: `/Kids` in typed order and `/Count`. A kept leaf whose `/Parent` is already the root is not rewritten. Any other kept leaf is restated with `/Parent` = root and its inherited `/Resources`, `/MediaBox`, `/CropBox`, `/Rotate` written onto it (`restate_page_tree`). Former intermediate nodes become unreachable; their bytes stay, as for any appended save.
3. **New and duplicated pages**: `Graft::insert_page`; resources are bound to the existing objects (`bind_existing`), content streams are lowered fresh. A duplicate gets its own annotation objects, never shared ones.
4. **Catalog lanes** (outlines, named destinations, open action, page labels, viewer preferences, `AA`): `moved.catalog` is restated by the code that already appends metadata, read against the new tree, so every reference is an object reference to a surviving page.
5. **AcroForm**: widgets are typed as `[page, annotation]`. Kept pages keep their annotation objects, so a reorder reads back equal with no new row. A deleted or duplicated widget page changes field `/Kids` or `/Fields`: restate only those field dictionaries, then require the read-back form to equal the typed one. If it does not, decline.
6. **Verification before accepting**: read the appended graph back; page count, order, every lane and the form must equal the typed snapshot.

## Still not appendable (confirmation with the reason stays)
- Tagged files (`/StructTreeRoot`): a deleted or duplicated page needs structure tree and `/ParentTree` changes the typed model does not carry. Decline with the page-structure reason until it does; a pure reorder or rotation is safe.
- A page whose widget field graph cannot be restated, an unreadable tail, a lost original.

## Signed files
Certification (`DocMDP`) levels 1–3 permit no page change (`signature::permits` rejects page tree and new page objects): refuse with `stdio.pdf.save-declined-certified`. An approval signature only: append; the signed bytes stay untouched and the new revision shows as a change after signing.

## Messages
`save-rewrites-pages` then applies only to the cases above and its text must name the cause (tagged document or form).

## Tests
Fixtures: `R/🧪️tests/🧫️fixtures/📄️page-append/🔣️.json`. Each case runs open → operations → Save and checks: original bytes are an exact prefix; lopdf page order (marker text per page), outline and named targets, labels; a second Save after a second operation stacks.
