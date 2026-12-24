# procedural package: open state

Paused by the coordinator on 2026-12-24 (brief.md, after section 03:08). Resume here when the coordinator says it is this package's turn.

**No cell is done.** All target cells of generation2d, generation3d and process3d are written and mounted; `mesh-matrix.py` reports all three complete (source text only). No Rust or TypeScript test or compile has finished.

Per-cell tables, test targets and unverified assumptions:

- [cells-process3d.md](cells-process3d.md)
- [cells-generation2d.md](cells-generation2d.md)
- [cells-generation3d.md](cells-generation3d.md)

## Fleet attempts for process3d (2026-12-24, about 01:00 to 04:30)

- `test-file` on `🚪️io/🧪️tests/🔬️exchange/🦀️.rs`: first the file was not published ("No such file"); later g1-m16 answered "Could not verify a Cargo test target", although a local `repo test-file --dry-run` accepts it and the io lib includes it. It is the crate's only test module.
- `cargo check ✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d`: never reached a compiler (absent or busy workers, full content store, one run stopped by the pause). Use this form next.

## Next, one artifact at a time

1. process3d: cargo check, fix, run its tests (through `cargo check` or a local turn).
2. generation2d, then generation3d, the same way; then hub (`🌎️hub` lost its references to the removed generation2d PDF crate, not compiled, lock refresh was held).
3. DWG oracle: brief.md (01:05) names `acadrust` 0.5 as a third-party DWG reader and writer. generation3d and process3d DWG tests do not use it yet; add it before calling those cells done.
4. Delete `🗑️generated/`, release the claims on `✏️s/🔌️plugins/🌀️procedural/` and `✏️s/🔌️plugins/🏭️process/` with `--fixed`.
