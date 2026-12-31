# Frozen Nest source drift audit

The frozen checkout /Users/ueli/.l/3f08/c/40b90f433530 differs in eight rows from the old component source receipt at /Volumes/SemioBuild/state/b/p/m/browser/release/component-models/68a960d7d340191bcdd9a9a5/373914aefd188b4fb9300251/🧾️sources.json. Old semantic descriptor SHA-256: cb2b675a6632fd38c3fa15055ae1af6b06c1f1c0571c6b8874a000093ef9f7c8. Old source bytes were unavailable, so exact semantic deltas and compilation cannot be established from hashes.

The changed staged render projections call the app's window engagement projection during render (projections/🦀️.rs:153–200). ArtifactPendingView carries peer overlay, observation time, and window configuration (artifact-view/🦀️.rs:32–54). These paths can affect initial rendering or polling. The changed natural-file importer governs file-import jobs (natural-file/🦀️.rs:60–100), and derived replay probe governs incoming history validation (replay-probe/🦀️.rs:70–85,188–264). The editor trait also defines examples and associated declarations used in manifests (artifact-editor-trait/🦀️.rs:70–80), so descriptor equivalence cannot be inferred. Compare the newly emitted semantic descriptor and exercise actual boot after the canonical new-cut release; a matching descriptor alone does not establish runtime equivalence.

Changed rows:
- 🌎️hub/Cargo.lock
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🔭️derived-replay/📦️packages/🦀️rust/Cargo.toml
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🔭️derived-replay/🔏️replay-probe/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🔭️artifact-view/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📥️natural-file/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/🪟️projections/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🔣️mutation-authority.json
