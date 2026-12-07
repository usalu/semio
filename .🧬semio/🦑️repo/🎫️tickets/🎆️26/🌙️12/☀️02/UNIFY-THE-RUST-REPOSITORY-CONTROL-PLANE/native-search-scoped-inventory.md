# Scope-bound Native Search Inventory

## Production eligibility

At 06:59 UTC on December 6, 2026, the registered shared journal reported `fsevents` for the Codebase walk subtree. Its heartbeat was unavailable, readiness was false, and trust was none. Its rooted exclusions cover repository metadata and tickets. Its named exclusions cover paths named `node_modules`, `target`, `__pycache__`, or `.venv`, including forms whose visibility must be decided by the actual search walker. A literal search scope alone cannot prove equivalence between those exclusions and search visibility.

Public search still reads the live worktree. A native cache consumer needs a trusted same-stream fence around the bounded read, a coverage proof for every relevant descendant and any ancestor marker that affects visibility, and live fallback whenever those proofs are unavailable. Ticket and Git entities remain dynamic and require their own sources.

## Held-handle Rust reader

The filesystem workspace owner now opens a nonempty, exact-spelling relative subtree under its held workspace. The reader retains both the workspace and the resolved directory, checks name-to-handle identity before and after each read, and exposes the identity check for use after a journal fence. It returns sorted workspace-relative physical file and directory paths. It refuses to return a partial observation on cancellation, directory mutation detected during the read, unexpected entry types, cross-device boundaries, symlinks, or a subtree exceeding the smaller of the caller's limit and 4,096 entries. Reads report progress. The scope API produces a raw inventory. Ignore and entity rules continue to belong to search.

The language-neutral fixture covers case-sensitive names, exact before and after rows for physical file and directory renames, and absent or invalid scope names. A second native test swaps the observed directory for a symlink during the read and checks a nonphysical descendant. The independent Bun driver reproduced the shared fixture with `fast-glob` on a real directory tree.

## Native watcher evidence

An isolated `semio-repo-watch` binary with SHA-256 `001b9be38a66301117c4f7a5b5226f77f98ba7317ff73ced085f4cc8dfda6560` reached ready on macOS with complete coverage for the fixture. The gated test drove the TypeScript covered cache with the independent physical projection. It observed a cold miss, reused the unchanged subtree, rescanned after file and directory renames, reused the changed result, and rescanned when a file moved out of scope. The expected rows matched on every call and the sequence made exactly three scans. This test exercised the real watcher and covered fences without reading from a shared resident cache.

Generated receipts were recorded under `🗑️generated/routes` as `search-scoped-inventory-live-coverage.log`, `search-scoped-inventory-oracle.log`, and `search-scoped-inventory-native-watch.log`.

## Native Rust verification

The repository gate admitted the framework workspace Cargo test on macOS. Both selected tests passed against the current source, including cancellation during a read and a physical directory replacement from inside the progress callback. The compiler receipt is `🗑️generated/routes/search-scoped-inventory-native.log`.
