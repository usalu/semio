# Map import persistence trace

Strict Chromium run `20261231T183011541Z-12558-iqnm4q` imported six map features and performed buffer, undo and redo in memory, but reported `Not saved yet` and after reload saw the original 305 features. This distinguishes a persistence failure from a mere delayed save label.

The GIS map import `exchange::published` emits the feature operations as `Emit::mutations`, plus a view-only fit-selection effect. Successful undo and redo are evidence that an in-memory history path works; they do not prove browser attachment, persistence or the host’s history projection.

Host dispatch applies immediate history patches to the target program; the operation completion subscription applies completion patches by the same `(pluginId, instanceId)` key before refreshing effects. `watchFirstDocumentEditV1` tracks history change after input, but its caller intentionally bypasses that watcher when browser document library mode is selected, which owns separate startup and attachment. Runtime observations of the actual mode, selected owner key, completion patch acceptance and active persistence binding are needed before concluding where the fault lies. No Rust actor defect was established and no source was changed.
