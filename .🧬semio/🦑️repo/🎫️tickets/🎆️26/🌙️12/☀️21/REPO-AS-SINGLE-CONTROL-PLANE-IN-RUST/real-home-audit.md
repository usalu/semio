# Tests that may reach the real machine: what reading them showed

Read only, nothing was run. Numbers follow the first appearance in red-tests.md (88 distinct files). "Unclear" means not proven confined, so it is not run against the real home.

| Files | Safe | Unclear | Unsafe |
|---|---|---|---|
| 1 to 30 | 4, 7, 9, 10, 12 to 16 | 1, 3, 5, 6, 8, 11, 17 to 30 | 2 |
| 31 to 60 | 31 to 36, 39, 40, 44, 46, 55, 57 | 37, 38, 42, 43, 45, 47 to 50, 52 to 54, 56, 58 to 60 | 41, 51 |
| 61 to 88 | 67, 73, 75, 81 to 84, 86 to 88 | 61 to 64, 66, 68 to 70, 72, 74, 76 to 80, 85 | 65, 71 |

## Unsafe

- 2, sidecar/🧪️tests/🟦️.ts: scheduler, agent and cache children inherit the real HOME; the agent below its disk floor starts the real collector. Repair: ab80760a0d249442b.
- 65, 🏗️build/🚪️door/🧪️tests/🟦️.ts: `cleanEnvironment` (line 26) keeps HOME and the capacity folder; lines 286 and 295 run `repo tools exec` through the real admission. Repair: a0ec3b6d2206ef378.
- 71, 🔬️workspace-contract/🏗️shared-fixtures/🟦️.ts: line 651 runs `repo run … --skip-nx-cache` with the whole real environment. Repair: a0ec3b6d2206ef378.
- 41, 📸️checkout-snapshot/🧪️tests/go-workspace-root.test.ts: line 50 starts `repo tools exec` without the scratch `SEMIO_LAND_CACHE` of line 23. Repair: a0ec3b6d2206ef378.
- 51, 🚪️ingress/🧪️tests/🚫️raw-cargo/🟦️.ts: lines 55 and 60 run `repo cargo --store=shared` against the real shared store. Repair: a0ec3b6d2206ef378.

Together: 31 safe, 52 unclear, 5 unsafe. Most unclear files only use `repo tools exec` (or another small `repo` call) with the real home; what that call does by itself is being traced by a6d49a041d2556a1f.

## Added after the list: a test that had never compiled (ab80760a0d249442b)

`🧼️workspace-cleanup/🧪️tests/🦀️.rs` (Cargo test `workspace-cleanup-fixture`). Read, not run. It did not compile (missing fixture), so none of it ever ran. After `ports/workspace-cleanup/native-backends.patch`: **safe**. Before it, two points:

- `real_root()` pointed at the real checkout; used once, to read `🔣️taxonomy.json`. Replaced by the taxonomy compiled into the test: no path of the real checkout is left.
- The test's own `git` helper kept the inherited `GIT_*` variables, so a set `GIT_DIR` or `GIT_INDEX_FILE` would have sent `git init` and `git add -f` into the real `.git`. Now stripped, and the user's and the system's git configuration and templates are off.

Everything else works below the temporary folder: deletions and the audit log below each scratch root; `CARGO_TARGET_DIR` and `CARGO_BUILD_BUILD_DIR` are only searched when they lie inside that root (`rust_incremental_search_roots`), so the real build folders are never planned; `ps`, `du`, `kill -0` only read.

## Seen in passing

- The sidecar launcher writes its crash and ready records below the current folder (`.cache/f`), so tests 74, 76, 77 and 80 write into the checkout when started from its root.
- Tests 37 and 38 start a dashboard daemon that may run `repo dev catalog` with the real environment.
- Test 60 reads the real keychain (`security find-identity`) and starts a file it does not identify.

## What the small `repo` calls do by themselves (a6d49a041d2556a1f, 22 Dec 19:15, read only, nothing was run)

M = `🧰️framework/🛍️products/🦑️repo/🔨️modules`, P = `🧰️framework/🔨️modules/🏃️process`, C = `M/⌨️cli/🧭️repo-cli`.

**Installed and source.** `repo` on PATH (`~/.local/bin/repo`, also `/usr/local/bin/repo`) is the dispatcher (`M/⌨️cli/🚦️dispatcher/🦀️.rs`); it starts generation `276c3e…` of 22 Dec 16:13. It finds that generation from its own path, not from `HOME`, so a scratch `HOME` does not change which binary runs. The sources of the entrypoint, `repo-cli`, script runtime and reinstall were edited after the build; this trace reads the sources. The installed binary contains the mesh, consent, reinstall and capacity switches named below (string search).

### What every call does first

| Step | Where | Effect |
| --- | --- | --- |
| hold on the running generation | `M/⌨️cli/🚪️entrypoint/🦀️.rs` `hold_running_generation` | writes below the **real** `~/.local/share/semio/repo/g/<gen>/holds`, whatever `HOME` is |
| `--help` / `--version` | same file, `selection.fast` | answered and ends here: no consent, mesh, record or ledger |
| macOS consent probe | `M/📚️library/🏗️build/🏡️resident/🔐️consent/🚧️blocked/🦀️.rs:123` | only for a root below `HOME`'s protected folders; reads; with a scratch `HOME` skipped |
| **mesh enrolment** | entrypoint `ensure_mesh`; `M/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🛰️ensure/🦀️.rs` `ensure` | every call that is not a native read, from a root with `.cache/f/machine.json` (this checkout has one). Unless "ready" or "recent" it starts `mesh.mjs enrol` from the shared store as a **detached process** (cwd `HOME`), writes stamp and log, and may `kill -9` the stamped one |
| self-reinstall | `M/📚️library/🏗️build/⌨️command/🛂️admission/🔁️reinstall/🦀️.rs` `heal` | only when the installed contract or registry is stale: detached `repo run repo-mcp:install` (a whole build). Off: `SEMIO_REPO_SELF_REINSTALL=off` |

