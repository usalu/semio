# Remote Rust test routing audit

The supported front door is `repo test-file --dry-run --json -- <path>...` to prove each declared route, followed by `repo test-file --remote-only -- <path>...` for automatic placement, or `repo fleet run --on <worker> test-file -- <path>` for a selected worker. `repo test-rust <crate>::<module>::<test>` is a separate exact Cargo-filter front door, but an exact filter must be proven against the actual mounted module path; a zero-test Cargo run is not evidence.

The candidate test sources are:

- Note file projection: `✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🔨️modules/🧩️widgets/📎️file/🧪️tests/🔬️unit/🦀️.rs`, mounted under `widgets::file::tests` by package `semio-s-artifact-note-note-widgets-planning`.
- Note relative/absolute connector mutation: `✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs`, owned by `semio-s-artifact-note-note-mutations`.
- Note nested update/replay: `✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖊️ink-apply-events/inline-edits-tests.rs`; its `#[path]` module is mounted inside ink-apply-events, so the file route must discover its actual owning target.
- WGPU connector: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🧪️tests/🔬️wgpu-ink-canvas/🦀️.rs`, mounted as `ink_canvas_tests` by `semio-renderer-wgpu-scene-ink`.
- WGPU attachment fallback: inline `download_status_preserves_metadata_and_has_no_control_region` in `🎞️Scenes/🎯️targets/🧊️wgpu/🖋️ink-canvas-render/🧩️ink-preview/🦀️.rs`; this is a production module with inline tests, so do not assume test-file accepts that path until its dry-run reports a declared route.

The local five-file dry-run waited for host capacity without producing a route; the owned attempt was cancelled without launching a runtime. Two `fleet run ... --dry-run` spellings were rejected by the remote-operation parser before placement; the generic help's dry-run wording does not prove that `test-file` accepts it as a fleet argument. Therefore these are candidate commands, not verified executable suite routes, and no remote build was launched. Retry the local dry-run when admitted; inspect each resolved package, target and filter, especially the inline sources, before executing.

`repo fleet status --section=hosts` at 06:15 UTC showed `g1-m14` free with a fresh 24-second host sample and 54 GiB disk, but this is resource telemetry only. A compatible worker must also have the current replicated source cut, native Rust target/toolchain and dependency pins, ready authenticated launcher, sufficient admitted memory/disk and the declared test operation. `repo fleet why-not-ready m14` panicked at `bounded roster observation`, so readiness was not established and no worker is recommended as proven compatible. Check readiness and the exact source digest again at dispatch; do not infer freshness from the host sample.
