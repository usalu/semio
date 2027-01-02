# Draw writer crate source limit

The 67 KB PDF writer is now an independent leaf crate, `semio-s-artifact-draw-drawing-write-pdf`. The original `serializers::artifacts::pdf::v1_4::any::write` path re-exports that crate, so callers and serializer registration keep their existing API. Its existing native tests remain alongside the original source and now belong to the PDF crate. Their nine runtime fixture paths were rebased to the new manifest; all nine resolve, as do the fifteen compile-time includes.

The shared work storage bridge and scope geometry are a small independent crate, `semio-s-artifact-draw-drawing-write-support`. The parent writer and PDF leaf both use that crate; its dependencies go to the existing model, scene, IO and framework layers, with no dependency back to either writer. Existing SVG/EPS paths use the shared crate through root aliases. The previously present scope-geometry source was not mounted in the old root despite PDF/EPS imports; the new shared mount provides it.

`repo limits --strict` reports nothing near or over for the writer, PDF and support compile units; before extraction the writer was reported at 315474/262144 source bytes. `cargo metadata --offline --no-deps` successfully recognized the workspace. Offline Cargo lock regeneration waited behind host recovery and the capacity queue (20270101T065432878Z-96595-gvphbw) and was stopped; all five lockfiles containing the Draw writer were reconciled with the two new package records and dependencies, and the Draw writer manifests pass `repo limits --strict`. Cargo `--locked` resolution and native Rust tests still require a managed capacity slot; do not treat static checks as a compiled result. Blocker `g1-m10-1130` records the capacity friction.

Production changes:

- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.toml` and `Cargo.lock`.
- Under `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/`: `🦀️.rs`, `📦️packages/🦀️rust/Cargo.toml`, `🧵️serializers/🎟️work/🦀️.rs`, `🧵️serializers/🎟️work/📐️scope-geometry/🦀️.rs`, new `🧵️serializers/🎟️work/📦️packages/🦀️rust/Cargo.toml`, `🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🦀️.rs`, `🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🧵️write/🦀️.rs`, and new `🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🧵️write/📦️packages/🦀️rust/Cargo.toml`.
- Dependent workspace locks: `✏️s/🔌️plugins/📏️layout/🏭️bridge/Cargo.lock`, `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.lock`, `✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock`, and `🌎️hub/Cargo.lock`.
- PDF native tests `🧵️write/🧪️tests/🦀️.rs` and `🧪️tests/🔏️digests/🦀️.rs` changed only their manifest-relative fixture paths; existing tests are preserved in the leaf.

Release provenance must include the two new manifests and existing PDF writer/support sources in the native producer input closure. No git mutations or additional worktrees were used.
