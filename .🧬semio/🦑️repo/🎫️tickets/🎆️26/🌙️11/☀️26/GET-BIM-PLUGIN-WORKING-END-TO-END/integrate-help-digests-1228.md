# HELP and E2 integrated into ~/.sbct/next (2026-12-28)

## Merged
- HELP: 59 files (48 copied, 4 merged, 7 new). 2 conflicts resolved (command registry `newDocumentArgs` + `hasHelp`, and its call site).
- E2: 51 changed, 18 new. E34 was present. 4 conflicts resolved (export command, SQLite snapshot Rust and TS schema, diff TS).

## Fixed while compiling
- `help` was not re-exported: `🧰️framework/📦️packages/🦀️rust/🦀️.rs`.
- Export command: the sealed path now uses the resolved locale and propagates `delivered`'s error.
- `record` is not an approved mutation verb: renamed `record-exchange` to `update-exchange-record` (`UpdateExchangeRecord`, folder, fixtures, mirrors; tag 26046 and EN/DE label unchanged).
- Stale test without `window_catalogue`: `🛂️manifest/🧪️tests/🔬️app-scopes/🦀️.rs`.

About 130 files in total.

## Check
`~/.sbct/nchk.sh 104`: exit 0, no errors (lib code of the component). Other workers edited the tree at the same time (IFC insert, UI); their in-progress errors in runs 102 and 103 were gone in 104.

`nchk.sh 105` failed before compiling: `failed to download anyhow v1.0.104`. `~/.cargo/registry/cache` and `src` no longer exist, so no offline cargo run works until `cargo fetch` is run. I did not remove them or fetch.

## Tests run
| Test | Result |
| --- | --- |
| `semio-framework-manifest-app-surface` (cargo, includes the Rust help laws), before the native-test hold, from a scratch standalone manifest and lock | 90 passed, 0 failed |
| Help TS law (node, `bun:test` shimmed) | 2 passed, 0 failed |
| IFC merge Python oracle | ok |
| SQLite DDL in Python: loads, 175 tables, TS constant equals the `.sql` | ok |
| TS/TSX parse of 22 merged files | 0 syntax errors |

## Not verified
- No E2 Rust test ran (ifc-merge, export commands, SQLite, mutation conformance). The one attempt was stopped before compiling.
- Not run: BIM editor help law, wgpu browser output and keyboard-scope laws, React component tests, TS type-check.
- Test targets other than app-surface were not compiled.
- Repo checks for crate and component size limits were not run.

## Seen, not mine
The five JSON files of `🧪️tests/🧫️fixtures/🧬️mutations/🔀️mirror-elements/🚧️fixed-hand-stair` are empty (0 bytes).
