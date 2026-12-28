# Live Rust input audit

Observed 2026-12-26 19:25–19:26 UTC. Read-only inspection; no compilation or production edits.

The drawing exporter serializer imports `semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody` and `semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgEntityBody` at lines 44–45 of `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🖊️dwg/🔖️ac1024/✳️any/🦀️.rs`. Both direct package declarations were absent in `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📤️export/📦️packages/🦀️rust/Cargo.toml` and both edges were absent from the `semio-s-artifact-stdio-semio-drawing-export` record in `🌎️hub/Cargo.lock`. Required package names: `semio-s-artifact-stdio-dwg-snapshot-objects` and `semio-s-artifact-stdio-dwg-snapshot-objects-entities`.

At observation, manifest mtime was 2026-12-26T18:20:56.526154Z, SHA-256 `376c04ebd874c68b106ba0988c7dd409dd2167f9ff7724e57e4351542944eb2f`; Hub lock mtime was 2026-12-26T18:48:57.448723Z, SHA-256 `25a175da0faeb977ba7e0f921f611a7da27bc3b77a31827ab0997c3c803c4c42`. These values describe an observed snapshot and may change under concurrent writes.

The previously reported mesh import/export DXF edges were absent in both their live manifests and Hub lock records at observation. The paint-model record retained canvas, pixels, pixels-adjust, pixel-keys, value, serde and serde_json; the gis2d-features record retained its listed direct edges. This was a targeted check, not a complete dependency or module-path proof. A managed compiler and canonical lock validation remain necessary.


## Stdio documents family, 19:31 UTC

The Stdio owner inherits `semio-hub-stdio-documents` in its dev-dependencies; `🌎️hub/Cargo.toml` maps it to the missing `🧩️compositions/🗄️stdio/🧩️extensions/📄️documents/📦️packages/🦀️rust` and lists both its owner and component as workspace members. The documents directory was absent; all direct path dependencies among existing Stdio composition manifests resolved, and this was the only missing inherited Hub dependency path used by those manifests. No alternative documents package was present under the Stdio composition tree.

This family is authored in `🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🔣️.json` and represented in production-preparation, owner-pairs and shipped-fleet tests. `🌎️hub/🧩️compositions/🗄️stdio/📦️packages/🦀️rust/🛠️prepare/📋️project.json` lists the owner and component manifests and Rust files as preparation outputs. Managed composition preparation is the evidenced generation route. This audit did not execute it or validate source module paths.
