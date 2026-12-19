# Compiler Lane Path Budget (g1-server-226)

## Symptom
`repo run repo-mcp:install` refused after about 8 minutes of Cargo planning: 516 selected Cargo compiler paths exceed 256 characters. Example: `.cache/compiler/darwin/parent-<sha1>/m/u/l/q129280/z/uuuuuuu/<rcgu name>`, 271 characters at a 26-character workspace root.

## Where the layout is declared and composed
| Segment | Declared in | Composed by |
| --- | --- | --- |
| `.cache/compiler/darwin/parent` (partition directory) | `📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json`, `partitions.darwinCompilerParent.directory` | `repositoryPartitionBaseDirectoryV1` |
| `-<sha1>` (funded child sibling, 40 hex) | `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📍️sibling/🧬️schema/🔣️.json` (`hashPattern`) | `nativeStorageSiblingDirectoryV1` (TS), `sibling/🦀️.rs` (Rust twin), Python oracle |
| child key = first 40 hex of a sha256 | hard-coded `slice(0,40)` in `🏗️compiler/🍎️substrate/📍️layout/⚓️active.ts` | `repositoryFundedDarwinCompilerPlacementV1` |
| `/m` mount, `/u` unit cache, `/l/q129280` lane, `/z/uuuuuuu/<file>` codegen temporaries | sibling schema (`mountDirectory`), unit-cache schema `Policy.layout`, path-envelope `Policy` (`temporaryDirectory`, `temporaryAttemptCharacters`, `temporaryFileCharacters` = 143) | `cargoCompilerIntermediatePathsV1` in `🏗️native-build/📏️path-envelope/🟦️.ts` |

## Why it grew
The path-envelope budget (`📐️budget`, `Budget.cacheDirectory = ".cache/b/r/m/u"`) modelled the Linux and plain-store layout on every platform. The darwin compiler lane lives in a funded sibling image of the dedicated parent, so its real prefix is 60 characters longer than the budget assumed (`.cache/compiler/darwin/parent-` + 40 hex versus `.cache/b/r`). The 143-character rcgu file name (the rustc file name bound) did not change. The longest codegen temporary therefore went from 218 characters in the budget (root 39) to about 270 on a real darwin lane, and nothing in the schema or tests noticed, because no test composed the darwin layout. The older release-lane work on the source cut (g1-server-220) only exposed it, because installs now reach Cargo planning.

## Redesign (schema-first)
- Partition directory `.cache/compiler/darwin/parent` becomes `.cache/b/x`: one level below the existing `b` namespace instead of three levels.
- Funded child key is now a short content-addressed token: 16 hex characters of the same sha256, declared as `childKeyCharacters: 16` in the darwin substrate schema (`🍎️substrate/🧬️schema/🔣️.json`). `active.ts` reads it.
- Sibling protocol: `hashPattern` is `^[a-f0-9]{16,40}$` with declared `hashMinimumCharacters` 16 and `hashMaximumCharacters` 40. Other users (Nx shards, native cache) keep 40. TypeScript reads the pattern from the schema, the Rust twin (`valid_hash`) reads the two limits from the schema, the Python oracle uses the same range.
- Path-envelope `Budget` now declares the layout per platform (`roots[].cacheDirectory`, macos `.cache/b/x-{sibling}/m/u`), `siblingCharacters: 16` and a root-length allowance `rootAllowanceCharacters: 56`.
- The lane directory is now `.cache/b/x-<16 hex>/m/u/l/q######` (31 characters before `/l`), 39 characters shorter than before.

Worst case, macos at the allowance root (56): 56 + 1 + 31 + 3 + 7 + 3 + 7 + 1 + 143 = 252 characters. Real 27-character root: 223.

## Tests
- New `📏️path-envelope/📐️budget/🧪️tests/lane.test.ts` (no checkout, no git): derives the darwin layout from the cache budget policy, sibling schema and substrate schema, asserts they agree, computes the worst codegen temporary below the allowance root of every platform both in closed form and through `cargoCompilerIntermediatePathsV1`, asserts the 256 bound, and asserts the funded placement of a workspace at the allowance root has the budgeted lane length.
- Sibling corpus: a placement row with a 16-character token and a bad-hash row with 15 characters, in the TypeScript, Rust and Python oracle runs. TypeScript test asserts `hashPattern` equals the declared limits.
- Rust: `cg.sh test -p semio-framework-native-storage-sibling` passes (3 tests).
- Not changed in meaning: the all-package Cargo budget (`📐️budget/🧪️tests/🟦️.ts`) still measures the canonical roots, now with the platform layout. It was already red at HEAD for the new `…-evaluators-pipe/-tank` crates (3 units over 256 on macos, 2 on linux with the old layout, measured on 6636 packages); it also builds its file list with `git ls-files --others` and does not finish in a reasonable time under the sealed snapshot. Renaming those crates is a separate task.

## Leftovers
The old images `.cache/compiler/darwin/parent` (43 MB) and `parent-5d95a482...` (2.9 GB) are orphaned by the new path and have to be detached and removed once no running command uses them.

## Install and blockers
See the end of this file (appended after the install).

## Fence follow-up (worker-compiler-faults.md)
`.cache/b/x` made the compiler fence `.cache/b`, the shared namespace (mode 0755), but the host commitment demands a private 0700 fence: every worker refused with "Canonical account-owned Darwin compiler fence required". The partition directory is now `.cache/x/p` (fence `.cache/x`, same length), declared in the cache budget policy and the path-envelope schema; `lane.test.ts` asserts the fence is not shared. Images born at `.cache/b/x*` (none expected) are orphans.

## Install attempt (not completed)
`repo run repo-mcp:install` queued behind peer installs for about 35 minutes, then (after five memory-preemption retries and sealed-snapshot promotions) stalled in `build:neutral-child`: the child used no CPU for 30 minutes and the run ended with exit 124 before Cargo planning. The lane budget is therefore verified by the schema fixture tests (`lane.test.ts` passes under `SEMIO_LANGUAGE=en repo test-file`, sibling TS and Rust tests pass), not yet by an end-to-end install. The native-fallback tests (including the two real-cargo ones) pass: 14 pass, 0 fail. `test-rust semio-framework-repo-blockers` was not run (needs a successful install). A new blocker was reported for the stall. g1-server-226 and g1-server-221 are left open (221 was not reached; its fix is conditional on the install failing there).
