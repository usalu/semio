# Process WASI runtime crates under test directories

The sealed V11 Process unit graph reaches 1,043 locked build units. Three ordinary library build units have source paths under a test directory.

| Runtime build unit | Direct dependent in the Process graph |
| --- | --- |
| `semio_s_artifact_stdio_txt_tests` | `semio_s_artifact_stdio_txt` |
| `semio_s_artifact_stdio_json_tests` | `semio_s_artifact_stdio_json` |
| `semio_s_artifact_stdio_gltf_inferences_projection_tests` | `semio_s_artifact_stdio_gltf_inferences` |

The shortest TXT route is Process component → Process router → Process3d → Process3d IO → OBJ → TXT → TXT unit. The TXT facade unconditionally reexports its production application enum, codec, composer registry, and Editor and Viewer APIs from this unit. The unit's mirrored module tree includes production implementation and gates nested test modules with `cfg(test)`. The JSON unit also exports production schema and codec registration. The glTF projection unit needs the same ownership audit before a move.

Start with a generator or ownership rule that separates runtime implementation from test entry points. Move the runtime modules into their corresponding artifact, IO, and inference packages. Keep language-agnostic fixtures and oracle comparisons in the test taxonomy. Prove the result with a locked Process unit graph, codec and composer-registration laws, and byte-equivalent behavior for the formats exercised by Process. Measure dependency closure and wall time before claiming a compilation benefit. TXT's current public contract requires its production modules, so removing the dependency without relocating that code would break the artifact.

The sealed V11 source and its live build were left intact.
