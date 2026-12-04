# Production Test-Named Crates

The retained `w60KwMg` lean Cargo unit graph for `/Users/ueli/.l/3f08/s/bim-native-create-wake` builds both crates for `wasm32-wasip2` with no features. The shortest actual graph routes are:

- `semio_hub_bim_component → semio_hub_bim → semio_s_artifact_bim_model → semio_s_artifact_bim_model_tests_2`.
- `semio_hub_bim_component → semio_hub_bim → semio_s_artifact_bim_model → semio_s_artifact_stdio_svg → semio_s_artifact_stdio_svg_handcrafted_diff_codec_tests`.

Both final edges are ordinary `[dependencies]`: BIM model's `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/📦️packages/🦀️rust/Cargo.toml` line 43 and SVG's `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/📦️packages/🦀️rust/Cargo.toml` line 22. The graph also has many other production parents for the BIM crate and multiple SVG parents. These are actual normal Cargo dependency edges, not test harness units pulled through dev-dependencies.

The names and folder locations are misleading: BIM's `📏️authored/🔗️references/🧪️tests/🔬️unit/📦️packages/🦀️rust/🦀️.rs` mounts production building-element, documentation, library and site/space diff patch modules outside `cfg(test)`; only its authored reference/size/storey test modules are conditional. SVG's `🔺️diff/🧪️tests/🔬️handcrafted-diff-codec/📦️packages/🦀️rust/🪞️mirror/🦀️.rs` mounts production import/export, inference, mutation support, examples and UI schema modules outside `cfg(test)`; the named handcrafted test module is conditional. Removing either dependency as merely a test leak would remove real compiled functionality.

Long term, move the unconditional domain modules into appropriately named production-owned crates and retain only conditional test modules in test crates; redirect every normal and test consumer to the correct owner in one change. Preserve module contracts, compare the before/after production graph, and run independent diff, codec, mutation and example fixtures plus the actual BIM component. This is a structural opportunity, not evidence that such a split will reduce link time or memory. No build was started.
