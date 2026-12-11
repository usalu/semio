# WGPU Window Projection Proof

`wgpu-window-projection-proof.cjs` extracts the actual `OriginalWindowViewBinding::compare` and `advance` methods from the reactor source and compiles them with the repository-pinned Rust toolchain. It confirms the shared metadata fixture starts with a stale window, then exercises an analogous Blueprint window: its current `pan` utility is selected, a null utility clears stale focus utility, a foreign window kind is refused, and the active tool is preserved. The check passed.

The harness supplies simplified view types and controlled stubs for source authority, grants, allocation receipts, and retirement. It does not validate those mechanisms, bridge routing, asynchronous guest handling, or renderer behavior. It creates and removes only its own named generated source and executable; the persistent script remains in the ticket.
