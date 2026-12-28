# Process precompile source check

Read-only inspection of the current Process Workpiece Rust changes; no compiler or tests were run.

- `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs`: `ShownPiece.mesh` and `.instance` are owned `json::Value`s. The two filtered iterators yield `&json::Value`, matching `to_string_array`’s `IntoIterator<Item = &Value>` signature in `🧰️framework/🔨️modules/🎒️pack/🔤️json/✍️text-writer/🦀️.rs`. The writer is unconditionally reexported by JSON core and its root. The edit-mode Cargo manifest declares the JSON package directly.
- The cache callback serializes within its borrow and returns owned strings and IDs; it does not return references into the cached `Arc`. The filter closure’s `Option<&str>` is copyable and can be evaluated twice. The pinned Rust version supports `Option::is_none_or`.
- Touch policy authoring derives the Boolean from the selected capability’s existing recipe variants and passes it through `process3d_selection_json`; the JSON builder uses existing framework values. The plugin root unconditionally reexports `SurfaceKind`; the actual Workpiece scene call also uses the `app` path.
- The borrowed-payload test fixture resolves relative to the Workpiece source, and `serde_json` is declared as a test dependency in the edit-mode Rust package.

No specific type, interface, or feature-gate error was established by this inspection. This is source-level evidence only, not a compilation result.
