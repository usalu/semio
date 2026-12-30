# 🧭 Default build tool: nx → semio, every place that assumes the default

Read-only audit, 2026-12-23. Nothing was built, run, installed or edited (except this file). `.env*` and `secrets/` were not opened. AGENTS.md and CLAUDE.md contain no `nx`, `SEMIO_BUILD_TOOL` or default-tool text.

Short form used below: **B** = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`, **L** = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`. All paths are relative to `/Users/ueli/Documents/semio`.

Confidence tags: **[read]** = I read the lines. **[concluded]** = my inference from lines I read, not run.

---

## 0. What decides the default today

**The deciding entry, [read]:** `B/🔌️backends/📋️registry/🔣️.json`
- line 5: `"id": "nx"` (the `nx` row starts here)
- line 11: `"default": true` on that row. This is the only default in the file today.
- `"id": "bazel"` at line 110, `"id": "semio"` at line 206 (its row has no `default` key).

**To flip the default you must make two edits in that one file [read + concluded]:** remove `"default": true` at line 11 and add it to the semio row. The schema (`B/🔌️backends/🧬️schema/🔣️.json:38`) allows the key, and the loader `B/🔌️backends/📜️registry/🟦️.ts:13` refuses a registry without exactly one default. The Rust side embeds the registry with `include_str!` (`B/🕸️graph/🦀️rust/🦀️.rs:59`), so the `repo` binary must be rebuilt for the flip to take effect there.

**The Rust readers [read]:** `B/🕸️graph/🦀️rust/🦀️.rs`
- `registered_default_tool` (51-54): first row with `default == true`.
- `default_build_tool(root)` (68-105): reads the workspace policy file (`B/🔣️policy.json`, version check only), then at line 105 returns the registry row with `default == true`.

**The TypeScript readers [read]:** `B/🔌️backends/🟦️.ts:27` (`buildBackendDefaultIdV1`), and `B/🧭️invocation/🟦️.ts:191` (`SEMIO_BUILD_TOOL ?? buildBackendDefaultIdV1()`).

---

## 1. Class: SECOND DEFAULT OF ITS OWN (4 sites)

These name a tool themselves instead of reading the registry. After the flip they must be changed together with the registry, or they disagree with it.

| Place | What it assumes | What must change |
|---|---|---|
| `B/🔣️policy.json:10` `directRun.tool: "semio"` **[read]** | With no tool named, the **direct lane** runs `semio`. This is a second source of the default, next to the registry. | Derive it from the registry's default id, or keep it and document it as "direct lane = semio". Must not drift from the registry. |
| `B/🗂️queries/🧬️schema/current-plan.json:12` `"executingTool": "semio"` **[read]** | Same as above: the direct executor is hard-wired to `semio`. Used at `B/🗂️queries/current_plan.rs:278` and `:293` (refuses any other tool on the direct route). | Same as above. |
| `B/🗂️queries/current_plan.rs:161` `env.extend([("SEMIO_BUILD_TOOL","semio"), …])` **[read]**, and `:277-278` (`named` = no tool named → direct lane may run), `:488` (env var removed for children when not named) **[read]** | When nothing names a tool, the direct lane executes and sets `semio`. If the direct lane declines (contract missing, storage backend missing, etc.), the request **falls through to the TypeScript route**, which uses the registry default (`nx` today). So with no tool named the default is `semio` on one route and `nx` on the other. | Make the direct lane use the registry's default id, or make the fall-through also use `semio`. Decide one answer. This split is the most serious finding in the default logic. |
| `.github/workflows/build-system.yml:76-77` `workflow_dispatch` input `tool`, `options: [bazel, nx]`, `default: bazel` **[read]** | Manual CI runs default to **bazel**, not to the registry default. The header (line 2) says "Bazel as the default implementation". | Decide whether CI follows the registry (remove the hard default) or keeps an explicit CI choice. Not an Nx start. |

Not a default, checked [read]: `L/⚡️caching/🚀️bootstrap/📜️script.ts:252` `nxBuildEnvironmentV1` sets `SEMIO_BUILD_TOOL:"nx"` for children of the nx route only. It is correct by design; no change needed.

---

## 2. Class: WOULD START OR DOWNLOAD NX WHEN NO TOOL IS NAMED (6 sites)

Today the default is nx, so a no-tool command already starts Nx. The list below is what would still start or download Nx **after the flip** (`semio` default), because the dependency gate does not depend on the tool.

