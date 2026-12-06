# Scoped Edit Health Gate (2026-12-04)

Paths relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules`.

## Design (as audited in EDIT-HEALTH-NAMED-TEST-AUDIT.md)

An exact, resolved invocation hands a typed proof (`Scope`, schema `🤝️shared-worktree/🔁️replica/🚒️edit-health/🧬️schema/🔣️.json`) to the wait. The wait drops a broken lane only when all hold; otherwise the global wait stays.

- Lane covered by the proof (an uncovered lane always waits).
- Failing-file list non-empty and shorter than `maximumFiles` (20): an empty or capped list may be truncated and always waits.
- No failing file is: a file the command reads, below a folder it reads, directly in a folder above those (shared config, barrels), or a path that cannot be normalized (absolute, drive letter, `..`). Paths compare case-insensitively with `\` folded to `/`.

Order stays: fix exemption, then scope filter, then the unchanged poll, cancel, timeout (120 s) and child marker. The proof is computed lazily, only when a lane is broken; a throwing or undefined resolver means the global wait.

Proof sources (`snapshotEditHealthScopeV1`, `📚️library/🏗️build/📸️snapshot/🧊️frozen/📋️used/🟦️.ts`):

- `test-file`: only inert flags (`--json --bail --dry-run --remote-only --`, `--tool/--workers/--lang=`), every argument an existing `.ts/.tsx/.mts` file in the checkout. Typescript lane = complete import closure plus member directories. Unresolved, truncated or dynamic (non-literal `import(`/`require(`) imports give no proof; `--affected` gives none. Rust lane is not covered (always waits).
- `cargo check|test|build|clippy`: `-p/--package` or the manifest package, known flags only. Both lanes = local crate closure from `manifestClosureV1` (path/build/dev deps). No proof for `--workspace`, virtual roots without `-p`, unknown package, unknown flags, `[patch]/[replace]`, root crate `.`.

Residual assumption (documented, same as the snapshot's known-source scope): reads outside the member directory / crate closure at run time (e.g. `include_str!` of a file in another folder, a spawned tool) are not seen.

## Files changed

- `🤝️shared-worktree/🔁️replica/🚒️edit-health/🧬️schema/🔣️.json` (Reach, Scope, Relevance, Resolution, Fixture)
- `🤝️shared-worktree/🔁️replica/🚒️edit-health/🟦️.ts` (types `EditHealthReachV1`, `EditHealthScopeV1`)
- `🤝️shared-worktree/🔁️replica/🚒️edit-health/⏳️wait/🟦️.ts` (`editHealthWithinScopeV1`, `scope` input)
- `📚️library/🏗️build/📸️snapshot/🧊️frozen/📋️used/🟦️.ts` (`snapshotEditHealthScopeV1`)
- `📚️library/🏗️build/📸️snapshot/🚪️door/🟦️.ts`, `📚️library/🏗️build/⌨️command/🏃️invocation/🟦️.ts` (lazy scope passed to the wait)
- `🤝️shared-worktree/🔁️replica/🚒️edit-health/🧪️tests/🧫️fixtures/🔣️.json` (26 relevance cases, 22 resolution cases)
- `🤝️shared-worktree/🔁️replica/🚒️edit-health/🧪️tests/🐍️.py` (independent oracle for both, stdlib only, own minimal TOML reader so it runs on Python 3.9+)
- `🤝️shared-worktree/🔁️replica/🚒️edit-health/🧪️tests/🟦️.ts` (5 new tests, incl. `Bun.Transpiler.scanImports` as third-party closure resolver)

## Measurements

- Gate (fake clock, test "a scoped wait goes on at once..."): disjoint break with proof waits 0 ms; reachable, unproven, resolver-failure or no-scope break waits the full 120 s (policy maximum) as before. Real production before: up to 120 s per run per unrelated break.
- Baseline `repo test-file` of the edit-health test (tree healthy at the time, so no gate wait): 399 s wall, of which 174 s waiting for host capacity and the snapshot clone of 179,045 entries (more than 90 s) into lane repo-4 (log line "lane pin missing or invalid").
- Clone reuse not implemented: the lane pin was missing/invalid, and reuse of a sealed lane needs a proof that no input changed while 9+ files change per run on the shared tree; not safe to add blind in this change. Cheapest follow-up: keep the lane pin valid across runs so only the changelog delta is cloned.

## Tests

`repo test-file` of `🤝️shared-worktree/🔁️replica/🚒️edit-health/🧪️tests/🟦️.ts`: 33 pass, 0 fail (28 before plus 5 new; the first run after the schema change failed on the closed-fixture test as intended, the next failed to load on a duplicate declaration, fixed). Python oracle: 16 routes, 9 folds, 5 deferrals, 26 relevances, 22 resolutions, 0 mismatches. Second run: 148.6 s wall (1.6 s of test, rest snapshot and capacity), `repo --help` still works.
