# Original Transfer Delivery Trace

The Shell staging file `📥️original-read.rs` refers to `store_sync::sync::OriginalRequest` and binary `ServerFrame::Original*` variants. A read-only search of current OS Rust sources found no module inclusion or caller for that file; its sibling `🔖️identity-and-types/🦀️.rs` does not mount it. The current sync facade exports no `OriginalRequest`. The stale file should not be restored as a delivery implementation without reestablishing its ownership and current protocol.

The plugin-owned path starts at `📜️declaration/👷️job/🎯️completion-and-owned-context/📖️original-authority.rs` and `📖️original-session.rs`, which use the retained host and request registry to issue scoped `DocumentOriginal*` effects. The registry tracks open, read, close, and abandon ownership.

For React, `🏪️store/👷️worker/🧷️actor-reservation/📖️original-read/🟦️.ts` receives those effects and binds the request to its child, document, binding generation, and current backbone owner. `🏪️store/👷️worker/🖼️canvas-original/🟦️.ts` sends and receives the current original-transfer JSON text protocol using the replication codec. It correlates the socket and request, requires a live document actor and committed frontier, bounds and orders pages, and preserves cancellation and close ownership. Uploads use the separate `📤️original-upload` reservation handler.

The current renderer Rust source search found no mounted `DocumentOriginal*` dispatcher. This observation does not prove a native delivery path works or that no indirect generated bridge exists; it means the orphan alone is not evidence for one. The sync actor is being repaired independently against the current protocol. No production source was changed in this trace.
