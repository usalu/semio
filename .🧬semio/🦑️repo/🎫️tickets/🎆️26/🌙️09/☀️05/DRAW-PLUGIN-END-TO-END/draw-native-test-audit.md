# Draw Native Test Audit

The production manifest is 🌎️hub/🧩️compositions/🖍️draw/🧩️component/📦️packages/🦀️rust/Cargo.toml, owned by 🌎️hub/Cargo.toml and its lock. Its sole cdylib source calls plugin_exports!(DRAW_MOUNTED_OWNER_POLICY, plugin, DrawApps). Although it contains no handwritten tests, it has a generated native #[test], descriptor_is_fresh: the macro chain reaches __semio_plugin_descriptor_fresh_test!. This installs the actual Draw plugin, assembles its descriptor, checks the authored packed descriptor, and verifies disposal and terminal cleanup. WIT actor exports are gated on target_arch=wasm32 and target_env=p2; the native test does not execute the Wasm guest ABI or prove a drawing command handler.

The repository Cargo ingress declares this native selection (not run in this audit):

    repo cargo --store=shared --configuration=prototype -- test --locked --manifest-path '🌎️hub/🧩️compositions/🖍️draw/🧩️component/📦️packages/🦀️rust/Cargo.toml' --lib descriptor_is_fresh

A native type check is the same ingress with check --locked --manifest-path ... --lib. The registered higher-level @semio-tech/draw-plugin:test target first depends on a component build and then routes through runRepositoryCargoTests for semio-hub-draw and semio-hub-draw-guest-tests while holding a component model; it is not the narrow direct native selection.

The independently owned semio-s-artifact-draw-drawing-editor-tests companion mounts 🧪️tests/🔬️unit/⌨️command-laws/🦀️.rs. Its set_active_example_resolves_the_registered_catalogue test calls the real production set_active_example::handle with actual views and session. It asserts the demo exists; every registered example yields exactly one load effect and two interaction writes; empty id yields one effect and the two correct replacement domains; and an unregistered id returns a fault. This is a focused handler-level native test; it does not exercise browser, plugin guest ABI or a real persisted document.

The companion owns the Drawing Cargo workspace, not the Hub workspace. Its exact filtered selection through the supported Cargo ingress is:

    repo cargo --store=shared --configuration=prototype -- test --locked --manifest-path '✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🥣️companion/📦️packages/🦀️rust/Cargo.toml' --lib set_active_example_resolves_the_registered_catalogue

No Cargo metadata, check, compile, or test was run; commands and generated test existence are determined from source, manifests, macro chain and repo cargo --help. A filter cannot by itself reduce compilation of the selected companion crate and its dependencies.
