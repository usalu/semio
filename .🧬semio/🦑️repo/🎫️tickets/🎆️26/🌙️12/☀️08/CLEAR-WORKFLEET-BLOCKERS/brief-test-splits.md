# Brief: test-entry boundary splits (lanes TS1..TS5), 12/12

Read brief-wave-1211.md (rules: FOREGROUND only, Bash timeout 600000 or repo MCP tools, no ticket ops, no git mutations, no sub-agents) and result-bn3.md (ranking + clusters), result-sp2.md / result-sp3.md (split + lock-refresh method), result-xsp.md if present.

Goal: every crate in your clusters measures ≤90 % of each limit INCLUDING test entries (BND counter: `limitsMeasureCrateV1`; BN3's 🗑️generated/bn3/early.ts runs the early check directly with bun: it must pass for `check` and `test --no-run`).

Preferred shape (63/64 crates are over only because of tests):
- Move integration/law tests out of the crate into a sibling test-member crate in the taxonomy (look at existing `*-tests`/`*-laws` crates, e.g. semio-os-store-tests-02, semio-os-flow-vcs-laws, for naming + layout). Large `#[cfg(test)]` unit-test modules that only use the public API move there too; tests needing private internals stay, and if that still exceeds, split the lib along a domain seam (SP2 style).
- No limit raises, no exemptions, no compat shims. Register new crates (workspace members, 📋️build-owners.json, taxonomy names), refresh affected Cargo.lock files via `repo cargo ... -- metadata` (SP3), compile-atomic edits.
- Verify per crate: `repo cargo --store=shared --configuration=prototype -- check -p <crate> -p <new test crate> --tests` and run the moved tests (`test -p <new test crate>`). Report pre-existing test failures separately; don't chase them beyond 15 min each.
- Builds are contended: if your cargo sits at 0 % with no rustc child >15 min, report PIDs in coordination.md.

Output: result-<lane>.md (per crate: before/after measure, what moved, verification), one coordination.md line per crate finished. Use `date`.

## Shared registration files
Edit `📋️build-owners.json` and workspace `Cargo.toml` only with in-place minimal edits, re-read immediately before writing, and verify your entries are still there after every build (a concurrent writer already erased XSP entries).
