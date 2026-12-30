# Store codec frozen import

The frozen selected descriptor snapshot `/Users/ueli/.l/3f08/c/350ed752b472` reexports `DOCUMENT_ARCHIVE_MEMBER_MAXIMUM_BYTES` from `decode_page_state_and_authority`, which does not define it. The live owned-schema root differs by exactly removal of that reexport; the child is byte-identical in both trees (SHA-256 `71e5803a7be186eab9bcec441327dc9f60ea4ada5eaea7f7b112fea0a5920637`).

A live Rust source census under the OS modules and tracked Rust tree found the actual constant owner in `📡️spr/🧵️channel/📦️archive/🧬️schema/🦀️.rs`, with the two current consumers using `protocol::channel::archive_schema`; no Store reexport consumer remains. No live edit was necessary. The frozen run cannot pick up the corrected root; the next capture must include it. No native build was launched and this read-only check does not claim a completed build.
