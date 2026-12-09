# Root junk: writers, fixes, removals

(Test results appended at the end.)

## Junk families, writers, fixes

| Family | Writer | Fix |
|---|---|---|
| `--print/seen.json`, `-vV/seen.json` | Stub rustc in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/👷️worker/🧪️tests/🟦️.ts`: `args[args.indexOf("--out-dir")+1]` is `args[0]` when the flag is absent (probe calls `rustc -vV`, `--print ...`). | Stub exits 0 when `--out-dir` is absent. |
| `fl/reachable` | `unit-cache/🛰️fleet/📡️client` `readFleetSettingsV1(root, ...)` joins `fl` onto a relative or empty state root. | Non-absolute root turns the fleet tier off. Test added. |
| `units/sealed/...` | `unit-cache/🏛️seal` `sealModulesV1` and `leaseSealedV1` used `resolve(root)`, so an empty or relative cache root resolved against cwd. | New `sealStoreV1` refuses relative roots and source checkouts. Bilingual text added. Test added. |
| `workspace/.🧬semio/.../commands.json` | `dashboard/🖥️terminal` unit tests built `Dashboard::new(.., "workspace".into(), ..)`. The inventory refresh then wrote the cache under cwd. | Tests use `workspace_root()` below the test artifact dir. |
| `rel/x.rs` | Ticket oracle `components-port-stage-1-6-oracle.ts` wrote the relative case's disk file at cwd. | Oracle writes it under its temp workspace, chdir's there, restores cwd. |
| `offload-reachable.json` | `writeOffloadMemoV1` before the checkout-root guard (`offloadMemoRootRefusalV1`), dated 2026-11-30. | Already fixed by that guard, with test vectors. Stale file removed. |
| `semio_plugin_instance_dispatch.long-type-*.txt` | rustc run directly without `--out-dir` (2026-11-21). Verified with a probe: with `--out-dir` the dump lands in the out dir, so Cargo builds into `.cache/b/r/...` are fine. | No rustflags change. `-Z write-long-types-to-disk=no` in `.cargo/config.toml` would change fingerprints and the unit-cache keys of the whole fleet (the compiler ingress policy says to avoid that). `*.long-type-*.txt` was already gitignored and the new root-hygiene gate now fails on it. |
| `undefined/`, `T/` | Agents' ticket scripts with an undefined path variable or `T` as a directory (no repo writer found). | Reports moved. Root-hygiene gate catches new ones. |
| `native/build-ifc` (CACHEDIR.TAG), `holder/`, `fieldcov.json`, `,`, `err.txt`, `fleet.err`, `tree`, `🧬semio-tmp-unused` | Ad-hoc agent commands (a relative `CARGO_TARGET_DIR`, redirects, a ticket script run at the root). No repo writer found. `fieldcov.json` differs from the NORM ticket's own copy. | Removed. Root-hygiene gate added. |
| `.%F0%9F%A7%ACsemio/` (not in the list) | Percent-encoded copy of a ticket's `🗑️generated` screenshots (6 PNGs, GET-FEM-PLUGIN ticket). | Removed. |

## Moved
- `undefined/audit-fleet-state-cache-ledger.md` to `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/WORKERS-READY-WITH-LOW-RESOURCES/` (sibling `audit-fleet-*` reports, topic and date match).
- `T/repo-import-gate-stale-closure-2026-12-07.md` and `T/js-dependency-build-latency-2026-12-08.md` to this ticket (unclear topic or date match).

## Deleted (plain `rm -rf`)
`,` `--print` `-vV` `T` `undefined` `err.txt` `fleet.err` `tree` `fl` `native` `rel` `units` `workspace` `holder` `🧬semio-tmp-unused` `fieldcov.json` `offload-reachable.json` `semio_plugin_instance_dispatch.long-type-14902787590414333937.txt` `.%F0%9F%A7%ACsemio`. `holder` and `units` were gitignored machine state with no open files and a dead lease pid.

## Left in place (unsure)
`.65f3869`, `.72d3b0d` (ignored 600 KB hex-named files, possibly bun temp files; allowed by the hex pattern), `.repo/retry-hits.txt` (tracked, empty), `media/` (ignored), `🐍️.py`, `🟦️.ts` (tracked root stubs).

## Root-hygiene check
`repo verify root-hygiene`, also run in `verify gate`. The policy system (`verify`) has no Rust twin, so none was added.
- `🧰️framework/.../🎛️commands/✅️verify/🧹️root-hygiene/🔣️.json` (explicit allowlist)
- `.../🟦️.ts`
- `.../🧪️tests/🟦️.ts` and `.../🧪️tests/🔣️.json` (vectors, plus an independent Python oracle and a live-root test)
- `.../📖️texts/🔣️.json` (3 bilingual messages)
- `.../✅️verify/🟦️.ts` and `.../🏁️gate-lanes/🟦️.ts` (dispatch and gate)

## Changed files
- worker `🧪️tests/🟦️.ts` (stub)
- `unit-cache/🛰️fleet/📡️client/🟦️.ts` and its `🧪️tests/🟦️.ts`
- `unit-cache/🏛️seal/🟦️.ts` and `🧪️tests/🟦️.ts`
- `⚡️caching/📖️texts/🔣️.json`
- dashboard terminal tests `🧪️tests/🔬️unit/🦀️.rs` and `📊️fleet/🦀️.rs`
- ticket oracle `components-port-stage-1-6-oracle.ts`
- root-hygiene files above

## Commands and exit codes
- read-only `git ls-tree`, `git grep`, `git log`, `git check-ignore`: 0
- `rustc +nightly-2026-07-20` long-type probe in the scratchpad: 1 (the type error is deliberate), file found in out-dir only
- `mv` x3: 0
- `rm -rf` of the junk list: 0

- `repo test-file` root-hygiene + seal + fleet client (first run): exit 0 as a command; root-hygiene 4/4, fleet client 3/3, seal 16/18 (the two failures are the item below).

## Follow-up verification (coordinator request)

### The raw `invalid caching.cargo.does-not-load` key
- The catalog entry exists in en and de (`⚡️caching/📖️texts/🔣️.json`) and the lookup is intact. `RepoErrorV1.message` is by design a machine line.
- Production bug: `unit-cache/🏛️seal/🟦️.ts` built blocked rows from `String(error.message)`, so users saw the machine line inside the "no sealed snapshot" refusal.
- Fix: new `errorTextV1(error, language)` and `errorTextsV1(error)` in `🧰️framework/🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts` (re-exported from the package entry `📦️packages/🟦️typescript/.../🚨️error/🟦️.ts`). A refusal renders from its catalog (en / de), never as its machine line.
- Applied to: the seal block rows (2 sites), the cache retirement and relief messages in `unit-cache/🧹️gc/🗓️schedule/🟦️.ts`, and the unavailable-manifest message in `cargo/🚧️manifest-gate/🟦️.ts`. Other `error.message` uses in `⚡️caching` handle fs or tool errors (not refusals) and are unchanged.
- Tests: the seal tests assert the rendered en and de texts and that the key does not appear. New test in the error module's `🧪️tests/🟦️.ts`.

### Final test batch (`repo test-file`, exit 1 because of the worker file)
- seal: 18 pass, 0 fail
- error module: 15 pass, 0 fail
- root-hygiene: 4 pass, 0 fail
- worker stub test: FAILED before running, "pinned test tool bazel is not provisioned". The stub fix is therefore still unverified.
- Note: `repo test-file` reported 7 unpromoted live-tree changes running against sealed implementation snapshot 967c513014f6. Test files ran from the live tree.

### Commands and exit codes
- `SEMIO_LANGUAGE=en repo tools setup all` (inside `timeout 580`): cancelled by SIGTERM, bazel absent.
- same, no timeout, attempt 2: exit 1 ("Exact staged input directory anchor changed").
- same, attempt 3: still running at the time of writing (compiling native dependencies). Bazel is not provisioned.
- `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-dashboard-terminal`:
  - attempt 1, inside `timeout 590`: cancelled.
  - attempt 2: exit 75, `.cache/b/r/m` below the 8 GiB free gate (7.0 GiB).
  - attempt 3, after the coordinator freed space to 13 GiB: running at the time of writing.
- `SEMIO_LANGUAGE=en repo tools setup all` attempt 3: exit 0 (bazel provisioned at `.cache/b/t/m/bazel/bin/45e9388abf21d110/bazel`).
- `repo test-file` worker stub test (`🏗️build/🌐️remote-execution/👷️worker/🧪️tests/🟦️.ts`): exit 0, 20 pass, 0 fail. The `seen.json` stub fix is verified.
- `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-dashboard-terminal`, retry after the coordinator freed `.cache/b/r/m`: exit 0, 3 pass (the crate's own library tests only).
- `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-dashboard-terminal-laws` (this crate includes the edited `🧪️tests/🔬️unit/🦀️.rs` and `📊️fleet/🦀️.rs` through `#[path]`): exit 0, 137 pass, 0 fail, 1 ignored. No `workspace/` directory was created at the root afterwards, so the `workspace_root()` fix is verified.
- Root check after all runs: only `.65f3869` and `.72d3b0d` (ignored hex machine state, allowed by the hex pattern) lie outside the explicit allowlist names.
