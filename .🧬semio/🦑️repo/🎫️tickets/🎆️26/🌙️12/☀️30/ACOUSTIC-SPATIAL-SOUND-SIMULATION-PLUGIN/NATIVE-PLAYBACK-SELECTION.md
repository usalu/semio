# Native playback selection investigation

The native headphone transport renders the first source and listener. The specular window has an independently scoped persisted selection, but media export cannot read it.

- `🌎️hub/🧩️compositions/🔊️acoustic/🧩️component/🎧️room-playback.rs` implements `IncrementalMediaExportSpec`, whose `cursor` and `advance` receive the artifact snapshot only.
- `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🎬️media-export/🦀️.rs` constructs that cursor from the retained snapshot.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🛬️lifted/🎬️media-export/🦀️.rs` defines `ArtifactMediaExportJobRequest`: it includes an operation context and snapshot but no configuration or initiating window identity. The operation context contains authority and revision fields, not a selection.
- `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🪟️window-kit/🦀️.rs` creates a media resource identified by controller, app instance, document, output port, revision and generation. It does not distinguish a local selection or change when selection changes.

A correct implementation needs a native media invocation that captures the initiating window or per-user ephemeral configuration as bounded retained input, includes the selected source and listener identity in resource invalidation, and feeds those immutable IDs to the incremental cursor. It must handle invalid or removed IDs explicitly, retain cancellation and bounded output, localize selection controls, and keep exchange exports independent and deterministic. The initiating configuration must be scoped to the playback window rather than borrowing a different specular window implicitly. Framework and transport changes are necessary; choosing a pair from global state, editing the shared snapshot, or presenting controls that do not alter playback would give incorrect multi-user or revision semantics.

The native 3D preview is also a separate window. The existing editor render callback does receive the current window config, so a selection owned by the preview window could be passed to its scene renderer without changing the base rendering API. However, that config view is scoped to the preview window, not the specular window: it cannot directly share the specular window selection. Sharing one selection across these windows requires a separate app-level per-user state or a framework-supported explicit cross-window link. A preview-only selector does not implement selected headphone playback.

## Implementation update

See [native selected-pair audition](NATIVE-SELECTED-PAIR.md) for the authored implementation and current verification. The sections above record the original API gap.
