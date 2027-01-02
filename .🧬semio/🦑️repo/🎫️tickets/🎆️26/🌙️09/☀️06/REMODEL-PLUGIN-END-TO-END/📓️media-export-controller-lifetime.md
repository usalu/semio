# Media export controller lifetime

Native 441 failed E0521 because ActionFactory::new accepts a static controller while MediaView owns a runtime String. The renderer now calls ActionId::try_v1, which copies both identifiers into owned UiText, and keeps the existing Activate binding and window/document/revision/generation/variant arguments. The frozen 460 source contains the old failing call. Rust search found no production call to render_exportable; the wasm host has its own playback-export dispatch and save path, though the shared crate can still compile this function.

Added Rust binding assertions including a runtime controller and serde_json argument checks. Added a language-neutral JSON fixture and Bun/Ajv structural cross-check; 1 test and 9 assertions pass. This does not execute Rust or prove runtime binding behavior; no heavy build was run.
