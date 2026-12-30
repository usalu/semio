# Bounded document revision cursor

`semio_plugin::app::DocumentRevisionCursor` is exported by the shared document window kit. `new(&str)` binds a source identity without retaining a borrow; `remaining_bytes()` quotes the unprocessed byte count, `advance(&str, maximum_bytes)` processes no more than the grant and reports its exact byte count and completion, and `finish(&str)` returns the completed 16 lowercase ASCII hex bytes without allocation. It rejects premature finish, cancellation and source substitution. The caller must retain the bound source unchanged and fund its own source projection and work; pointer/length identity alone does not establish custody. `DocumentWindowKit::text_revision` now uses the same cursor and allocates its final `String` only after the checksum is complete. This provides a bounded checksum primitive, not a complete controlled Tender mutation or PDF action.

Portable fixture `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📃️document/🧪️tests/revision.tsv` covers empty, ASCII, multibyte and canonically distinct Unicode. The actual Rust cursor passed 2/2 standalone source tests at multiple grants and a 4,097-byte case; the existing TypeScript implementation and independent lodash byte reduction passed the same vectors (1/1). A separate thread-local heap observer around the actual Rust source passed 3/3 tests, recording zero allocations throughout cursor construction, hashing and byte-array finish, then one 16-byte allocation for the final string. `repo limits` reported nothing near or over for touched sources. The full window-kits crate was not built.

`repo tools exec --light rustc` waited on a nested 3,584 MB Cargo admission; it was canceled before it ran. The session-authorized direct native fallback compiled the actual source and independent heap fixture:

```sh
rustc --edition 2021 --test '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📃️document/revision.rs' -o '<ticket>/🗑️generated/document-revision-test'
node --test --experimental-strip-types '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📃️document/🧪️tests/revision.test.ts'
```

The heap fixture is `document-revision-heap.rs` in this ticket and compiles the product source by path without copying it. The separate paid PDF proof fixture also gained a `PdfFundedAttachmentProofState: Send` assertion requested by the PDF owner; the actual-source combined suite passed 36/36 offline/locked with its minimal PDF graph model, and the Hub target was released.
