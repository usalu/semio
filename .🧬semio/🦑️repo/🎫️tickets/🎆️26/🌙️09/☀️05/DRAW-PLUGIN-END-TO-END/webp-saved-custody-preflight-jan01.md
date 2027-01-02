# Saved WebP original custody preflight

Read-only lexical and source inspection. Paths below are relative to `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any` unless stated. No build or runtime proof.

## Original bytes and admission

- `✏️editor/🎮️commands/📥️import-image/🎟️reserved-image.rs:10` authenticates PNG/JPEG and holds separate DrawOriginalPngWork/DrawOriginalJpegWork, with funded publication, closure and source custody. Add a WebP-specific original worker and signature/MIME classification through the same admission and retirement path; don't relabel it as JPEG. Picker/clipboard lists also occur in sibling `🦀️.rs:29`, `🟦️.ts:9`, `✏️editor/🧾️bounded-commands/🦀️.rs:185`, and `✏️editor/🛂️manifest/🦀️.rs:318`.
- Original reference metadata `🧬️schema/🖼️picture-original/{🔣️.json,🟦️.ts,🦀️.rs}` now recognizes WebP in inspection/schema, but both PictureAdmissionJob constructors explicitly reject it. This is metadata inspection, not proof of a decodable original.
- The actual drawing asset schema `🧬️schema/🔣️.json:311`, `🧬️schema/🟦️.ts:71,195`, `🧬️schema/✅️validation/{🦀️.rs:137,🟦️.ts:47}` and mutation schema/implementations under `../../🧱️structure/🧬️schema/🧬️mutations/📥️import-image-asset` enumerate only PNG/JPEG. Update all together with content, extent, hash, and animated/limit validation, only once decode paths are ready.
- SQLite snapshot `🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts:37,101` checks the same two MIME values on both write and read; it stores the original inline bytes and hash, so reopening a WebP asset is currently refused. The generic blob flow preserves bytes but the reserved ingress only instantiates PNG/JPEG validators.

## Decoded samples and scene

- `🧬️schema/🖼️picture-pixels/{🦀️.rs:91,369,597; 🟦️.ts:26,54,153,288}` performs PNG/JPEG-specific inspection, metadata handling, decode dispatch and terminator handling. It needs a WebP branch backed by the existing funded WebP decoder and EXIF orientation; its present fallback cannot safely decode WebP. Mounted/scene preparation depends on this information and samples. `🧬️schema/🎬️scene/📋️prepare/🎟️owned/🟦️.ts:198` branches PNG into page preparation and otherwise loads, with JPEG-specific frame info.
- `🧬️schema/🎬️scene/🖼️picture/🟦️.ts:10,60` has a two-format scene type and PageImage parser; Rust counterpart `🦀️.rs:72` derives DCT passthrough from JPEG and PNG page data separately. PDF cannot treat WebP bytes as JPEG DCT or PNG flate: decode to samples and encode a supported PDF image stream, including alpha and orientation. Existing code does not establish that route.

## Original passthrough and exchange

- `🧬️schema/🧵️vector/🦀️.rs:27` returns PNG when matched and JPEG for every other MIME, while returning original bytes; WebP would be mislabeled JPEG. Replace the fallback with explicit format handling and propagate unsupported cases through the interface.
- SVG writer `🚪️io/📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🧵️write/🟦️.ts:14` emits original media type and data URI, with orientation transform. The scene must supply correctly typed WebP bytes first; writer syntax alone is not end-to-end support. SVG import `🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🦀️.rs:515` filters embedded image URIs to PNG/JPEG, so exported WebP data cannot currently re-enter through this path.

A complete acceptance proof needs real lossy/lossless/alpha/oriented WebP import, hash-preserving save and reload, scene pixel comparison with an independent decoder, SVG re-import, PDF sample/alpha verification, malformed and animation refusal, and cancellation/custody tests.
