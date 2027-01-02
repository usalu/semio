# Window manifest retirement work

The active framework change makes `CanvasManifest` and `SceneContent<CanvasChunkText>` implement `RetireOwned`. `SceneContent<S>` and the scene-page carriers accept a generic shared-text owner; unrelated domains keep `Arc<str>` and do not copy source payloads. Manifest chunks use `CanvasChunkText`, an `ArcLease<String>` owner which adopts the joined `String`, shares borrowed content pages, and declines count-based cold retirement. Content references and fresh-chunk logic retain their formats.

Changed framework paths:

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🗺️canvas-manifest/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🧪️tests/🗺️canvas-manifest/🦀️.rs`

No dependency or Cargo.lock changes: the framework window crate already depends on `semio-framework-value`, which exports `ArcLease` and the retirement derive.

Other products use SceneContent with `Arc<str>` and require no type/source conversion in the generic route: BIM editor world and world render; CAD edit; Remodel editor/viewer model and IO views; Raster scene-projection; GLTF viewer surface viewport. The exact insertion call sites were sent to the coordinator. Draw has no direct SceneContent insertion outside the manifest.

Limits: original render still allocates Arc headers, chunks, maps and text synchronously; `CanvasChunkText::from(String)` does not charge a birth grant. Existing rebuild, patch, map replacement and transient drops still require a separately designed paid displacement lifecycle. `SceneContent<CanvasChunkText>` clones must remain under owned retirement custody if they might outlive the manifest; temporary render clones are safe only while the original manifest remains live. The type currently permits ordinary public Clone/drop, so callers must not treat a completed manifest retirement alone as proof that an external alias retired. Editor integration must maintain this custody and must not claim these existing mutation paths are fixed.

The repository Rust test invocation and a parser-only rustfmt check were cancelled while queued behind long-standing host memory reservations; no compilation, parsing or alias test has run. Test additions check the generated retirement bounds and borrowed pointer identity, and drive cancelled original-retirement of a manifest followed by its surviving alias. Independent existing JSON chunk fixture and scene-resource oracle remain in place. Low-grant/refusal and caller teardown must also pass before a release claim.
