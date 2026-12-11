# EN 1993 Cases Asset Alignment

The high-strength connection, HEB 240 compliant and steel showcase DSL documents now end with the empty `cases` table in the same canonical field order as EN 1992. The two JSON twins already contain empty cases arrays. A structural check confirmed all three DSL documents have the same final table.

The repository asset suite was requested through `repo test-file` for `✏️editor/🧪️tests/📚️assets/🦀️.rs`, but produced no result while the repo infrastructure was stalled; the request was cancelled. Therefore byte-identical DSL round trips and JSON equivalence remain unverified. The high-strength connection binary pack has not been regenerated or verified against the updated codec. Its regeneration is required using `SEMIO_UPDATE_GOLDEN=1` with the existing `regen_dsl_and_pack_assets_match_the_codecs_or_bless` test once the build infrastructure is available, followed by the asset suite without that variable.

## First-Party Pack Regeneration Attempt

The pack is produced by `norm_encode_pack`: the first-party record encoder writes an SPK document, which is wrapped in a `norm.en1993.pack v1` Semio envelope. The SPK carries a schema hash, compressed segments, a manifest and checksums; changing the old bytes without encoding the new schema would not establish canonical output.

A ticket-local Rust driver in `en1993-pack-generator` calls the actual EN 1993 DSL and pack codecs, asserts exact DSL reprinting and pack decoding, and writes its output to the ticket generated folder. A direct offline Cargo build was refused by the repository compiler ingress, which requires the repository launcher. A subsequent `repo cargo --store=shared --configuration=prototype` attempt produced no result while the launcher was stalled and was cancelled. No pack bytes were modified.
