# Source Admission Staleness After Mtime-Preserving Restores

## Findings
Every stat-keyed cache on the source path already keys on change time and inode, so none of them can serve stale bytes after `cp -p` or `utimes`:
- Source admission reader (`native-build/📥️source/🎟️admission/📖️read`): dev, ino, mode, nlink, size, mtime_ns, ctime_ns, plus a 2 s racy window.
- Sealed snapshot reuse (`checkout-snapshot`): re-hashes the live bytes of every file (native worker or descriptor read). No stat shortcut.
- `DigestMemoV1` (`observation/current/memo`): dev, ino, size, mtime_ns, ctime_ns, racy window.
- Unit cache `digestFileV1`: size, mtime_ns, ctime_ns, ino.
- Cargo digest memo: registry crates only.

## Root cause
Cargo itself. Its fingerprint compares the source mtime with the dep-info mtime, so a file restored with an old mtime counts as fresh. Cargo never starts the rustc wrapper, so the unit cache and admission never see the new bytes. Only `touch` helped because it moved the mtime.

## Fix
- Policy constant `checksumFreshness: "true"` in the component-pass schema, which sets `CARGO_UNSTABLE_CHECKSUM_FRESHNESS`. The toolchain is nightly-2026-07-20 and `cargo -Z help` lists `checksum-freshness`.
- Applied in the native build's two Cargo environments (component-pass), in the os component stage (TS and Rust mirror), and in their fixtures and tests.

## Law
`unit-cache/💾️store/🧪️tests/🕰️restored-mtime/🟦️.test.ts` rewrites a file, restores its old mtime and asserts `digestFileV1` re-hashes it. It also asserts the policy constant. It passes. The first full build after this change refingerprints every workspace crate once; the unit cache replays by content.

## Not done
- No real-cargo law (cargo builds were banned). Run the feature-unification and component-stage tests when capacity allows.
- No `repo run repo-mcp:install` (the TS change needs no native rebuild; the Rust mirror compiles with the next component-stage build).
- Mode is not in the unit-cache stamp; it does not affect content digests.
