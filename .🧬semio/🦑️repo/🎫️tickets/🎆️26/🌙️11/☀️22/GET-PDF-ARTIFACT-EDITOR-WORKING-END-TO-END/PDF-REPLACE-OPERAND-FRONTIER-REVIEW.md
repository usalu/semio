# Find/Replace operand frontier review

The producer is not yet resumable inside a page. In the 1.7 base editor, `✏️editor/🖼️page/🖱️object-edits/✍️text-edits/🦀️.rs` calls `page_objects` before matching or checking any operand frontier. `✏️editor/🖼️page/🧭️geometry/🦀️.rs` builds the complete vector via `content_objects`: its ShowTextArray branch iterates every array item, measures and appends every fragment, and advances graphics/text state before returning. Even a cancellable matcher after this call cannot bound that extraction.

The existing matcher at `✏️editor/🖼️page/🔭️view/🔍️search/🦀️.rs` preserves folded-scalar offsets and original UTF-8 boundaries, including multi-scalar lowercase expansion; matches can overlap. A resumable replacement cursor must preserve its KMP prefix and boundary ring, and must not emit matches that begin or end inside an expansion. A byte-fragment cursor alone does not preserve these semantics.

The mutation planner at `✏️editor/🖼️page/🧮️content-ops/🦀️.rs` scans original operators in reverse for cursor restoration; `apply_page_replacements` then validates descending unique indices and clones or replaces every operator. A complete paid producer also needs bounded, funded output construction and retirement, not only extraction.

No source change was mounted: no verified narrow stage could be completed without inventing allocation admission or changing the exact identity and output contract. The existing fixture is not a PDF/font oracle. The host memory warden held even a read-only `repo tools exec` command for over a minute; it was cancelled and blocker g1-m12-1365 was reported. No native test was run and no performance improvement is claimed.

## Glyph-level prerequisites

For `PdfTextArrayItem::Codes`, `FontMeasurements::measure` invokes `FontCodec::decode_codes`, which eagerly collects decoded glyphs. Each `decode_code` finds a CID through a linear `CidCodec::mappings` scan, finds code width through a linear `codespace` scan, and resolves text through a linear ToUnicode mapping scan. A range ToUnicode mapping may allocate and copy its entire prefix. These costs remain unbounded even if iteration stops after one glyph. 

A faithful resumable decoder needs distinct mapping, codespace and CID indices; first-match ordering must survive yields. A ToUnicode result can borrow the original mapping for an exact mapping and represent a shifted range as borrowed prefix plus one scalar, avoiding an uncharged clone. It must retain the exact source/font identity while those borrows are live. Count, space and advance accumulation must follow the original glyph order, including per-item width scaling and the existing handling of array adjustments. Text items additionally take the `encode` path (up to four input scalars per candidate plus potentially unbounded reverse mapping lookup); line-level directional shaping is separate and cannot be split as independent glyphs.

This review does not install an iterator that merely calls `decode_code` once per turn: that would hide the unbounded scans and allocation under a false work unit. No source or harness was mounted; the independently verified native decoder and paid accounting remain outstanding.
