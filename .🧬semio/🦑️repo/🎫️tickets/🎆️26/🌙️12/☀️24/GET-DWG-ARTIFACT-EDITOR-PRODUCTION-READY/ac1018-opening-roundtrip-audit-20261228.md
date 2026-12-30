# AC1018 opening and round-trip audit

Read-only source and fixture-header inspection; no native test or browser was run. Existing isolated R2004 helpers are not a completed native document writer.

## First missing executable integration

The next actual object-stream boundary is `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🚪️io/📤️export/📦️objects/🦀️.rs:544–566`: `encode_r2004_object_frame` has no BLOCK_HEADER arm and explicitly rejects it as unsupported. `materialize_ac1018_object_section` invokes this dispatcher for every object, so it cannot produce even the existing synthetic graph containing model and paper-space BLOCK_HEADERs. The isolated encoder in sibling `📦️objects/🗃️tables/🦀️.rs:552` requires `xref_64`, `xref_index_plus_one`, and preview arguments; the current typed snapshot has no corresponding source provenance, and it rejects nonempty preview. Do not feed invented defaults for imported records. Earlier BLOCK_HEADER audit describes the required schema/read/storage retention and preview-loss policy; zero-reactor guard is present but its native execution was not established.

Acceptance for this slice: a neutral fixture with at least two valid R2004 frames differing only in each retained flag, plus known empty and nonempty preview cases; an independent bit/CRC parser verifies both emitted records and an independently generated/read example proves decoded values. Decode, preserve and re-encode all supported wire values; fail closed on unknown provenance or unsupported preview without producing a file. Exercise the real dispatcher and section handle offsets, not only the isolated encoder. The existing SQLite contract predicate and frame parser do not execute the Rust dispatcher.

## File writer and editor route still refuse AC1018

`.../🔟ac1024/🪆️subsets/✳️any/🚪️io/📤️export/🦀️.rs:167–175` still feeds `materialize_r2010_objects` into the R2004-family container; `encode_slot` selects R2010 classes and header. `.../🧬️schema/📸️snapshot/🦀️.rs:424–428` deliberately rejects any content-bearing version other than AC1024. This remains necessary until the AC1018 object, classes, header, auxiliary and file layout paths are actually integrated and independently read. The 22-byte preamble-only output is not an editable drawing.

The AC1018 editor `.../4️⃣ac1018/🪆️subsets/✳️any/✏️editor/🦀️.rs:15` instantiates the shared macro; `.../🔟ac1024/🪆️subsets/✳️any/✏️editor/🦀️.rs:224–225` makes its reference birth with AC1024 `new_drawing()`. Its native version check refuses to save that birth as AC1018. The AC1018 binary exporter delegates to the guarded shared encoder. This is a definite New/Save blocker, separate from whether imported AC1018 can open.

## Missing real browser fixture

Within the DWG artifact tree, both AC1018-named demo and architectural `.dwg` assets actually begin `AC1024`; the truncated fixture does too. The AC1018 fixture test itself explicitly identifies the architectural sample as AC1024. The independent `.../🔟ac1024/🪆️subsets/✳️any/🚪️io/📤️export/🧪️tests/🕰️older-versions/🦀️.rs` generates AC1018 bytes in memory with acadrust and checks read-side objects and relations, but never supplies those bytes to the browser or independently reads a same-version file produced by our writer. Existing Chromium tests target the AC1024 variant only.

Add a language-neutral geometry, version and relationship fixture for a real AC1018 line drawing generated/read by an independent implementation, and route its bytes into the AC1018 browser file chooser. At minimum assert actual six-byte AC1018 stamp; independent reader agrees on baseline line coordinates, layer and model-space ownership; open displays the line; unchanged save preserves the input; after adding one line, save emits AC1018; independent reopen retains the original plus exactly one new line and relations; a fresh browser reopens it. This end-to-end criterion depends on a complete native writer and correct birth, so preserve the current fail-closed guard until then. No claim is made that read-side AC1018 browser open currently fails; its absence of genuine browser evidence is the actionable gap.
