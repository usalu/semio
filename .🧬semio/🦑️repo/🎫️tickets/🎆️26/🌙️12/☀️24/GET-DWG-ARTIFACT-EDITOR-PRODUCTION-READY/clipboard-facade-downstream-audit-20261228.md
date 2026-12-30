# Clipboard facade and downstream audit

The current native kernel owns ClipboardOriginalSource, ClipboardSource, ClipboardSourceOrigin and Effect::ClipboardWriteFromOperation. The framework Rust facade must reexport all three types: plugin completion and WIT conversion require ClipboardSource and ClipboardSourceOrigin, while reactor wire round-trip tests and the layout editor refer directly to ClipboardOriginalSource. The plugin facade reexports the framework kernel module with a wildcard, so these upstream facade exports reach its consumers. The parent owns the facade repair.

Read-only source and Tree-sitter match searches covered framework and application Rust sources. The WIT bridge maps the source-backed variant with its source and origin; tool-run and instance staging reject unauthorized direct source effects; the agent lane classifies them as uncarried. No other definite exhaustive-match compile blocker was found by these structural searches; type-dependent compilation remains necessary. The previous failure log established the facade error, not a clean compile for downstream crates.

The WGPU shell window-actions handler is a separate semantic gap: its ordinary ClipboardWrite arm is followed by a wildcard that drops unrecognized effects, so ClipboardWriteFromOperation is dropped; its native continuation readiness checks likewise only match ordinary clipboard writes. Correct handling requires the source custody contract and should not be replaced with a silent ordinary-write conversion. No renderer or facade source was modified in this audit.

The browser source cut remains pending, so the preview batch is still held and its deliberately failing test is outside discovery. No native compiler was run by this audit.
