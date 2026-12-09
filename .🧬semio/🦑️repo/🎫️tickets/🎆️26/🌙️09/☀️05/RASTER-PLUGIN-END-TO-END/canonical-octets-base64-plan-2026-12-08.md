# Canonical writer emits base64 for octets: patch plan (not applied)

No framework crate has been edited. Apply only after the coordinator says the raster run is done. Paths are under `🧰️framework/🔨️modules/🎒️pack/🔤️json/` unless noted.

## 1. Failing tests first (new file `🛫️encode/🧪️tests/🔤️octets-base64/🦀️.rs`, registered in `🛫️encode/🦀️.rs`)

- `to_json_string` of a struct with `#[value(with="…bytes")]` `[1,2,3]` equals `{"a":"AQID"}`; `[]` gives `""`; `Option<None>` gives `null`.
- `to_json_string_controlled` gives the same bytes as the plain path. The measure pass must equal the write pass, with sizes 4 * ceil(n/3) + 2 quotes.
- A canonical tree through `ArtifactCanonicalOctets` and `ArtifactCanonicalPagedOctets` (page sizes 1, 2, 3 and 4096) streams the same text through `ArtifactCanonicalJsonTextCursor`.
- Parse round trip: `from_json_str` of the string form equals the original (readers already accept base64 and arrays).

## 2. Writer changes

1. `🌉️dsl-value-bridge/🦀️.rs` line 15: replace the `Value::Array` projection with `Value::String(semio_framework_value::bytes::encode_base64(bytes.as_slice()))`.
2. `🎛️controlled-and-borrowed-bridge/🦀️.rs` `ControlledWriter::value`: the `DslValue::Bytes` arm must emit `"` plus base64 plus `"` in both the measure and the write pass, charging 4 * ceil(n/3) + 2 bytes. Resume mid-string must work, since the writer has `pending` and `pending_work`; mirror the existing `DslValue::String` arm and feed it base64 characters by index.
3. `🛫️encode/🔤️text/🦀️.rs`: add a variant `ArtifactCanonicalJsonText::Octets(&'a (dyn semio_framework_value::ByteReadSource))`. Its `next_byte(chunk, offset)` uses `offset` as the base64 character index: group = i / 4, position = i % 4, read three source bytes at group * 3 with `read_bytes`, then emit the alphabet character or `=` for padding. `Debug` shows the byte length. Base64 contains no escapable characters, so the cursor escape logic is unchanged.
4. `🛫️encode/🧭️tree/🦀️.rs`:
   - `ArtifactCanonicalOctets::canonical_tree_node` returns `Node::Text(Text::Octets(self.0.as_ref()))`, and the `canonical_tree_child` arm is removed. Keep `canonical_tree_octets()` (the bulk hint used by the publication pack-value path).
   - `ArtifactCanonicalPagedOctets` returns `Node::Text(Text::Octets(&self.0))`. Keep `canonical_tree_octet_source`.
   - `impl ArtifactCanonicalJsonTree for DslValue`: `DslValue::Bytes` returns `Node::Text(Text::Octets(bytes))`.
5. Fix the exhaustive matches the new variant breaks, in each case adding an `Octets` arm that is exact for text length and chunking:
   - `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📥️lifted/🧵️operation-wire/🧳️receiving/pack-value.rs` lines 42 and 51 to 52.
   - `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/🧪️tests/🌲️canonical/🦀️.rs` line 6.
   - `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/…/✏️editor/🧮️native-extent/🦀️.rs` line 6.
   - `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/…/🫳️borrowed/🦀️.rs` lines 61, 110 to 111 and 119.
   - `✏️s/🔌️plugins/📏️layout/…/⚖️equality/🦀️.rs`.
   - `✏️s/🔌️plugins/🖍️draw/…/⚖️equality/🦀️.rs`.
   - `✏️s/🔌️plugins/🌍️gis/…/🏔️elevation/🦀️.rs`.
   - `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧵️canonical-edit/🦀️.rs` lines 398 to 405.
   - `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧵️canonical/🛂️authority/🦀️.rs` line 76 (byte-wise comparison).
   - `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/🔎️read/⚖️compare/🦀️.rs` line 26.

   Find any others with `cargo check` per crate; grep alone cannot find wildcard-free matches in macros.
6. `🧰️framework/🔨️modules/🌱️value/✨️derive/🧵️canonical/🦀️.rs`: no change, because `Wire::Octets` already wraps in `ArtifactCanonicalOctets`.

## 3. Test order (isolated first, `CARGO_INCREMENTAL=0`, one package per run)

`semio-framework-pack-json` lib tests, then `semio-framework-value`, then the crates in item 5, then the plugins' leaf tests.

## 4. Fixture flip (after the writer is green)

- `python3 -I octet-fixture-convert.py forward` (this folder).
- `complete-semantic.json` `valueBytes` for `image/full` and `image/metadataRetainingEmpty`: measure with the Rust test. The base values are not known to differ from the image values plus 32.
- Python: in `🧿️semio/🚪️io/💾️binary/🎒️record-document/🐍️.py`, `bytes64` input accepts a base64 string (line 1195, `base64.b64decode(raw, validate=True)`) and the JSON output of `bytes` returns `base64.b64encode(payload).decode()` (line 1248 to 1262).
- The mutate-semio-image Python and Rust harnesses: `octets_of` and `wire_of`, and `decode_octets` and `encode_octets`. I wrote and verified these edits earlier, then reverted them.
- Framework-wide census before the flip: any fixture or test asserting octet arrays for the other roughly 60 users of the octet role.
