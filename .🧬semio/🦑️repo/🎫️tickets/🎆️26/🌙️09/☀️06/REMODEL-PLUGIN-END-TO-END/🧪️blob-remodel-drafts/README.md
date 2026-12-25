# Remodel on blob references: drafts

No live or `~/.rb/rm` file is changed. Base hashes (`git hash-object`): `patches/base-hashes.txt`; all four patches passed `git apply --check`
when written. The patches do not compile on their own: every user of the changed fields breaks until the parts below exist.

| Part | State |
|---|---|
| `packed-geometry/` schema, `codec.ts`, `oracle.py`, `fixture.json`, `codec.test.ts` | TS: 4 tests pass (bytes equal Python `struct`) |
| `packed-geometry/codec.rs` | never compiled |
| `patches/` ImageAsset and cloud/mesh references (Rust, TS) | apply-checked only |
| `import-command.rs`, `import-session.rs`, `import-job.rs`, `readers.rs` | never compiled; job `InteractiveJob` impl and revalidate job are described, not written |
| `import-laws.json`, `import-laws.rs` | fixture checked for self-consistency; finalize/undo/abort harness not written; needs a small jpg fixture |
| `content-leaf-removal.md` | inventory only, no patches |

Still unwritten: mesh producers/consumers on `PackedGeometry` (replaces the mesh child and `MeshPacking`), texture and video import,
`ToolRunDefinition` registration, mutation twins, GraphQL/proto/SQLite twins, regenerated fixtures.
