# 🧭️ Native authority for the read-only handlers: help, cas status, limits, remote execution

Pattern: [native-authority-data-contract.md](native-authority-data-contract.md). Paths below `🧰️framework/🛍️products/🦑️repo/🔨️modules/`; `build` = `📚️library/🏗️build`.

## ⌨️ Help (`⌨️cli/🧭️repo-cli/📖️help`)
* Cause of declines: byte compare of `📜️script.ts` and the command registry. No safety property: help renders the compiled registry.
* Cause of the 0.2-1 s: **not** the compare. `SEMIO_REPO_PROFILE` showed `mesh.ensure` 245-875 ms of `repo dev|verify --help`.
* Change: compare and launcher-entry check removed; `show_fast_help` also answers workspace commands, before the consent gate and mesh ensure, to stdout, without a checkout. `script-runtime/🦀️.rs` keeps the two calls for `--language` prefixed and `./📜️script.ts` forms (those still pay mesh ensure).

## 🗄️ CAS status
* Cause: `supports_workspace` compared two CAS schemas, the workspace scale schema and the machine policy byte for byte.
* Change: removed (also from the `cache` command and the fleet-status CAS reader). A census or usage receipt with another integer `version` is now reported (`incompatible` in JSON, `INCOMPATIBLE`/`INKOMPATIBEL` in text) instead of silently dropped.
* The machine policy is now the compiled one, as `cache status` already does. Reading the tree's machine policy would need a change across the cache-status crate.
* The TypeScript `cas status` does not print the new notice.

## 🚧️ Limits
* Cause: any semantic edit of `🚧️limits/🔣️.json` sent the command to TypeScript.
* Change: the tree's policy is read, validated against the new `definitions/Policy` in the limits schema, and used (also by the inventory crate). Unreadable or incompatible: exit 2, EN/DE, never applied, never delegated. New module `⌨️command/🎚️policy`.
* `--all`: the **native** path runs (`cli.native` limits 76.4 s of 77.6 s wall; user 5.7 s, sys 26.5 s, measured before this change). [limits-all-diagnosis.md](limits-all-diagnosis.md) is wrong where it calls this a TypeScript scan; the cost is filesystem work and waiting in the native scan.
* Still open: an inventory I/O error still returns to TypeScript silently (`Err(_) => return None`). The TypeScript-spawned inventory worker keeps the compiled policy.

## 🌐️ Remote execution status and cancel
* Cause: byte compares of the build policy, three schemas, the texts and two TypeScript bridge files.
* Judgement: none guards safety. Tokens go only to numeric loopback (enforced in code); responses and bridge frames are validated by compiled schemas. Cancel is a mutation: it now applies the tree's policy, which is what the compare was meant to ensure.
* Change: all compares removed. The build policy is read from the tree and its `remoteExecution` and `remoteCache` sections validated by the compiled `Policy` definitions (new `📊️status/🎚️policy`); incompatible or unreadable is reported. A scheduler report that fails the schema is reported on stderr instead of silently becoming `server: null`.

No TypeScript was removed: every TS path is still imported by other commands or reached for forms the native side does not serve.

## 🧪️ Verification
Compiled (first cargo run, `Finished test profile`): cas-status, limits-command, limits-inventory, remote-execution-status with their test targets. Test executables of that and the following run, executed directly:

| Crate | Result |
|---|---|
| limits-command | 6 passed, 0 failed |
| remote-execution-status | 7 passed, 1 failed: my fixture used a token name without the required `SEMIO_` prefix. Fixture fixed, **not rerun**; the cases after it in that test have not run |
| cas-status | 3 passed, 1 failed (`shared_status_cases`), the new incompatible-receipt test passes |

`shared_status_cases` is stale against the tree, not against this change:
* `budgetCapBytes` expectations (machine policy `hostSharePercent` 50 since 12-17): corrected in `💬️expected.json`, those cases now pass.
* `host-store`: the `cache-host` reserve changed in the CAS schema at HEAD (`reservePercent` 8 to 3, `reserveFloorBytes` 72 to 24 GiB). Expected 16 GiB, computed 52 GiB. **Open**: whoever owns that policy change has to regenerate `🔣️.json` and `💬️expected.json`; later cases have not run.

**Not compiled, not run** (cargo stopped on coordinator request): `semio-framework-repo-cli` (help and its new test, script-runtime calls, execution-status), the `cache` status command crate, the fleet-status readers, the inventory crate's own tests, the CLI binary. No end-to-end run against a drifted tree. No third-party schema validator run over the new fixtures.

`Cargo.lock` got one line (`semio-framework-schema-validator` for the limits command).

Rerun: `repo cargo --store=shared --configuration=prototype -- test --no-fail-fast -p semio-framework-repo-cas-status -p semio-framework-repo-limits-command -p semio-framework-repo-remote-execution-status -p semio-framework-repo-limits-inventory -p semio-framework-repo-cli`
