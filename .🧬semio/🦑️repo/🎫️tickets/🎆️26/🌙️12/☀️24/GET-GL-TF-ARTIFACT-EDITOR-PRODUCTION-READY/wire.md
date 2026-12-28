# Wire: a file drop port that takes a set

Command arguments beside `fileDrop` and `fileDropBytes` (limit per file), all hidden and optional:

| id | schema | glTF | label EN / DE |
|---|---|---|---|
| `fileDropSet` | number, `max` = byte limit of one set | `4 * commands::import::MAXIMUM_FILE_BYTES` | Dropped set byte limit / Größengrenze eines abgelegten Dateisatzes |
| `fileDropSetDocuments` | string choice | `.glb`, `.gltf` | Dropped document type / Typ eines abgelegten Dokuments |

Suggested Rust: `file_drop_set(accept, documents, maximum_bytes, maximum_set_bytes) -> Vec<Self>`.

The command receives a set like a multi-file pick (`name`, `payload`, `index`, `total`); folder files have relative paths. Without `fileDropSetDocuments` there is no notice about skipped models. The host names the same document `scene_assembly::import_package` opens: shallowest path, then first by name.

# Editor lane

- `fitJson` carries no `once`: the host has no such member. The guest publishes the bounds of the FIRST framing of a document (with `revision` = document stamp) and, while `config.camera` is empty, a `cameraJson` derived from those same bounds, so edits change neither. No `fitJson` once `config.camera` is set.
- Selection lane while a transform utility is armed on movable nodes: `transformMode` (`move`|`rotate`|`scale`), `gumballActive: true`, `gumballTarget` (Z-up pivot). No `gumballLiveDispatch`: one drag is one dispatch and one undo step.
