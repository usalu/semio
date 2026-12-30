# Guarded inspector target dimensions

Primitive target width, depth, height and radius edits now emit the same shape-only `ResizeContainer` mutation as the canvas gizmo. The mutation checks the observed shape, changes only the shape on the current row, and generates a guarded inverse. A peer metadata edit survives both the dimension edit and undo; a peer shape edit causes refusal. Invalid, non-positive and unchanged inputs are rejected or produce no mutation. Mesh scale and primitive shape-kind replacement retain their separate paths.

The language-neutral fixture covers box and cylinder dimensions. Independent SQLite checks pass for all dimensions, concurrent metadata, shape conflict and inverse; an extracted actual Rust dispatch helper passes the fixture. The native test exercises dispatch, conflict, preservation, inverse and invalid/no-op cases but was not run. The modified dispatch file passed parse-only validation; no full native build was started.

The existing topology test for a 250th copy also now uses the canonical `copy:` interaction prefix. Full arbitrary-size stock selection remains a separate pagination/topology problem: the current topology and staging pages cap identities at the spatial instance limit.
