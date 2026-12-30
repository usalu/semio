# Grid2D rule endpoint authoring

Grid3D already supports changing both endpoints in its schema, mutation, diff and inverse. Grid2D now exposes Tile A and Tile B for rule editing in English and German, carries both values through command dispatch and the text and binary replay codecs, validates referenced tiles and semantic pair/direction uniqueness, emits sparse endpoint patches, and restores both endpoints in the inverse. The inspector toggle supplies both existing endpoints.

The language-neutral change-rule fixture now changes an endpoint and is replayed by the existing snapshot, diff, canonicalization, and inverse-law tests. Additional Rust tests cover a serde_json row-update oracle, unknown tile rejection and duplicate pair rejection; the editor dispatch test checks both endpoints. AJV validated the mutation against the JSON schema and an independent JavaScript row-update oracle matched the committed after snapshot. The focused Rust test route was identified by `repo test-file --dry-run`; it was not run because the host release build is queued and this test invokes a native Cargo build. Python jsonschema was unavailable; AJV provided the third-party schema check.

`repo format --check` could not run because the pinned Prettier is not installed.

Replay review also updated the Python mutation twin and TypeScript, GraphQL and protobuf declarations. Python replay passes all 21 mutation vectors. The handwritten text and binary codec paths both carry the new fields; no old Grid2D rule bytes or additional manual invocations were found in the tracked Grid2D tree. Binary tag 15 is unchanged, and the payload intentionally changes without legacy decoding.