| Place | What it assumes | What must change |
|---|---|---|
| `B/⚙️operations/🔣️catalog.json`, operations `run`, `run-many`, `affected`, `exec`, `watch`, `graph`, `show`, `conformance` have `"requires": "dependencies"` and no `toolRequirements` **[read via a JSON read]**. Only `inputs` has `"toolRequirements": {"semio": "none"}` (around line 1691-1692). | Under `semio`, these still demand the full dependency install. | Give read-only operations (`graph`, `show`, `inputs`, and the semio-capable run/affected paths) `none` under `semio`, or move the requirement into `toolRequirements`. Plan item 4 and item 7 cover this. |
| `B/⚙️operations/🟦️.ts:14-17` `buildOperationRequiresV1(name, tool)` returns `operation.requires ?? "dependencies"` **[read]** | The fallback for an unknown operation is `dependencies`. | Keep the tool argument honoured everywhere (see next row). Make the fallback `none` or refuse unknown operations. |
| `B/⌨️command/🏃️task/🤝️shared/🟦️.ts:33` `ensureTaskDependenciesV1` **[read]**: calls `requireSetUp` only for the selected tool, then `ensureBuildEnvironmentV1` | The Nx consent gate (`requireSetUp`) runs only when the selected tool is `nx`. Under `semio` there is no gate, so the install runs. | Add the same consent gate for any tool whose install pulls Nx, or remove Nx from the install set (section B in the plan). |
| `B/🚀️bootstrap/🟦️.ts:66-67` `buildEnvironmentPlanV1` returns `closure:false` for every tool except `bazel` **[read]**; `:202` `ensureBuildEnvironmentV1(…, install = completeBuildEnvironmentInstallerV1, …)` **[read]** | For `nx` and `semio` the installer is the **default complete installer**, i.e. the whole root workspace. The root `package.json:277` `"nx"` devDependency and `:423` `patchedDependencies` `nx@23.2.0` come along. **[concluded from the call chain; the body of `completeBuildEnvironmentInstallerV1` was not read]** | Give `semio` its own install plan that excludes `nx` (see plan section B), and keep `nx` behind `repo tools setup nx`. |
| `B/🧭️invocation/🏃️run/🟦️.ts:89` `needsDependencies: buildOperationRequiresV1(command)` **[read]** | Called **without the tool**, so `toolRequirements` is ignored in the planning phase. | Pass the selected tool (plan item 4). |
| Root `package.json:277` (`devDependencies.nx`) and `:423` (`patchedDependencies` `nx@23.2.0`); workspace member `L/⚡️caching/🚀️bootstrap/🛠️tools/package.json:51-53` (`nx`, `@nx/js`, `@nxlv/python`) **[read]**; `bun.lock:186, 877-879, 1931, 13095` (per plan, not re-read) | Any `bun install` of the root downloads Nx. | Move Nx out of the root and the workspace (plan section B step 5, needs the user's yes). |
| `L/🟨️.mjs:84` (`packages = new Set(["nx","typescript"])`) **[read]** | The engine closure hashes the root lock's `nx` entry. It does not start Nx, but it keeps Nx in the identity of the build inputs. | Hash the recipe lock instead, or drop the external entry (plan section C, item 4). |

---

## 3. Class: FOLLOWS THE REGISTRY (no change needed, or a small change)

Read [read] unless marked otherwise.

| Place | What it assumes | What must change |
|---|---|---|
| `B/🔌️backends/📋️registry/🔣️.json:11` | The one authored default | Move `"default": true` to the semio row (see §0). |
| `B/🔌️backends/🟦️.ts:27`, `B/🧭️invocation/🟦️.ts:191` | Registry row marked default | Nothing. |
| `B/🕸️graph/🦀️rust/🦀️.rs:51-54` and `:68-106` | Registry row marked default; `default_build_tool` validates the policy file first | Nothing. |
| `B/🗂️queries/pinned_inputs.rs:189` (`unwrap_or_else(registered_default_tool)`) | Registry | Nothing. |
| `B/🕸️graph/🕰️generations/📖️documents/public_catalogue.rs:164` and `…/📌️pinned-snapshot/🦀️.rs:27` (`default_backend`) | Registry (passed in) | Nothing. Check that the caller passes `registered_default_tool()`. [concluded] |
| `B/🕸️graph/🕰️generations/📖️documents/current_assembly.rs:56` (`explicit \|\| inputsBackend`) | Native `inputs` answers only with an explicit tool or when the `inputs` backend is `semio`. Under a semio default with no tool named, this line decides whether native `inputs` answers (plan item 3, closes blocker g1-m03-381). The plan's path (`📖️documents/current_assembly.rs`) is missing the `🕸️graph/🕰️generations/` folders. | Drop the `explicit` condition and refuse quickly when nothing is sealed (plan item 3). |
| `B/🕸️graph/🕰️generations/📖️documents/🦀️.rs` and `B/🕸️graph/🔍️projection/current.rs` (contain `current_assembly`) | Not read in detail | Check with the native `inputs` change. [unclear] |
| `B/🕸️graph/🦀️rust/native_graph_output.rs:28` (`seals_first(…, registered_default_tool())`) | Registry | Nothing. |
| `…/⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs:683-701` (`registered_default_tool` for graph requests) | Registry | Nothing. |
| `…/🎛️dashboard/🌀️daemon/✉️ipc/🦀️.rs:37-55` (`bind_build_tools`) | Calls `default_build_tool` (registry), then **writes the tool into `SEMIO_BUILD_TOOL`**. So dashboard commands always look "named", which turns off the direct lane (see §1). | Nothing for the default; decide whether the dashboard should keep the direct lane (see §1). |
| `…/🎛️dashboard/🧬️schema/🌀️daemon/🔣️.json:20` `BuildToolIdentityPolicy.default: "workspace-neutral-policy"` | Points to the policy, not to nx | Nothing. |
| `L/⚡️caching/🔁️verification/📋️orchestration/🟦️.ts:31` (`buildBackendDefaultIdV1`) | Registry | Nothing. |
| `B/🧰️tool-setup/🎯️role-scope/🟦️.ts:66` `toolSetupIncludedV1` and `B/⌨️command/⚙️runtime/🟦️.ts:102-106` | `tools setup` with no name uses `selected.tool`, but `nx` has `setupOnRequest`, so nx is only set up when named (`…/🔧️tools/🧶️nx/🔌️backend/🟦️.ts:15`). Plan step C, done. | Nothing. |
| `.github/actions/devcontainer-suites/action.yml:48` `repo tools setup all` | Now skips nx unless named | Nothing for the default; see §4 for the parity job. |
| Env-only readers, no nx fallback found in the lines read: `…/⌨️cli/🧭️repo-cli/📖️help/🦀️.rs:138`, `…/🧰️tools/🦀️.rs:209`, `…/🪪️session/🦀️.rs:19`, `B/🌐️remote-cache/📊️status/🦀️.rs:89`, `B/🧹️cache-gc/📋️status/🎬️tasks/🦀️.rs:153`, `B/🗓️scheduler/⌨️command/status_route.rs:40`, `B/🚢️fleet-status/⌨️command/🦀️.rs:29` (and `:11`, `:55`), `B/🏷️claims/⌨️command/🦀️.rs:32`, `B/🧰️tool-registry/⌨️command/🚦️admission/🦀️.rs:40`, `B/🪞️…`, `…/⌨️cli/🧭️repo-cli/🚪️entrypoint/🦀️.rs:425` | Read `SEMIO_BUILD_TOOL` only; if unset, they pass `None` on | Nothing, provided each falls through to the registry. Only the first lines were read. [partly unclear] |
| `B/📥️caller/🛰️service/🟦️.ts:92` and `:192` (`tool: "nx" \| "bazel"`, refuses other values) | Closed list that **excludes `semio`**. Not a default, but a service grant with `semio` would be refused. | Add `semio` to the list. |
| `B/⌨️command/🛂️admission/🦀️.rs:29` and `:105` (`["nx","bazel","semio"]`) | Closed list including `semio` | Nothing. |
| `B/🗂️queries/📋️catalogues/🦀️.rs:196` (`!matches!(id, "nx" \| "bazel")` for `--implementations`) | Closed list that **excludes `semio`** | Add `semio` if it should be selectable. |
| `B/📏️incremental/🏎️bench/⌨️command/🟦️.ts:14` (`tools: ["nx","bazel"]`) and `…/📊️compare/⌨️command/🦀️.rs:50` | Closed lists for the benchmark, excluding `semio` | Add `semio`, or document the benchmark as nx/bazel only. |
| `B/🪞️parity/🟦️.ts:258, 276, 323, 326, 331` (`["nx","bazel"]`) | Parity harness compares nx and bazel only | Decide whether parity includes semio. |
| `B/📏️incremental/🏃️runner/🟦️.ts:262` `cli("nx", ["run", target])` | Starts `nx` directly, but only for the scenario whose `tool` is `"nx"`. The tool is passed explicitly by the benchmark, not by a default. | Nothing for the default. |
| `B/🧩️units/⌨️command/🟦️.ts:46-48` and `…/🚏️plan/🚪️public/🦀️.rs:50,381` (`units emit nx\|bazel`) | Closed list, `semio` not offered | Nothing for the default. |

---

## 4. Class: TEST OR FIXTURE THAT EXPECTS NX (2 default-relevant, plus explicit ones)

| Place | What it assumes | What must change |
|---|---|---|
| `B/🔌️backends/🧪️tests/🌿️environment.json:4-5` case `"id": "default"`, `"backend": "nx"`, expects `NX_DAEMON: "false"` **[read]** | This is the only test that pins the **default** backend to nx. | Rename the case to an explicit `nx` case and add a `semio` default case, or switch the default case to `semio`. |
| `.github/workflows/build-system.yml:591-650` parity job: `repo tools setup all` (line 609), `repo --tool=nx affected … --dry-run` (637), cache-proof with `tool: nx` (640-643) **[read]** | The job relies on `tools setup all` having installed nx. After the nx-setup change (plan step C) it no longer does, so this job will refuse. | Add `repo tools setup nx` before the nx steps. |
| `B/🔌️backends/🧪️tests/🟦️.ts:41-44` (exactly one default; `policy.defaultTool` undefined) **[read]** | Checks the registry shape; it follows the registry. | Nothing. |
| Explicit `nx` (not default): `B/🧭️invocation/🧪️tests/ancestor.test.ts:10` (`tool:"nx"`), `B/🌡️host-capacity/🧪️tests/🔼️upgrade/zz-dbg.test.ts:86` and `zz-de.test.ts:84` (`{tool:"nx"}`), `L/🧪️testing/🌱️genuine-birth/🔣️.json:11-13` (`SEMIO_BUILD_TOOL: "nx"`), `🔨️modules/🚀️launcher/🧪️tests/💽️cache-route/🔣️.json:40,51` (`--tool=nx`) **[read]** | Explicit tool, not the default | Nothing. |
| About 816 test or fixture files whose path or content contains the token `nx` (count by regex; mostly `--tool=nx`, `nx` path segments, and bench fixtures with 500 hits in `B/📏️incremental/🏎️bench/🧪️tests/🧫️fixtures/🔣️.json`) | **[unclear]**: not classified one by one. I read the default-relevant ones only. | A later sweep: search for runs without `--tool`. |

---

## 5. Class: TEXT ONLY (documentation, help, catalogue text, config)

| Place | What it says | What must change |
|---|---|---|
| `README.md:172` (EN "Select"), `:185` ("Use Nx for the default flow"), `:730` ("Nx is the default backend"), `:741` (`repo tools setup all # pinned Nx and Bazel`), `:747`, `:749`, `:751`, `:780` (table: `nx, bazel, semio`, status "staged"), `:864` ("Nx remains the default build tool") **[read via grep]** | Nx as default | Rewrite for semio default. |
| `README.md:1043` and `:2189` (DE) | Says the default is `defaultTool` of the policy. **That key does not exist** (`B/🔣️policy.json` has no `defaultTool`; the backends test asserts it is undefined). Stale. | Point to the registry row with `"default": true`. |
| `README.md:1068`, `:1156`, `:1233`, `:2214`, `:2288`, `:2364`, `:1395`, `:1408`, `:1994` | Nx first, `--tool=nx|bazel` lists, `build-tool (SEMIO_BUILD_TOOL=nx|bazel)` | Update the lists; add semio. |
| `README.md` line numbers above are EN and DE mirrored (the DE sections are at roughly 1395-2364). | — | Keep EN and DE in sync. |
| `📓️build-guide.md:11`, `:299` ("else the policy default (nx)") and `:19`, `:307` ("never start `nx`") **[read]** | Nx as default | Update to semio. |
| `B/⚙️operations/🔣️catalog.json:24-25` (`--tool` help: "the policy default (nx)") **[read]**; the derived help and runtime JSON `B/⚙️operations/📖️help/🗜️runtime/🔣️.json` and `B/⚙️operations/🗜️runtime/🔣️.json` repeat it [read line 1] | Text says nx | Generate or edit with the catalogue. |
| `…/🎛️commands/🗂️registry/🔣️.json:84` synopsis `repo [--tool=nx\|bazel]` **[read]** | Closed list in text | Add `semio`. |
| `…/🔌️mcp/🖼️assets/🏗️build-surface.json:18` (`--tool` description: "for example nx or bazel; otherwise the default of the build policy") and `:551` (`which` enum `nx`, `bazel`, …) **[read]** | Text plus a closed enum | Update text and enum. |
| `…/🔌️mcp/🗄️repository/🦀️.rs:435` (server instructions: "--tool=nx|bazel") **[read]** | Text | Update text. |
| `…/🎛️dashboard/README.md:170` (`SEMIO_BUILD_TOOL=nx|bazel`) **[read via grep]** | Text | Update. |
| `.github/actions/cache-proof/action.yml:10` ("nx or bazel") and `.github/workflows/build-system.yml:2, 9, 14, 43-44` (comments: "Bazel as the default implementation") **[read]** | Text | Update. |
| `nx.json` (root) lines 2, 136, 157 (`cacheDirectory: .cache/b/r/m/nx/artifacts`) | Nx config. Read only when Nx runs, so it does not start Nx. | Nothing for the flip; delete with Nx later. |
| `.gitignore:64-68, 635, 667-668`, `.nxignore:1`, `.dockerignore:15` | Ignore Nx folders | Nothing. |
| `.devcontainer/*` (README, Dockerfile, devcontainer.json, docker-compose.yml) | No Nx or `tools setup` line found [read via grep] | Nothing. |
| `AGENTS.md`, `CLAUDE.md` | No match for `nx` or `SEMIO_BUILD_TOOL` [read via grep]. Not edited. | Nothing. |

---

## 6. Most serious places (in order)

1. **Direct lane is a second default** (`B/🔣️policy.json:10`, `B/🗂️queries/🧬️schema/current-plan.json:12`, `B/🗂️queries/current_plan.rs:161, 277-278, 293, 488`). With no tool named, the direct route runs `semio`, but if it declines the TypeScript route runs the registry default. After the flip they must agree.
2. **No-tool `run` after the flip would install the whole root workspace, including Nx** (`B/⌨️command/🏃️task/🤝️shared/🟦️.ts:33`, `B/🚀️bootstrap/🟦️.ts:66-67, 202`, catalogue `requires: dependencies`, root `package.json:277, 423`). The Nx consent gate (`requireSetUp`) only covers the `nx` tool, so `semio` would download Nx.
3. **`run.ts:89` ignores the tool** when computing `needsDependencies`.
4. **CI parity job** (`.github/workflows/build-system.yml:609, 637, 640-643`) depends on `tools setup all` installing nx, which step C no longer does. It will refuse until `tools setup nx` is added.
5. **Backends test case `"default"` pins nx** (`B/🔌️backends/🧪️tests/🌿️environment.json:4-5`).
6. **Stale docs**: README `defaultTool` (`:1043`, `:2189`) names a key that does not exist.

## 7. Unclear (not settled)

- `B/🚀️bootstrap/📜️script.ts:702`: the bootstrap registers `NxScript` under the name `nx` and routes `args` into it. Whether a command without `nx` as first word reaches `NxScript` was **not traced**.
- Body of `completeBuildEnvironmentInstallerV1` (what exactly `bun install` covers): **not read**. Point 2 above is from the call chain.
- Env-only readers in §3: only the first lines were read; the fall-through to the registry on each path was **not traced**.
- The ~816 test and fixture files that mention `nx` were **not classified one by one**; only the default-relevant ones were read.
- `…/🪞️parity`, `…/📥️caller/🛰️service` and `…/🗂️queries/📋️catalogues/🦀️.rs:196` closed lists: decision needed on whether `semio` is included.
- Which files `repo tools setup "$BUILD_TOOL"` gets `BUILD_TOOL` from in `.github/workflows/acceptance.yml:72` and `build-system.yml:183, 271, 518`: **not read**.
- Whether the MCP server's no-tool calls take the direct lane or the TypeScript route: **not traced**.

---

## 8. Counts per class

| Class | Sites |
|---|---|
| Second default of its own | 4 |
| Would start or download Nx when no tool is named (after the flip) | 6 |
| Follows the registry | about 30 (the registry row, TS and Rust readers, dashboard, verification, env-only readers, closed lists listed in §3) |
| Test or fixture that expects nx | 2 default-relevant, plus about 5 explicit nx tests, plus about 816 files not classified |
| Text only | about 35 (README, build guide, catalogue text, MCP text, CI comments, config files) |
