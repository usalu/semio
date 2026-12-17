# Sourcing TS suites, 2026-12-14 (after dependency restore)

## Enumeration
51 files named `🟦️.ts` or `*.test.ts` (list: `🗑️generated/ts-suites/list.txt`). Only 7 are suites (test bodies); the other 44 are source modules or oracle libraries that import no test runner, so `repo test-file` refuses them ("No rule ... gives ... a runner").

## Results
| Suite | Result |
|---|---|
| `🌎️hub/🧩️compositions/🪵️sourcing/🧪️tests/🟦️.ts` | 2 pass, 0 fail (initially 1 pass, 1 fail) |
| `✏️s/🔌️plugins/🪵️sourcing/🧪️tests/🧭️dev-route/🟦️.ts` | 3 pass, 0 fail |
| `.../🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🎬️demo/🧪️tests/🧩️example/🟦️.ts` | 1 pass |
| `.../✏️editor/📚️examples/🎬️demo-session/🧪️tests/🧩️example/🟦️.ts` | 1 pass |
| `.../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts` | 1 pass |
| `.../🧬️schema/🧪️tests/🪪️document-contract/🟦️.ts` (exports `testCurationDocumentContractOracle`, no runner) | oracle executed directly via `repo tools exec bun -e`: OK (6 snapshots, 3 diffs matched) |
| `🗂️curation/🧪️tests/🔬️rust-package-commands/🟦️.ts` | not a test: command module (`runOwnedVerifyScript`), nothing to run |

Total: 8 test cases pass (2+3+1+1+1), 1 oracle OK, 0 failing.

## Fix
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/📋️constraints/🔣️.json`: registered the missing owner `🌎️hub/🧩️compositions/🪵️sourcing/Cargo.toml` as `runtime`; the hub test expects every Sourcing component owner in the `runtime` profile group and it was unregistered.

## Caveats
- `repo test-file` reads a source snapshot that did not pick up edits made after 14:02 (digest `5ec514e583bb` stayed unchanged, 0 files copied; the replica changelog stopped at 14:59 and the macOS `fsevents` daemon is at 6.8 GB). So `test-file` still reports the hub suite as failing; the fix was verified on the live tree with `repo tools exec bun -- test ./🌎️hub/...` (2 pass). It will pass in `test-file` once the snapshot refreshes.
- One run with `SEMIO_REPO_SEAL=promote` attempted to promote the tool implementation; the tool refused (candidate failed the hub suite), nothing was promoted.
