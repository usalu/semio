# 🪤️ Compile traps in the wfc editors

Add a line per trap as you hit it.

- `AppRegistration.writable` is private: `the_editor_registers_like_the_component_does` must not read it (fixed in all five editor tests).
- `.try_build()` on UI builders (tree item, input, select, toggle, vector input) needs `use semio_plugin::Buildable;`.
- A new field on a config needs it in the `replace-config` diff literal too (`…/🎚️config/🧬️schema/🧬️mutations/🔄️replace-config/🦀️.rs`), and in the editor's fill tick literal in `…/✏️editor/🧪️tests/🔬️unit/🦀️.rs` when the payload grows.
- A changed preview helper signature is also called by the viewer: `…/👁️viewer/🎭️modes/👁️view/🪟️windows/🧊️preview/🦀️.rs`.
- Run `cargo check`/`test` with `--keep-going` / `--no-fail-fast`: queueing can take 40 minutes, so get every error in one run.
