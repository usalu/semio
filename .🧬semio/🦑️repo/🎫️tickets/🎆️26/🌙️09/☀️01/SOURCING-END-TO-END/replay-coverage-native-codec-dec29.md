# Replay coverage native wire codec — 29 December

The referenced native archive module was absent. The codec implements the newly agreed shared wire schema, preserving command sequence separately from the body and decoding canonical bounded varints, UTF-8 documents, byte chunks, states and strictly increasing result indices. Poll `[3, 1, 1]` is the established existing body. The shared schema and fixture cover every variant and malformed inputs.

A standalone Rust check was prepared, but the registered compiler requested 3584 MB and the capacity gate could not admit it; both attempts were cancelled to avoid holding the managed build queue. The native codec has not yet been compiled or run. The two mounted guest modules `plugin-app-impl/🧾️replay/🦀️.rs` and `plugin-exchange/🧾️replay/🦀️.rs` are also absent, so the end-to-end producer remains incomplete.

The exchange dispatcher now advances the mounted app hook with the original context, retains pending commands, checks returned action, sequence and scope, and publishes the bounded correlated reply. A plain fault with no effects becomes an in-band error; failures carrying original receipts propagate intact. A correlation unit test was added, but remains unrun while the native compiler is capacity-blocked.

Source audit: the live mounted hook currently fails closed and cannot produce coverage. Codec variants and hook signatures agree; encoding now checks bounds and index order without decoding and allocating an extra index vector. A fixture-based Rust harness could not acquire even a 512 MB capacity grant and was cancelled. The native frame decoders accept malformed replay reply bodies that the TS codec rejects; correcting the incremental decoder requires a fuel-accounted, resumable validation stage.
