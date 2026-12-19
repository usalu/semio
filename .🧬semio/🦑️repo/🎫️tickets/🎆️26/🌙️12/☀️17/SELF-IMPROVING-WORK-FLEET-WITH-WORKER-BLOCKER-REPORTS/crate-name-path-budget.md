# Crate Name Path Budget (g1-server-906)

## Symptom
The all-package Cargo budget test (`path-envelope/📐️budget/🧪️tests/🟦️.ts`, "every Cargo package fits the 256 character bound ...") is red, and under `repo test-file` it never produced a verdict.

## Findings
1. **Not a slow test, a wrong checkout.** Under the sealed snapshot the test file runs from `~/.l/<id>/s/repo-N`, which has neither `.git` nor the other 6000 manifests. `trackedFilesV1` ran `git ls-files` there and refused (`path-envelope.tracked-file-list-required`) after 0.9 s. The 33 minutes were queueing for the snapshot and for capacity (`waited 107 s for capacity`, snapshot capture under load 145), not computation.
2. **Real cost, measured at load 145.** `git ls-files --cached --others` over 379k files: 3 to 4 minutes (stat walk). `readBudgetPackagesV1`: 12 to 45 s. `cargoBudgetV1` called the validating `cargoCompilerIntermediatePathsV1` (JSON-schema validation, a set, a sort, a freeze) once per unit, root, target and profile: it was killed after minutes. With the pure path derivation it takes 35 s at the same load.
3. **The two crates are only the start.** `…-catalogue-evaluators-pipe/-tank` (70 characters) are untracked, so a tracked-only measurement does not see them. The 3 offenders documented in `compiler-lane-path-budget.md` were measured with the old 15-character cache directory. The macos lane is now `.cache/x/p-<16 hex>/m/u/l/q000000` (31 + 10 characters, +16 over the old budget), which moved the per-name bound for every output below the lane: each output path holds the package name twice (`build/<package>/<hash>/out/lib<name>-<hash>.<ext>`).

Maximum package name length at the canonical macos root (39 characters), derived from the measured worst path (`2 * name + overhead`):

| Target | Overhead | Maximum name |
| --- | --- | --- |
| host | 146 | 55 |
| component (`wasm32-wasip2`, crates below a `cdylib` root) | 160 | 48 |
| browser (`wasm32-unknown-unknown`, crates below `📺️renderer`) | 175 | 40 |

Offenders on the tracked tree after the two renames: 456 packages (790 root/target/profile rows: macos component 678, browser 79, host 33; linux and windows none). The list is `crate-name-path-budget-offenders.txt`. 275 are `semio-s-artifact-norm-*`, 62 `semio-s-artifact-stdio-*`, about 40 `semio-framework-*` in the browser zone.

## Done
- Renamed the untracked crates `…-catalogue-evaluators-pipe` and `…-catalogue-evaluators-tank` to `…-catalogue-pipe` and `…-catalogue-tank` (63 characters, below the host bound): both package manifests, the evaluators manifest, the en1998 workspace `Cargo.toml` and `Cargo.lock` (re-sorted). No Rust `use` path, schema or project registry named them.
- `budget/🟦️.ts`: `trackedFilesV1` no longer stats 379k files; it subtracts `git ls-files --deleted` from one `--cached --others` listing.
- `path-envelope/🟦️.ts`: new `cargoCompilerUnitPathsV1` (pure derivation, no validation, ordering or freezing); `cargoCompilerIntermediatePathsV1` validates and delegates, so one derivation serves both. `cargoBudgetV1` uses the pure one.
- `budget/🧪️tests/🟦️.ts`: audits the checkout the sealed door names (`SEMIO_SEALED_WORKSPACE_ROOT`) instead of the snapshot that holds the test file.

## Not done (needs a decision)
Renaming the 456 offenders touches about 2500 files (1206 `.rs`, 1110 `Cargo.toml`, 185 `Cargo.lock`, fixtures) in a worktree that 50 machines edit; a partial prefix change (`semio-s-artifact-` to `semio-s-`) would leave sibling families inconsistent and still miss 9 names above 57 and the browser-zone names. The alternatives are a family-wide prefix rule declared in the path-envelope schema (maximum name per target, asserted by the test with the offender list as the diff), or buying the characters back in the lane layout (owned by the darwin lane work, untouched here). Blocker g1-server-906 stays open with this evidence.