**A scratch `HOME` makes the mesh step worse.** "ready" needs a listening port, a roster entry and `mesh.mjs` with gate version ≥ 39 in `$HOME/Library/Application Support/semio/fleet/mesh` (today: the real one is 39, a mesh is running). In a scratch `HOME` that file is missing, so the call **starts a second enrolment** from the scratch home against the shared store. The same scratch `HOME` without the opt-out would also reinstall `repo` into it.

Two ways to prevent the enrolment, both without a source change:
1. write `$HOME/Library/Application Support/semio/fleet/ensure.json` = `{"atMs": <Date.now()>}` into the scratch home before each test ("recent", 10 minutes; a time in the future does not count), or
2. `SEMIO_FLEET_MESH_DIR=<real home>/Library/Application Support/semio/fleet/mesh` ("ready", only reads, but only while the real mesh is listening; if it is not, this enrols under the real home).

Use 1. Or run from a root without `.cache/f/machine.json` (a private repository).

### Verdicts

E = the common set: `SEMIO_REPO_SELF_REINSTALL=off`, the mesh stamp (1.), `SEMIO_HOST_CAPACITY_DIRECTORY=<scratch>`, `SEMIO_REPO_DOWNLOADS=off`.

| Call | Verdict | What it does beyond the wanted command |
| --- | --- | --- |
| `repo tools list --json` | **harmless** | native read, before the mesh step (`C/🚪️entrypoint/🦀️.rs:529-535`, catalogue `effect: query`); resolves paths, starts nothing, no record (`C/🧰️tools/🦀️.rs:160-200,239`). `--light` does not apply |
| `repo <operation> --help` (also `repo cargo … --help`) | **harmless** | fast help (`C/📖️help/🦀️.rs:165-195`). A `--help` **after `--`** is not seen and runs the full command: then treat as `repo cargo` |
| `repo leases status [--json]` | **harmless** | native read, no mesh, no record; reads the capacity directory and lease folders; may start itself once to read admission (`M/📚️library/🏗️build/🔒️leases/⌨️command/🦀️.rs:54-76`). Keep `SEMIO_LEASE_ORDER*` unset, else the TypeScript route runs. That the ledger read creates no file: not established |
| `repo tools exec --light python …` | **harmless with E** | mesh step; no ledger (python is `capacity: inherit`, `…/🚦️admission/🦀️.rs:169-174`); run record below `<checkout>/.cache/f/runs` and removal of abandoned ones (`P/🏗️build/📜️run-record` `start_owned`; off with `SEMIO_RUN_DIRECTORY` set); then your program with your environment |
| `repo tools exec python …` (no `--light`) | **harmless with E** | as above **plus a real booking in the host ledger** (`…/🌡️host-capacity/⌨️command/🏃️run/🦀️.rs:197-233`, default `~/Library/Caches/semio/host-capacity`). Do **not** set `SEMIO_HOST_CAPACITY=off`: the native route then refuses and the TypeScript recovery route takes over |
| `repo tools exec --light bun …` | **harmless with E**, one limit | as python, plus `prepare_workspace`: in a checkout without `node_modules` namespace it creates one (`C/🏃️script-runtime/🦀️.rs:272-292`). A missing Bun may be adopted from a store; not traced |
| `repo test-file … --dry-run` | **harmless with E** | mesh step, then a native plan that only reads (`C/../🦀️.rs` `test_file_plan`; `SEMIO_TEST_FILE_RESULT` is written if set). Inside a bun test strip `SEMIO_SCRIPT_PROCESS_INVOCATION` and `SEMIO_SOURCE_SNAPSHOT*`: with them it falls back to the TypeScript route (not traced) |
| `repo dev catalog` (tests 37, 38) | **dangerous**; harmless with `SEMIO_PLUGIN_CATALOG=<any path>`, which stops the daemon from starting it | the daemon runs it with its environment when a publication exists and that variable is unset (`M/🎛️dashboard/📚️inventory/🦀️.rs:559-563`, `🌱️catalog-refresh/🦀️.rs:17`). It takes the root TypeScript route: mesh step, run record, and `provision` **installs dependencies** into the checkout when not ready (`📜️script.ts:19,32`, `🥾️provision/🟦️.ts:106-111`). `DevScript.run` then has no `catalog` branch (`M/📚️library/🎛️commands/🛠️dev/🟦️.ts:38-188`), so by reading the refresh can only fail: a separate fault of the dashboard, not run |

**Downloads.** None of the native routes above downloads. The TypeScript fallbacks can install; `SEMIO_REPO_DOWNLOADS=off` makes them refuse.

**Collectors and residents.** No cache collector, sidecar or capacity warden was found on the native routes. What the TypeScript fallback routes start: not established.

**Any other reason the native route refuses** (registry changed, unresolved tool, detached workspace) ends in the TypeScript route or in `heal`; a test that expects `harmless` should assert on the exit code, not let it retry.
