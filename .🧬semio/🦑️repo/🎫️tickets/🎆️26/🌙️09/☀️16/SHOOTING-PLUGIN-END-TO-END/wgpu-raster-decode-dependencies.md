# WGPU Raster Decode Dependencies

The managed Wasm build reported 19 unresolved imports in `semio-renderer-wgpu-raster-decode`. They correspond to five direct first-party owners already used by the decoder: job, source-turn, pixels, base64, and JSON. The decoder manifest now declares those owners; its `Cargo.lock` stanza records them and its existing `serde_json` dev dependency. No decoder or ownership semantics changed.

Verification: checked every internal dependency name and filesystem target against its actual manifest, checked the exact eight lock entries, and ran pinned Cargo offline locked no-dependency metadata against a ticket-local lock copy. Metadata reported the same eight dependencies. No broad build was started; actual Wasm compilation remains for the coordinated managed renderer run.
