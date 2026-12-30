# 🐙️ Turn after 0 to 6: `semio` becomes the default build tool

Decided by the coordinator on 23 Dec. Patch: `10-default-semio.patch` (written, refitted on the live tree; what is missing: `what-is-missing.md`). The change itself is the `default` entry in `🏗️build/🔌️backends/📋️registry/🔣️.json`. Places that assume a default: `default-tool-places.md` and A1 in `../graph-without-nx/plan.md` (its text belongs to a571d67122f5a1412; nothing is changed there).

## Conditions

1. Comparison on real targets before the change: plan, order, outputs and exit code, native against the TypeScript semio route and the sealed plans, one sample per executor and per language. Not possible here: a comparison with Nx itself, which is not installed.
2. One entry decides; no second default in MCP, dashboard or launchers.
3. A request the native route cannot serve names the reason and what helps. It never reaches a route that would fetch Nx unasked. `--tool=nx` stays, with a clear refusal where Nx is not set up.
4. The cost of the first runs with an empty store, measured on three targets.

## Open points of A2 and what the native engine does

Read in the code on 23 Dec: the TypeScript engine has closed several of these points since A2 was written. "Shown" names the proof for the native engine.

| Point of A2 | TypeScript semio engine (read, not run) | Native engine | Shown |
| --- | --- | --- | --- |
| Terminal output of a cached task is replayed | yes (`readLog`) | yes | engine test `unchanged_inputs_are_stored_and_replayed` passes |
| `"parallelism": false` runs alone | yes, takes every slot | yes | engine test `every_shared_course_stays_within_its_allowed_outcomes` passes |
| Output styles and `--verbose` | yes (`semioOutputV1`) | yes | engine tests `every_output_style_writes_the_shared_text`, `lines_of_tasks_on_several_threads_never_interleave` pass |
| `exec` in project dependency order | yes (`buildProjectOrderV1`) | yes (slice 6) | TypeScript cases only; the Rust is not compiled |
| Default parallelism that respects memory | yes (`semioDefaultParallelV1`: cores and memory) | yes with `6b-default-parallel.patch`; a container limit is not read | shared cases; repo-cli not compiled |
| Persisted run record with status per task | not checked | not checked | open |
| `affected` equals Nx | - | equals the TypeScript selection in the cases, not compiled | Nx itself: open |

## Still to do

- See `what-is-missing.md`. Comparison and measurement need a sealed graph of this tree.

## Blocked condition 3 until 9b: the workspace install contains Nx (read in the code on 23 Dec)

`9b-remove-nx.patch` is the way out that was taken (way 1 below); it is written, not live. The gate described further down is then not needed.

`run`, `run-many`, `affected`, `exec`, `watch`, `graph` and `show` require `dependencies` in `⚙️operations/🔣️catalog.json`; only `inputs` exempts `semio`. When the TypeScript route answers, `⌨️command/🏃️task/🤝️shared/🟦️.ts:33` then ensures the complete root install. Root `package.json` names `nx`. So with `semio` as the default, a machine whose install is missing or stale would still fetch Nx unasked. With a current install nothing is fetched.

Ways out:

1. Recommended: Nx leaves the root manifest and `bun.lock` first (`../graph-without-nx/plan.md`, B2 step 5). That needs the user's yes.
2. Until then: the default changes, and an install that would bring Nx is refused with what helps. A fresh machine then no longer sets itself up without a command, which contradicts the zero-touch rule.

## Patch 10: refitted on the live tree (23 Dec, afternoon)

Applies after 9b and 9c with `patch -p1 -N --verbose`, no offset, no fuzz. TypeScript tests ran (`what-is-missing.md`); Rust is not compiled. The two compact catalogue files and the help snapshot are derived: after another catalogue patch do not merge them, write them with `bun ⚙️operations/🗜️runtime/🟦️.ts`, `bun ⚙️operations/📖️help/🗜️runtime/🟦️.ts` and `bun ⚙️operations/🧪️tests/🧫️fixtures/📖️help/🟦️.ts`.

### Unnamed command on the TypeScript route after the change (read, not run)

`B` = `…/📚️library/🏗️build`. The backend is `semio` (`B/🧭️invocation/🟦️.ts:191`, `SEMIO_BUILD_TOOL ?? registry default`).

| Command | Path | Install |
| --- | --- | --- |
| `run`, `run-many`, `affected` | `B/⌨️command/⚙️runtime/🟦️.ts:60` → `🏃️task/🤝️shared/🟦️.ts:33`, then `🤝️shared:26` → semio backend `execute` | yes |
| the same with `--dry-run` | `🤝️shared:31`, `B/🧭️selection/🟦️.ts:20` | none (new: under `nx` it installed) |
| `exec`, `watch` | as `run` (`exec --dry-run` none) | yes |
| `graph`, `show projects\|targets` | `⚙️runtime:59`, sealed query, graph policy unnamed or `current` | none |
| `show project` without a graph policy, `graph` with `SEMIO_BUILD_GRAPH_VERIFY=1`, `--graph-policy=fresh` | `⚙️runtime:60` | yes |

