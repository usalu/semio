# Replica apply crate (Rust): guard, merge, staged puts, index lock, wants

Crate `semio-framework-replica-apply`, package `🔁️replica/🛬️materialise/📦️packages/🦀️rust`, lib `🔁️replica/🛬️materialise/🦀️.rs` (member of the root Cargo.toml). Submodules sit next to their TS twins via `#[path]`: `🛑️apply-guard`, `🔀️merge`, `📥️staged-put`, `🔓️index-lock`, `🩹️blobs`, plus `🛬️materialise/🙋️wants` (queue).

## Done and verified
- Guard: policy from the schema, reserve, judge (en/de message, JS `toFixed` half-up rounding reproduced), `statfs` reader (macOS and Linux layouts, Windows `GetDiskFreeSpaceExW`), cached `Guard` with injected reader and clock. New language-agnostic fixture `🛑️apply-guard/🧪️tests/🧫️fixtures/🔣️.json` (12 judge cases incl. the 475 GiB volume: 6 GiB free is short, 14 GiB is not; 6 cache steps) with schema definitions, python oracle `🐍️.py`, run by TS (7 tests) and Rust.
- Merge: byte-exact Myers merge; limits moved into the schema (`Limits`, TS reads them now). Existing vectors, limits, 20000-line speed check and a `git merge-file` cross-check with 300 deterministic random rounds run in Rust (clean merges identical to git).
- Staged puts: synchronous twin (unix stamp dev/ino/mode/nlink/size/mtime ns/ctime ns, size+mtime elsewhere), existing fixture runs (count/bytes/item, expiry times), plus a changed-source drop test.
- Index lock: judge, `is_git_command`, `works_on`, process table (`ps`, `/proc` or `lsof`, PowerShell with 15 s timeout), reclaimer. All 15 fixture cases and the python oracle pass; reclaimer removes/keeps (holder, growing) on a temp repo.
- Wants: queue (1024, source displaces oldest Git want, Git never replaces a source path), rotating `announcement`, closed record validation, `write_wants`/`read_wants`/`read_others_wants` over the journal `replace_origin_file`. The existing `🩹️wants.json` scenario (3 rounds source coverage, 70 rounds git fairness) passes in Rust.
- `cargo test -p semio-framework-replica-apply`: 14 passed, no warnings. TS: merge 6, index-lock 21, staged-put 1, apply-guard 7, blobs 2, store 9 pass.

## Not done
- `materialise` itself (replace/merge/keep-lost orchestration over the replica tables), conflict ledger, `tendBlobs` repair loop; the real `statfs` is only exercised on this macOS host (Linux/Windows branches compile-checked by reading only); the Windows process-table path is untested.
- Size gate: 8 Rust files, about 58 KB.
