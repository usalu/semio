# SVG natural-file responsiveness and cancellation

Status: source-traced defect, not runtime-timed and not repaired in this pass. No native build was started. Do not treat bounded per-element hierarchy construction as bounded end-to-end admission.

## Production path

Both Draw editor natural-file streams (`✏️editor/🎮️commands/📥️import-document/🧵️stream/🦀️.rs` and `📥️import-image/🧵️stream/🦀️.rs`) collect the complete source in a `Vec<u8>`. The host `StreamedNaturalDecodeCursor::advance` (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs`) checks cancellation and fuel between `push`/`finish` calls, not inside a call. On the first SVG `finish`, the streams synchronously call `SvgImportJob::new` or `rooted`; image import additionally hashes the entire source. Source admission caps SVG at 16,777,216 bytes, but one call can still scan, copy, parse and bind all of it. Consequently the 64-element step only bounds later hierarchy visits, and progress reported after all input bytes were fed does not mean parsing has finished.

`📄️document/🦀️.rs::rooted` invokes `admit_svg_source`, stdio `parse_svg_xml`, then walks every parsed node to build ids, rules and picture queues. The stdio XML `parse_element_body` recursively enters `parse_node` for child elements; Draw only checks `DEPTH = 256` after the full parser and SVG binding return. Extremely deep inputs can therefore exhaust stack before the intended depth rejection. This follows directly from the call order; stack exhaustion has not been executed against the live process.

## Cancellation and output

`StreamedNaturalDecodeCursor::close_step` sets `self.stream = None` without a stream-retirement grant or incremental close. This drops the Draw stream, including collected source or parsed job and its allocations, synchronously; `retirement_demands` accounts for source pages/bytes but not the stream-owned parser. `SvgImportJob::cancel` also clears collections immediately. In addition, the last document-import `finish` calls `take`, computes full drawing size and constructs all replacement mutations in one turn; image import likewise builds the result in one turn. These boundaries need paid incremental work independently of XML parsing.

## Clean repair and test seam

Extend the existing XML/SVG input stack with a resumable source/token/attribute parser and incremental SVG binding that enforce source, depth and element limits before recursive allocation; preserve entity and namespace semantics and use the same path for both editor streams. Transition from a page-owned source to parser state without a whole-source copy or unbounded hashing, then phase image admission, node indexing, stylesheet processing, result emission and retirement under explicit grants. Extend `NaturalFileStream`/its owner with a measured incremental retirement contract so cancellation cannot synchronously free an arbitrarily large graph. Do not fake progress by adding a yield before the existing synchronous constructor.

Add a language-neutral workload fixture with large shallow XML, deep XML, large attributes/text, literal entities and embedded images, and a third-party XML oracle. Native natural-file tests should drive the real editor streams with a tiny fuel/grant and assert bounded work per turn, cancellation at every admission/output/retirement phase, no published mutations after cancellation, depth refusal before stack growth, and accounting conservation. A browser journey should time event-loop heartbeat and exercise cancellation through the actual editor after decode starts. These tests require the staged implementation and the native test queue; no benchmark or runtime pass is claimed here.