Where "yes" means: `semio` has no `requireSetUp`; `B/🚀️bootstrap/🟦️.ts:67` gives `closure:false`; the locks are checked (`🤝️shared:33`); `ensureBuildEnvironmentV1` (`🚀️bootstrap:202`) does nothing when the receipt is current, otherwise `:255` refuses only under `SEMIO_REPO_DOWNLOADS=off` and `:257` runs the complete installer (`:119`), which holds `nx` (root `package.json:277`). No Nx consent is asked on this path. That is the whole gap.

Smallest correct gate, not in this patch: in `🤝️shared:33`, wrap `environmentPlan.install` (it is called only when something must be installed). For a tool other than `nx`, first take the `nx` packages of the root `bun.lock` that no local cache holds; if there are any, refuse in English and German with their names and the explicit command (`repo dependencies sync --all`). A fully cached install proceeds. This still costs zero-touch on a fresh machine; the real repair is B2 step 5 of `../graph-without-nx/plan.md`.

### `--tool=nx` where Nx is not set up: decided, patch 9c

Decided by the coordinator (23 Dec): `--tool=nx` on the command line, or `tool: "nx"` in an MCP call, is the request; missing locked packages are fetched, each announced with name, version and size (or "size unknown") before the fetch, and `SEMIO_REPO_DOWNLOADS=off` refuses. `SEMIO_BUILD_TOOL=nx` or a default asks for nothing: without Nx set up the command stops and names `--tool=nx` and `repo tools setup nx`. `9c-nx-request.patch`, after 9b and before 10, does this.

### Behaviour that changes with the default, beyond the text

`inputs` without a tool is answered natively and needs no install; dashboard builds now name `semio`, so they may take the direct route; dry runs install nothing; the host capacity and selection shortcuts for `semio` apply to unnamed commands.

### CI

The parity job now runs `repo tools setup nx`. The manual input keeps its explicit default `bazel`. With the input `nx`, the `host`, `suites` and `bench` jobs set Nx up in a step of their own since patch 9c.

### Commands for later (after applying to the copy)

TypeScript, in the tree root, each as `SEMIO_REPO_SELF_REINSTALL=off SEMIO_HOST_CAPACITY_DIRECTORY=<scratch> sh <ticket>/one-at-a-time.sh ~/Library/Caches/semio/runtimes/bun/<pinned>/bun test <file>`, `L` = `./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`:

- `L/🏗️build/🗂️queries/🧪️tests/default-tool.test.ts`
- `L/🏗️build/⚙️operations/🧪️tests/📦️requirements.test.ts`
- `L/🏗️build/⚙️operations/🧪️tests/🟦️.ts`, `…/🗜️runtime/🟦️.ts`, `…/📖️help-runtime/🟦️.ts`, `…/📸️help-snapshot/🟦️.ts`
- `L/🏗️build/🔌️backends/🧪️tests/🟦️.ts`
- `L/🏗️build/🧭️invocation/🏃️run/📦️dependency-capacity/🧪️tests/🟦️.test.ts`
- `L/🏗️build/🧪️tests/🕸️graph/🧭️portable-cli/🟦️.ts`
- `L/⚡️caching/🚀️bootstrap/🛠️tools/🔐️consent/🧪️tests/🟦️.ts`
- `bun ./.🧬semio/…/check-undefined-names.ts` over the two changed sources.

Rust (compiles; one round at a time): `sh check.sh test p10 repo-cli repo-library-build-graph` in this folder, and `./🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/♻️reuse/🟦️.ts` (calls `rustc`).

Not checked: TypeScript tests that start `repo` without `--tool` were not classified one by one. No comparison on real targets and no measurement (conditions 1 and 4) happened here.

## Decided: `--tool=nx` may fetch Nx, nothing else may

The download rule (`../../download-rule.md`, rules 1 and 5) holds for the flag. Patch `9c-nx-request.patch` (written, refitted on the live tree, patch 10 applies on top, TypeScript tests pass, not compiled):

- One typed value, `NxRequestV1` (`tool-setup` or `tool-flag`), set from the parsed command line (`namedBuildToolV1`), never from the environment. The MCP server puts `--tool=nx` at the head of the child's command line (`namedBy` in the build surface); a fleet-routed call keeps only the variable, so its worker has to be set up already.
- A command that names no tool never fetches Nx through the consent gate from 9c on. The complete root install is a second way (see "Blocks condition 3"): closed only once 9b is in. The test case for it reads the root `bun.lock` and fails before 9b.
- CI: `host`, `suites`, `bench` and the devcontainer sweep started with input `nx` run `repo tools setup nx` first.
- Now refused where Nx is not set up, though it worked before: a dashboard or script run that chooses Nx only through `SEMIO_BUILD_TOOL`.

Commands for later (TypeScript as above, `L` as above):

- `L/⚡️caching/🚀️bootstrap/🛠️tools/🔐️consent/🧪️tests/🟦️.ts`
- `L/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🧳️supply/🧪️tests/🟦️.test.ts`
- `./🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🧪️tests/🏗️build-surface/🟦️.ts` and `…/flag-contract.test.ts`
- Rust: `sh check.sh test p9c repo-mcp`: `a_named_tool_reaches_the_child_as_its_flag`, `neutral_build_invocations`.
