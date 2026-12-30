# 🕸️ Graph queries and renewal without Nx

Traced from code and recorded runs on 2026-12-22, read only. Nothing was built or run except `repo blocker show` / `list` and `repo service host status` (no service running). Shorthand: `L` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`, `B` = `L/🏗️build`, `CLI` = `…/🔨️modules/⌨️cli/🧭️repo-cli`.

## Answer

- `repo graph --graph-policy=fresh` has a native Rust route that uses no Nx package, no Bun and no graph service. `--tool` does not matter: `nx` (default), `semio`, `bazel` are all accepted.
- The TypeScript graph builder does not import Nx packages either (no `nx`/`@nx` import in non-test library code; the 53-minute run reached "plan answered and verified" with the 25 packages absent).
- Nx is needed through (a) the default tool `nx` for `run`/`affected`/`inputs` and (b) the `dependencies` requirement of the TypeScript route, which installs the workspace lock including `nx` (root `package.json:277`).

## 1. What `repo graph --graph-policy=fresh` runs

`repo` launcher → installed generation binary (`~/.local/share/semio/repo/g/<id>/repo`; dispatch step not traced) → everything in that one process:

1. Route choice: `CLI/🏃️script-runtime/🦀️.rs:666-671`, conditions in `B/🕸️graph/🦀️rust/native_graph_output.rs:12-32` and `public_catalogue.rs:191-203`. Native only when: no `--file`, no `--` tail, direct capacity context (no inherited grant), none of the `decliningEnvironment` variables (`📖️documents/📡️worker/🔣️.json` Ingress), no promotion request, no selected runtime.
2. Host capacity booking `graph`/`generate`, body runs in process (`CLI/🏃️script-runtime/native_graph.rs:11-42`).
3. Producer identity, then `prepare`: walk, read manifests, scan imports, assemble (`B/🕸️graph/🏭️native-producer/🦀️.rs`). No `Command::new` in that crate.
4. `publish` into the existing custody store (`…/🏭️native-producer/⌨️command/🦀️.rs` `with_store` → `write_existing_repository_graph`), under `.cache/b/g/m/generations`. A store refusal is an error, not a fallback (`native_graph.rs:52-61`).

Every other case (`--file`, nested under a grant, script invocation, `SEMIO_BUILD_GRAPH_VERIFY`) goes to TypeScript: `B/⌨️command/⚙️runtime/🟦️.ts:59-60` runs `ensureTaskDependenciesV1` (needs `dependencies`, also under `semio`), then `B/⌨️command/🔎️graph-query/🟦️.ts` → `L…/🕸️graph/🟦️.ts loadBuildGraphV1`. This is where Nx gets installed.

## 2. Producers, inputs, output, cost

- **Two builders exist.** Rust (`🏭️native-producer`, used by the native fresh route and `show project` reseal, `B/🗂️queries/🦀️.rs:171-183`) and TypeScript (`B/🕸️graph/🟦️.ts` + graph service slice worker `B/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/👷️worker.ts`, used by `run`, `affected`, `inputs` planning and the fallbacks). The worker loads the default backend `nx` only for `graphExternalInputs()`, a name list (`L/🟨️.mjs:116`).
- Reads (Rust): the tree walk, per-root config files (`project.json`, `Cargo.toml`, `go.mod`, …), source import specifiers, `project.json` target order; stamps make unchanged files cheap.
- Publishes: a generation in the custody store (manifest, leaves, pointer: `🏭️native-producer/custody.rs`), stamps under `.cache/b/g/native` paths.
- **State on this machine:** `.cache/b/g` now exists (`image.json` born 13:00 local, during the TypeScript `inputs` runs), so "graph partition unborn" is no longer true. `.cache/b/g/m/generations` does not exist: no whole generation was ever published. `.cache/b/r` still has no receipt.
- **Installed binary is older than the tree:** installed 11:57; `budget.rs` (`needs_image`, :108-111) and the producer `🦀️.rs` changed 12:13, `CLI/…/🦀️.rs` 12:18. Current reads at 13:18-13:21 still failed in 60-360 ms.
- **Cost, TypeScript (recorded):** `graph-service` samples 249 s to 23 703 s active, peak ≤ 887 MB; `slice:graph` peak up to 6 553 MB (learned 5 303). Requests 4 523 / 4 744 MB (minimum 2 048) queued behind a 3 276 MB free floor; one granted 2 550 MB.
- **Cost, Rust:** **not measured.** No run record with `--graph-policy=fresh` exists. The `graph` capacity samples (158 MB, 3 s) are not proven to be fresh productions. The "takes hours" in `graph-rust-image-refusal.md` is unverified.

## 3. Blocker g1-m03-381 (run `20261222T121958776Z-89624-z4i5e9`, 3 170 s, exit 1)

Command: `repo inputs @semio-tech/stdio-avi:check`, no flags.

1. The native `inputs` reader takes a task only with an explicit graph policy or tool `semio` (`📖️documents/current_assembly.rs:56`). The default tool is `nx` (`B/🔌️backends/📋️registry/🔣️.json:11`), so it fell through to TypeScript. (Why the native path did not take it is read from code; the run does not log the decision.)
2. TypeScript planned a fresh slice through the graph service: about 0-950 s (capacity wait ~14 s, whole inventory and owner scan).
3. `inputs` + `nx` requires `dependencies` (`B/⌨️command/🏃️task/🤝️shared/🟦️.ts:33`). The receipt was stale (`nx@23.2.0.patch` changed), the sync ran about 950-1 940 s and failed: dependencies image full (1 754 MiB needed, 633 free; `output.log:1719`).
4. A second plan ran about 1 940-3 170 s (restarts for "1 path changed under the read", worker handover at 1 638 MB heap), then exit 1. The trigger of the second plan is inferred (stack shows `withRecapturedSnapshotV1`; `🤝️shared:33` readmits after a publish), not traced.

So it was not one 53-minute graph build: two slow plans around a dependency install a read should never start. Under `--tool=semio` the requirement is `none` (catalogue `toolRequirements`), so no install, but planning stays TypeScript unless the native reader answers. The `verifiedInputs` shortcut (`B/🧭️invocation/🏃️run/🟦️.ts:85`) is passed only by a test.

The 100 s run `…115952701Z` (cancelled) is the same path, waiting for 4 523 MB.

## 4. Missing for the Nx-free path, in order

Owner: **P** = producer stage / declared inputs, agent `a571d67122f5a1412` (by topic; its current diff was not read). **O** = open.

| # | Item | Files | Owner |
|---|------|-------|-------|
| 1 | Install the tree binary (brings the `needs_image` fix and the unsealed `show projects\|targets` answer, `queries/🦀️.rs:188-214`) | install only | install owner |
| 2 | One measured `repo graph --graph-policy=fresh` (time, peak). Then check that `graph`, `show project`, `inputs --graph-policy=current` read that generation, and that TypeScript `run`/`affected` can. Store needs `graph` + `leases` receipts; both exist | native producer, `custody.rs` | P |
| 3 | Native `inputs` answers under the default too: drop the `explicit \|\| semio` condition, and refuse within seconds when nothing is sealed. Closes g1-m03-381. Same for the catalogue example `--tool=nx inputs` | `current_assembly.rs:56`, its cases, `🔣️catalog.json` `inputs` | O (input list content: P) |
| 4 | Read queries never require `dependencies`: `graph`, `show`, `inputs` get requirement `none`; honour the tool in `🏃️run:89` | `🔣️catalog.json`, `B/⚙️operations/🟦️.ts`, `B/🧭️invocation/🏃️run/🟦️.ts:89` | O |
| 5 | Fresh fallbacks (`--file`, borrowed capacity, script invocation) use the Rust producer or refuse; then retire the TypeScript whole-graph build behind `graph`/`show` | `native_graph_output.rs:12-32`, `⚙️runtime/🟦️.ts:56-61`, `🔎️graph-query/🟦️.ts` | P |
| 6 | Default tool `nx` → `semio` (registry is embedded in Rust: needs a build; backend cases change) | `🔌️backends/📋️registry/🔣️.json` | O, decision for the coordinator |
| 7 | `affected` without Nx: today `--tool=semio` still runs the TypeScript kernel and requires `dependencies` (no `toolRequirements`), which may try to fetch the 25 packages | `🔣️catalog.json` `affected`, `⚙️runtime`, semio backend `affectedSelection` | O |
| 8 | One builder: `run`/`affected`/`inputs` planning reads the sealed generation instead of slice planning | `B/🕸️graph/🟦️.ts`, graph service, `selected_source.rs` | P (no second builder may be added) |

Until 6 lands, agents should call `repo --tool=semio inputs … --graph-policy=current`.

## Not verified

- That a native generation is readable by every current reader, and matches the TypeScript graph (shape of `graph --json` differs: `{version,set,nodes,edges,externals}`).
- Which route the MCP `graph`/`show_*`/`inputs` tools take.
- Whether the semio `affected` path really needs any installed package.
- Launcher-to-binary dispatch and native fresh time/memory.

## A. Default build tool, and what `semio` must not lose

Read from code on 2026-12-22, read only; nothing was run. Shorthand as above, `S` = `B/🔧️tools/🐙️semio`. `.env*` was not read (denied).

### A1. Who decides or assumes a default

| Place | Value |
|---|---|
| `B/🔌️backends/📋️registry/🔣️.json:11` `"default": true` (the one authored source) | `nx` |
| TS `B/🔌️backends/🟦️.ts:27` `buildBackendDefaultIdV1`; `…/📜️registry/🟦️.ts:13` (exactly one default) | registry → `nx` |
| TS `B/🧭️invocation/🟦️.ts:180` `SEMIO_BUILD_TOOL ?? default`; graph slice worker `B/🏡️resident/…/👷️slice-pool/👷️worker.ts:88` | `nx` |
| Rust `B/🕸️graph/🦀️rust/🦀️.rs:51` `registered_default_tool`; used by `public_catalogue.rs:164`, `📌️pinned-snapshot/🦀️.rs:27`, `🗂️queries/pinned_inputs.rs:189`, `CLI/🏃️script-runtime/🦀️.rs:683-701`, `native_graph_output.rs:28` | `nx` |
| Rust `default_build_tool(root)` (`🦀️.rs:64-`): validates `B/🔣️policy.json`, then returns the registry default | `nx` |
| Rust native run, `B/🗂️queries/current_plan.rs:277-289`: with **no tool named**, the direct lane executes, its step env is `semio` (`:161`), the name is then removed for children (`:488`); the multi-step route below refuses any tool but `semio` (`:293`, `current-plan.json:12`) | **`semio`** (direct lane), else `nx` |
| Dashboard `…/🎛️dashboard/🌀️daemon/✉️ipc/🦀️.rs:37-55`: writes the default into `SEMIO_BUILD_TOOL` of every build command, so the tool counts as named and the direct lane stays off | `nx` |
| MCP `…/🔌️mcp/🖼️assets/🏗️build-surface.json:18`: sets `SEMIO_BUILD_TOOL` only when `tool` is passed; server instructions say "build policy" | `nx` |
| Env for children: `nxBuildEnvironmentV1` (`L/⚡️caching/🚀️bootstrap/📜️script.ts:252`) `nx`; semio tasks (`S/🔌️backend/🟦️.ts:91`) `semio` | per backend |
| Lists, not defaults: `B/⌨️command/🛂️admission/🦀️.rs:29,105`; `📋️project.json:52-66` offers only `nx`, `bazel` (**no `semio` choice**) | — |
| Text: `B/⚙️operations/🔣️catalog.json:24` "policy default (nx)" (and help/runtime JSON derived from it) | says `nx` |
| Semio-only shortcuts that default users miss: `fresh_direct.rs:28`, `current_assembly.rs:56`, `⚙️runtime/🟦️.ts:43`, `🌡️host-capacity/🟦️.ts:416`, `🧭️selection/🟦️.ts:20` | need `semio` |

Not checked: the fallback of the optional `SEMIO_BUILD_TOOL` reads in `CLI/{🧰️tools:209,📖️help:138,🪪️session:19}`, `🌐️remote-cache/📊️status/🦀️.rs:89`, `🧹️cache-gc/📋️status/🎬️tasks/🦀️.rs:153`.

"Reading and planning get `semio`" (decided) must therefore be a per-operation default in both readers (TS `:180`, Rust `registered_default_tool`) and in the dashboard binding, not a flip of the registry row.

### A2. Parity before `semio` is the execution default

`repo test` / MCP `test` is the repo-owned `test-file` operation; `nx` covers it only through `run`/`run-many -t test`.

| `nx` does | `semio` | Evidence |
|---|---|---|
| Cache restore of outputs, local and remote, `--skip-cache`, `--skip-remote-cache`, one flight per key | yes (single flight better than nx) | `S/🏁️scheduler/🟦️.ts:197-262`, registry `single-flight` |
| **Replay of a cached task's terminal output** | **no**: an entry holds only `files` + `digest` | `S/🟦️.ts:28`, scheduler `:225` |
| Dependency order, skip dependents on failure, `--bail`, continuous tasks and `readyWhen` | yes | scheduler `:158-191`, `:269` |
| Parallel limit `--parallel` | yes; default differs: all cores (nx default 3, Nx behaviour, `nx.json` sets none). Matters on 16 GB | scheduler `:135` |
| **Target `"parallelism": false`** (run alone) | **no**: never read by the scheduler; used by `deps-trunk`, `deps-browser-wasm`, `deps-tectonic`, `deps-tex` | contract `B/🕸️graph/📜️contract/🟦️.ts:41`; `📋️project.json:2693,3037`, print `📋️project.json:330,373` |
| Sibling commands of one task in parallel | yes | `S/🚀️exec/🟦️.ts:80-94` |
| Cancellation of the whole process tree, exit 130 | yes | exec `:50-54`, scheduler `:305` |
| Live output | partly: raw chunks to stdout, parallel tasks interleave, no task prefix | backend `:194`, scheduler `:173-175` |
| `--output-style`, `--verbose` | **no**: parsed into the request, never read in `S` | `🧭️selection/🟦️.ts:112-113` |
| Run record with per-task cache status | partly: record built in memory, printed only as cache diagnostics; no persisting found (`run-record show` path not traced) | backend `:199-204` |
| `run`, `run-many`, `--dry-run`/graph | yes | backend `:253-309` |
| `affected` | partly: semio selection and execution exist, TypeScript route still requires `dependencies`; result equality with nx not proven | backend `:219-227`, row 7 above |
| `exec --projects` | partly: runs per project, **no dependency order** (`dependencies: []`); `nx exec` orders by project graph (Nx behaviour) | `B/🧮️task-model/🟦️.ts:18-30` |
| `watch` | yes: repo-owned watcher for both tools; watch-after-settle targets too | `🏃️task/🤝️shared/🟦️.ts:24`, backend `:206-216` |
| `inputs`, `reset`, `tools setup`, cache status/clear/gc | yes | backend `:63-74`, `:231-247` |

To close before the flip: output replay, `parallelism: false`, prefixed/`static` output (and `verbose`), persisted run record, `exec` order, a memory-aware default parallelism, one `affected` equality case. The registry's `native` for all `semio` capabilities does not cover these.

## B. Taking `nx` out of the required dependencies

### B1. Where `nx` is required or installed

- Root `package.json:277` `"nx"` in `devDependencies`; `:423` `patchedDependencies` `nx@23.2.0.patch`; `:135` workspace member `…/🚀️bootstrap/🛠️tools`, whose `package.json:51-53` depends on `nx`, `@nx/js`, `@nxlv/python` (`:58` `toolPatches`). So the root install gets `nx` twice over.
- `bun.lock:186` (root), `:877-879` (tools member), `:1931` (patch), `:13095` (package and platform binaries). The tools folder also has its own `bun.lock`, the recipe lock (`L/🕸️dependencies/📇️inventory/🟦️.ts:668`).
- Catalogue: `run`, `run-many`, `affected`, `exec`, `watch`, `graph`, `show` have `requires: dependencies`; only `inputs` exempts `semio`; an unknown operation defaults to `dependencies` (`B/⚙️operations/🟦️.ts:13-18`). `ensureTaskDependenciesV1` (`🏃️task/🤝️shared/🟦️.ts:30-34`) then installs the whole locked workspace. A changed patch or manifest makes the receipt stale (g1-m03-381).
- `repo tools setup all` sets up **every** backend id, `nx` included (`⚙️runtime/🟦️.ts:104`).
- **Already separate:** `--tool=nx` execution installs its own patched copy under `.nx/installation` from the recipe (`nx` backend `setup`, `📜️script.ts:408` `prepareNxToolingStorageV1`, `🛠️tools/🟦️.ts:136-239`).
- Code that still resolves `nx` from the workspace root: `🔌️nx-plugin/📤️arguments/🟨️.mjs:75,87,133`, `…/🏃️execution/🟨️.mjs:8` (which resolution they get at run time is not verified); `🕸️graph/🔏️seal/🟦️.ts:69` and `📌️generation/🟦️.ts:12` (identity files; a missing one is tolerated at `:69`); `🌐️remote-cache/🧶️nx/🧰️scratch/🟦️.ts:18-24`; `🧶️nx/📐️conformance/🟦️.ts:24`. The native launcher `🥾️bootstrap/🐚️.sh` installs no `nx`.

### B2. Order

1. Code only: `graph`, `show`, `inputs`, dry runs require `none` under `semio`, and reading/planning defaults to `semio`.
2. Code only: `tools setup all` skips `nx` unless named (`--tool=nx` or `tools setup nx`); cache/doctor/verify paths must not provision it either.
3. Code only: every root resolution in B1 goes through the managed installation (`.nx/installation`); add one case that runs `--tool=nx` with no root `node_modules/nx`.
4. Code only: parity list A2, then flip the execution default in the registry (embedded in Rust: needs a build).
5. **Changes manifests and `bun.lock`, needs the user's yes:** make the recipe not a workspace member (move `nx`, `@nx/js`, `@nxlv/python` into a recipe manifest outside `workspaces`, so the exports of `@semio-tech/nx-bootstrap-tools` stay importable), delete root `"nx"` and the root `patchedDependencies` entry, keep `semio.toolPatches`, regenerate the root lock. The recipe keeps its own lock, so this is the "optional group"; no `optionalDependencies` (Bun would still install those by default).
6. **May download, needs the user's yes:** the root relink after step 5, and the first `--tool=nx` use on a machine without the packages in the Bun cache. That first use should state what it will fetch and stop offline with a clear message.

Not verified: that a removal-only lock regeneration works offline; that no other workspace package imports `nx` indirectly; that the recipe installation works without the root copy.

## C. Steps 2 and 3 done (code only), steps 5 and 6 prepared, not applied

Done (`L` as above, `R` = `L/⚡️caching/🚀️bootstrap/🛠️tools`):

- `tools setup` takes `nx` only as `tools setup nx` or with `--tool=nx` (`SEMIO_BUILD_TOOL` and the registry default do not name it). Neutral hook `BuildBackendV1.setupOnRequest`.
- Consent `R/🔐️consent`: a fetch happens only inside `tools setup` of `nx`. Elsewhere a missing package refuses offline, en/de, with the list and `repo tools setup nx`. Gates: `requireSetUp` before the task dependency install, `prepareNxToolingStorageV1`, the install callback. `cache verify` and `cache clear` under `nx` never install; `reset` skips Nx when it is not set up.
- Nx resolves only through the managed installation (`R/🔗️activation/📍️resolve`, `openInstalledNxSdkV1`): plugin executors, journal worker, inventory, seal and generation identity files, scratch tree of the remote-cache tests.

**Consequence while the default tool is still `nx`:** on a machine without the packages, `tools setup all` no longer brings Nx and the first plain `repo run` stops with that message. Devcontainer or fleet stages that relied on it need `repo tools setup nx` until the default flips (A2).

Step 5, to apply only with the user's yes:

1. `R/package.json` leaves the root `workspaces` as an installed member (root `package.json:135`), keeping its `exports` importable as `@semio-tech/nx-bootstrap-tools`; `nx`, `@nx/js`, `@nxlv/python` move to a recipe manifest outside `workspaces`, which `captureNxToolingInputsV1`, `nxToolInstallationV1` and `recipe` in `🧳️supply` then read (with `R/bun.lock`).
2. Root `package.json`: remove `"nx"` from `devDependencies` (:277) and the `nx@23.2.0` `patchedDependencies` entry (:423); keep `semio.toolPatches`.
3. Regenerate root `bun.lock` (removal only).
4. Before that: the engine inputs still declare the external dependency `nx` (`🟨️.mjs` `nxBuildEngineClosureOfV1`, `packages=new Set(["nx","typescript"])`), which Nx hashes from the root lock; drop it or hash the recipe lock. Tests still import `nx` from the root (`nx-engine`, `selection`) and must use the installation.

Step 6, to run only with the user's yes (may download): `repo dependencies sync --all` to relink the root, then `repo tools setup nx`.

Not verified: no Nx start, no real setup, no typecheck, no Rust build; Rust `doctor` was not traced for provisioning.
