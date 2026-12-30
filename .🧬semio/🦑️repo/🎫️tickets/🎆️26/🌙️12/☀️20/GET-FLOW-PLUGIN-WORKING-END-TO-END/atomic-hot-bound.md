# Atomic mutation hot-frame bound

The fresh live release's Rust E0425 came from `parse_mutation_hot_source`: the byte-limit constant belongs to the backbone module two levels above the inbox and was referenced without its module path. The inbox now uses `super::super::BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES`, the same authority and qualification as the adjacent atomic sender. That constant remains defined by `semio_os_spr::DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES`; the bound was not changed or duplicated.

The existing backbone integration test target now includes a neutral JSON corpus of valid and malformed mutation wrappers and a Rust test that checks the actual hot-frame parser at the authoritative exact bound and one byte over. SQLite 3.50.4 independently checked the five small corpus vectors (run `20261229T124802767Z-85263-ep05z5`). The Rust test was not compiled or run in this task, as requested; a new release build is needed to verify compilation.
