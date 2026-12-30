# ↩️ Returning files: state, 22 Dec

- New, self-contained (in the tree): `M/🤝️shared-worktree/↩️returns/` (schema, 15 shared cases, Python oracle, core, per-path blob index, scan, declarations, EN/DE texts, tests) and `M/📚️library/🎛️commands/📝️commit/🚫️returns-gate/`.
- Wiring: `ports/returns/wire.py (anchor script; writes only with `--apply`, otherwise checks)` (workspace member and lock, preflight step `returns`, gate in `micro-commit prepare`, `micro-commit explain <path> <reason>`). Applies; turn 15.
- Verified: the 15 shared cases against the Python oracle. **Rust: nothing compiled or run.**
- The counter of returns in the syncing `status` is a3eb3d2cd73e5406e's, built from the replica's own journal (no git history). It has the case list, the oracle and the rules; only "returned exactly" applies to hashes.
- The index over history is not complete at a first preflight: the walk alone takes 35 s (794 commits, 476 MB of output, load about 25), the listing of changed files another 12 to 17 s. Preflight therefore indexes for at most 10 s per run, keeps what it read per chunk of 50 commits, and reports "not checked yet (n commits unread)". The archivist's gate waits for the complete index and shows progress.
- History is read only for a file that equals an older version or misses at least 5 of its lines (560 of 3309 changed files today).
- Not covered: the bundle squash (`repo commit prepare`) adds no content, so it has no gate of its own.
- Turn 15 also applies `ports/clock-identity/9-clock-identity.patch` (verdicts: `ports/clock-identity/fn-addr-eq.md`).
