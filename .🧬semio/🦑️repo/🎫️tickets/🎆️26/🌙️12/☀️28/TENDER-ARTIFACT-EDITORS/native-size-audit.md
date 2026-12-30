# Native Tender size audit

This audit follows the current source. It does not claim that a larger limit has passed a guest or desktop test.

## Current limits

- `✏️s/🔌️plugins/📑️tender/🗿️artifacts/tendering/✏️editor/🦀️.rs` declares a 128 KiB document, 64 KiB source editor, 16 KiB cell and 1 KiB position identifier. JSON source display is replaced by a notice above the source bound. Long cells and identifiers become read-only in `📊️positions/🦀️.rs`.
- `✏️editor/🌐️.rs` applies the 128 KiB bound separately to raw import, decoded JSON and exported bytes. Every non-Tendering original is retained as lowercase hexadecimal, doubling the raw size before the decoded document and envelope are accounted for. `🧬️native/📸️snapshot.rs` separately validates the hexadecimal source at 262,144 characters.
- Bid picker declarations and stream accumulation in `✏️editor/📨️bids/🦀️.rs` use the same 128 KiB ceiling for bid data. The file-action picker limit needs to change with the stream and export limits.
- `✏️editor/🧵️retained/🦀️.rs` uses 65,536 bytes as maximum typed command input and prices the cold publication as six times the document bound. All position mutations replace the complete JSON document. The shared Store preparation quotes four copies of the measured snapshot and mutation plus 4,096 bytes of fixed allowance for owned and transient heap separately. A bigger file therefore changes memory and synchronous work costs even when a cell edit is small.

## Framework limits

- `🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🦀️.rs` uses 4,096-byte command pages, an 8,388,608-byte normal assembled guest host answer and a separate 128 MiB plus 65,536 bytes archive ceiling. The invocation result pack cap is 64 MiB. The ordinary typed command default in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🎮️command/🧬️op-binary/🦀️.rs` is 65,536 bytes. The command producer can declare a per-command maximum, up to the portable u32 bound, and charges the encoded length. Tender currently uses the default in its encode, decode and retained factory admission. Changing the page transport alone cannot lift that typed-action cap.
- The Store one-item leaf maximum is 1,048,576 bytes in `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/🦀️.rs`. The mounted packed envelope path at `🧾️document/📥️mounted-pack/🦀️.rs` rejects an envelope larger than `ARTIFACT_ENVELOPE_DECODE_MAXIMUM_BYTES`, currently 262,144. The related `ARTIFACT_ENVELOPE_RETAINED_SNAPSHOT_MAXIMUM_BYTES` is 131,072 and documents a conservative snapshot budget that leaves room for metadata. A repository search found it exported and used by another domain as a bound, but did not establish separate enforcement for Tender.
- An accepted non-Tendering file near the present 128 KiB raw limit can already exceed the mounted envelope budget after hexadecimal source and JSON are combined. This is a source-derived risk, not an observed mounted failure. A successful direct profile decode or buffered guest import alone does not demonstrate save and reopen of that full envelope.
- The buffered natural-file decoder in `🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs` advances its input under work grants, then invokes the whole-file decode function in one step. More input can make parsing and allocation blocking despite paged ingress. `✏️editor/🌐️.rs` currently decodes synchronously and constructs the entire hex string.

## Required verification for a larger bound

A safe larger numeric ceiling is not established by this inspection. The framework envelope representation or source storage must first provide a capacity that includes the original bytes, serialized document, history and metadata. Adjust the domain snapshot validator, file-action declarations, source readback, export checks and receipt and publication bounds together. A long-term implementation should use a bounded, cancellable parser and avoid cloning a whole document for each edit.

Boundary cases should include all twelve natural profiles, an uncompressed source near each limit, long text and many rows, compressed CRBX expansion, a bidder import, source preservation, edit, undo and redo, save, close and reopen. Run them through actual native Hub and transpiled WASM guest with multiple work grants and cancellation, and verify memory grants and progress. Compare decoded contents and source bytes against independently generated fixtures. Check full installed desktop behavior as well as direct codec and browser-page behavior.
