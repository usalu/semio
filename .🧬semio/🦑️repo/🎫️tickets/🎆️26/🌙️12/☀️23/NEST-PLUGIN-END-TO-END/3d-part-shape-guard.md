# Spatial part-shape concurrency

`ChangePart` carries the part ID, expected shape and replacement shape. Its mutation admission rejects a changed shape, and its inverse requires the replacement shape. Its sparse diff changes only shape, composing independently with metadata and quantity; direct cold diffs remain base-specific, matching `ChangeContainer`. The JSON, GraphQL, protobuf and TypeScript contracts, history target, fixture goldens and Python oracle use the same representation.

`spatial-part-shape-guard-check.py` compiles the actual mutation diff, inverse and part patch implementations, and checks stale rejection, quantity/metadata preservation, inverse and both composition orders against a SQLite guarded-update reference. The existing Python oracle passes 33 snapshot cases and 37 mutation vectors. Nest source preflight read 43 crates and refused none; `repo limits` reported zero over. Native full-workspace tests were not run while release verification is active.
