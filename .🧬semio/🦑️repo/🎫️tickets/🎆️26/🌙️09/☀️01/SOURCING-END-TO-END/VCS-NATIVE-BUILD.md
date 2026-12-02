# VCS Native Build

The native hub build reported `E0433` in the VCS composition: the `PluginApp` dispatch macro expands to a reference to `semio_framework_value`, but that crate was only a development dependency. Moved the existing local dependency to `[dependencies]` in `🌎️hub/🧩️compositions/🌿️vcs/📦️packages/🦀️rust/Cargo.toml` so normal library builds resolve the generated reference and tests retain access to it.

Validation: the prior native build log identified the precise missing crate. A warm native build is being coordinated with the presence work to avoid competing compilation lanes.

The subsequent warm native hub build compiled `semio-hub-vcs` successfully; it later stopped on unrelated document-route visibility errors.
