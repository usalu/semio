# Flow command-palette function choices

The add-widget command exposes a generic `neuronKind` string, while a call requires the exact function ID. The per-function catalogue already supplies that ID. A generic string field does not make the available functions discoverable.

`ArgSchema::String.option_source` describes keys of an object addressed in a document snapshot, not registry or catalogue entries. Its only runtime resolver found in the repository is the time-travel panel (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏪️time-travel/🪟️panel/🔢️pointer/🦀️.rs`, `time_travel_resolve_options`). The general action control (`🧰️framework/🔨️modules/🛂️manifest/🎬️action-types-and-semantics/🟦️.ts`) selects from the options already present; it does not resolve the source. Adding an option source to Flow would therefore present an empty selection rather than discoverable functions.

A complete picker needs a command-palette choice provider connected to the active Flow catalogue, with exact IDs as values and localized function names as labels, and must condition its requirement on the call widget variant. No existing small document-local port found provides those semantics without changing the framework or affecting unrelated widget variants.
