# 📦️ Nx leaves the root manifest and lock (`9b-remove-nx.patch`)

State 23 Dec: `9b-remove-nx.patch` is written, not live; 121 files (113 changed, 7 new, 1 deleted); applies on the live tree without offset or fuzz. What is missing: `what-is-missing.md`. Inventory of packages and users: `nx-inventory.md`.

## Rewriting `bun.lock` without network

Scratch copy with only the manifests, the patches and the lock; Bun 1.4.2, `install --lockfile-only --ignore-scripts`; network denied by the system sandbox; empty HOME and package cache.

| Change | Result |
| --- | --- |
| none (control) | works, same content; Bun writes another text format than the lock in the repository |
| root `package.json` without `nx` and its patch | works |
| the tools member (`⚡️caching/🚀️bootstrap/🛠️tools`) without `nx`, `@nx/js`, `@nxlv/python` | **fails**: Bun asks the registry again, for 91 requirements of many workspace members, not only of this one |
| both | **fails** for the same reason |

The root change alone does not remove Nx: the tools member still requires it, so it stays in the lock. Bun therefore cannot make the needed lock here without network, and the work on the lock stops at this point. Not tried: a local package store with stored registry answers.

With network, Bun would have to look up these 91 requirements. Some are open ranges such as `react@^19.2.3`, so a rewrite could also move versions; the result would have to be compared entry by entry with today's lock. The list is every line `failed to resolve` of the two failed runs.

Another way, not done: take the entries that only Nx needs out of the lock with a script, then let Bun confirm it without network (`install --frozen-lockfile --lockfile-only` in the scratch copy). No version moves and no network is needed, but the lock is then not written by Bun. The coordinator decides.

## Entries removed by a script (coordinator's option 1), all in the scratch copy, no network

`lock-remove-nx.py` walks forward from every workspace over the lock's own edges and cuts the text. `lock-check-nx.mjs` searches backward from every entry. `lock-compare.py` compares which entry each requirement gets, wherever it lies. All three stay in the ticket.

| Condition | Result of the script | Saved once by Bun after the script |
| --- | --- | --- |
| Only removals, remaining entries byte-identical | yes: 1786 entries, 265 removed, 1521 kept; also gone: the Nx requirements of the root and of the tools member, and the Nx patch line | no: Bun moves entries to other places; every entry's content is one of today's |
| No version moves | yes, 3081 requirements get the same entry | **not for everybody**: the copies of `@napi-rs/wasm-runtime@1.2.5` found `@emnapi/core` and `@emnapi/runtime` in 1.9.2, 1.11.0, 1.11.2 and 1.11.3 before, and only in 1.9.2 and 1.11.3 after; so some copies get another version, or are gone. No version is new to the lock. All other requirements are the same |
| Independent second check | the same 265, no orphan before or after | - |
| Bun accepts it frozen and offline | yes, no lookup | yes, no lookup |
| Bun writes the same bytes back | **no** | yes, a second save is identical |

So conditions 1 and 3 cannot both hold: with Nx gone, other packages move to the top level when Bun saves. Even today's lock is not written back with the same bytes: Bun uses another text format than the file in the repository (same content).

The tools member was tested with an emptied manifest. Whether it goes completely is decided by `nx-inventory.md`.

## What a changed root lock costs and what starts the install

Cost, read in `📦️dependencies/🚦️concurrent/🧬️schema/🔣️.json` and `concurrentAdmissionV1`: one generation of one dependency scope holds about 1.5 GiB (six generations measured on 24 Nov). An install is admitted when the recorded size of the scope plus 15 % is free and the disk floor stays, so about 1.7 GiB above the floor. The old generation stays until it is collected. Time: not measured, no recorded value found. Whether other scopes than the root become out of date with the root lock is not checked.

What starts it (report of aadd8bbb753022323, from reading the code, not run):

1. `repo dev`, `verify`, `test`, `components`, `bench`.
2. `run`, `run-many`, `affected`, `test`, `test-file` and cached commands on the TypeScript route. Cache ledger queries refuse instead; `claim`, `leases status`, `capacity status` install nothing.
3. `repo typecheck` and the matrix-source stage of MCP.
4. `repo dependencies ensure` and `sync`.
5. The MCP start, only when no server is published and the disk is above the floor.
6. Any command, when a key package of the front door is missing or has another version: a small `bun add` into a private folder.

Not checked by anyone yet: `tools setup`, `repo:install`, `repo-mcp:install`, `workspace:setup`, the fleet readiness stages. Since 23 Dec 00:24 the producer admits an install only if the free space minus the need stays above the hard disk mark.

So the disk is guarded, but on a machine with enough disk the first ordinary command after the change installs, and may download. The moment for this patch is therefore the coordinator's, after the user's answer about downloads.

## Which lock: the script's, unchanged

Rule of the coordinator (23 Dec): Bun's saved version, if every edge resolves as today; else the script's version. `lock-compare.py` and `lock-edges.mjs` (written separately, another reading of places) walk both locks in step from every workspace and compare the whole entry at every edge. Both give the same answer.

| Lock | Edges | Kinds of edge that differ |
| --- | --- | --- |
| script | 3167 | none |
| saved by Bun | 3176 | 6 |

The six, reached for example through `storybook` and `@bytecodealliance/jco` and their WebAssembly packages:

- `@napi-rs/wasm-runtime@1.2.5` asks `@emnapi/core`: 1.11.0 becomes 1.9.2; 1.11.2 becomes 1.9.2
- `@napi-rs/wasm-runtime@1.2.5` asks `@emnapi/runtime`: 1.9.2, 1.11.0 and 1.11.2 become 1.11.3
- `@emnapi/core@1.9.2` asks `@emnapi/wasi-threads`: 1.2.2 becomes 1.2.1

So 9b takes the script's lock. The first time someone lets Bun rewrite the lock, these six change; that belongs to the next deliberate dependency update.

Top level of the script's lock (`lock-imports.py`, 32920 source files, 2092 config files): 191 packages go, none is new, none has another version. Of the 191, source files import only `nx` and `@nx/devkit`. The scan reads import, require, resolve and mock calls with a literal name; names put together at run time are not seen. In config files, besides Nx: `tmp` in the root `overrides`, which then has no effect (only Nx used it; kept, so that the override still holds if `tmp` comes back), and `tar-stream` in `🎓️teaching`, which is not a workspace of the root and has its own lock.

## The patch (23 Dec): what was decided

Order: 9b, then 9c, then 10. All three apply without offset or fuzz on copies of the files. The lock was made again from the live `bun.lock` with `lock-remove-nx.py`: byte for byte the accepted one.

- **The recipe** is the new folder `⚡️caching/🚀️bootstrap/🛠️tools/🧶️nx/`, outside the root `workspaces`: `package.json` (name, `packageManager`, the four pins, `semio.toolPatches`) and the tool lock. The tools member keeps `typescript` and its dev dependencies. `NX_RECIPE_V1` in `🔗️activation/📍️resolve/🟨️.mjs` is the one place that names the folder.
- **The recipe lock is not derived from the root lock.** The managed copy already had its own lock (`🛠️tools/bun.lock`); it moves unchanged. `lock-nx-recipe.py` derives one from the root lock (425 entries, all 922 edges as in the root) and shows why not: 32 packages would get other versions than the 394-entry lock installs today, and the copy would get another identity.
- **Identity:** computed with the SDK functions, the same before and after (`e921066e…` on macOS arm64); the derived lock gives another one. An installed Nx copy stays valid.
- **Tests:** `⚡️caching/🧪️tests/🔮️nx-oracle/` resolves Nx from the managed installation only; without it a test is skipped and prints the reason in English and German. The count of 14 files in `nx-inventory.md` was too low: `require.resolve("nx/…")` and `node_modules/nx/` paths were not counted. Without Nx only the statements that need it are skipped (table below).
- **Temporary workspaces** of seven tests linked the whole root `node_modules`; they now get `nx`, `@nx` and `@nxlv` from the managed installation.
- **Traced:** `📜️script.ts:485` resolves from `tooling.cli` (the managed copy). The toolkit tests run `.nx/installation/node_modules/nx/…`. Neither needed the root copy.
- **9c** now names `🧶️nx/bun.lock` in its two fetch announcements.

## Law functions without Nx

A skipped part prints the law, the part and the reason in English and German.

| function | without Nx |
|---|---|
| `testNativeInventory` | split: inventory, fixture projects and tags, configuration sources run; agreement with the native graph, target count, properties, cacheability skipped |
| `testGeneratorInputReceiptReplay` | split: replay schema runs; the Nx runs skipped |
| `proveCachePolicy` | split: policy vectors run; `isCacheableTask` skipped |
| `testCacheContracts` | split: skipped are daemon environment, socket frames, `isCacheableTask`, `getOutputs`, the styling task graph; all else runs |
| `testHubBuild`, `testTrunkLockfile`, `testGeneratorOwnership` | split: only the Nx task graph skipped; ownership also skips its `nx run` cycles |
| `testSelectedPackageIdentities` | split: package and project names run; Nx package inference skipped |
| `testWorkspaceRoots` | split: the helper cases run with a set `SEMIO_WORKSPACE_ROOT`; Nx task environment skipped |
| `testBunDependencies` | split: lock graph and Bun resolver run; the Nx hash planner skipped |
| `testWorkspaceWatchIgnores` | split: ignore rules run; Nx watcher skipped |
| `testWatcherReadiness` | split: our environment and watcher-wait cases run; Nx client, daemon selection, Nx watch output skipped |
| `testDependencyBootstrap` | split: target, import closure, cold Bun setup run; the `nx run` cycles skipped |
| `testNxTooling` | split: the recipe manifest asserts run; acquisition and comparison skipped |
| `testNxBootstrap` | split: alias and import closure run; comparison with native Nx skipped |
| `testStylingOutputs`, `testWgpuLiveActivation`, `testWgpuGeneratorPublication`, `testCargoCleanupBoundary`, `testInferredNativeInputs` | split: static, projection and source checks run; the parts that execute `nx run` skipped |
| `testNxDaemonDiagnostics`, `testNxDaemonTaskEnvironment`, `testNxDaemonRetention` | wholly Nx: each only runs a script against the daemon client, environment hash or logger of Nx |
| `testGraphCoalescing` | wholly Nx: evaluates the graph recomputation source of Nx with its error types |

`test` blocks are split the same way (owner argument delegation, toolkit use, retained reuse, import context, the two patch vector tests, ignore membership, source discovery, graph projection, policy facets, aggregate scheduling, cache input boundary, collection boundary, caller authority, original root). Still wholly skipped, because every assertion goes through Nx: the other `actual …` native-caller tests (they need an Nx task graph), the other patch tests (vendor sources), graph publication, pinned publication, glob matching, native input vocabulary, the two owner admission oracles, the e2e suites.

Tests that reached Nx through `.nx/installation/package.json` passed only because Node resolution fell back to the root `nx`. Guarded now where they were run: `🔌️nx-engine`, `🛂️admission`.

## Failures on the running set

Compared with today's files in a scratch copy past the root load refusal (`NX_CACHE_DIRECTORY`, `SEMIO_NX_FIXED_STORAGE`). 9b causes none; same error text on both sides:

| test | cause |
|---|---|
| `original Nx launch issues authority …` | stale test: it evaluates `launch` without `sourceLaunch` (bootstrap `📜️script.ts:429`): `ReferenceError` |
| `actual native owner process …` | scratch path too long (`private-repository-parent-too-deep`); passes on both sides in a short path |
| `core project discovery …`, `publisher refuses …` | run under `bun test` without a repo-issued caller: `Original native caller capabilities required` |
| `production cache inputs …`, `exact example collection …`, their `beforeAll` | same kind: no parent Script invocation, no graph writer custody |

They looked new because the two files did not load before (static `nx` import, or the root refusal). No longer failing: `ordinary Nx published dependency graph …` and `ordinary Nx retained Process sources …`. They are skipped, not repaired: they read a published graph in `.nx/workspace-data`, which the scratch copy lacks.

Run after the split, in a copy whose `node_modules` holds only the names of the new root lock: no new failure in the sets run; law, recipe, read-only and 9c tests pass (bundle isolation: 5 of 6, the Python oracle has no interpreter).

Law functions called directly: ten pass. Seven fail before any skip point, identically on today's files: `testWorkspaceRoots`, `testWatcherReadiness`, `proveCachePolicy` (fixture paths that do not exist), `testNxBootstrap` (copies a missing source), `testHubBuild`, `testStylingOutputs`, `testGeneratorOwnership` (outdated assertions). Their split is type-checked only. Not called (they need Cargo, an install or an issued invocation): `testNativeInventory`, `testCacheContracts`, `testDependencyBootstrap`, `testTrunkLockfile`, `testBunDependencies`, `testCargoCleanupBoundary`, `testWgpuLiveActivation`, `testInferredNativeInputs`, `testGeneratorInputReceiptReplay`.

## The first `tools setup nx` after 9b (ask before it)

| platform | to download | unpacked size |
|---|---|---|
| macOS arm64 | 222 of 368 packages | about 71 MiB |
| Linux x64 | 223 of 369 | about 52 MiB plus `@nx/nx-linux-x64-*` |
| Windows x64 | 222 of 368 | about 52 MiB plus `@nx/nx-win32-x64-msvc` |

The lock records no sizes. Measured read-only from installed and cached copies (25 packages from another version); the compressed download is smaller and was not measured. It assumes the machine cache still holds the other 146 packages; without it, all packages (about 150 MiB unpacked on macOS).

## The reach into `.nx/installation` (23 Dec, second round)

The patch now also covers the test files that load through `.nx/installation/package.json`, or reach `nx/…` by the root: pinned packages (ajv, typescript, lodash, glob, …) come from the root, Nx through the `nx-oracle` helper, and only the statements that need Nx are skipped. The recipe law has a new part that forbids any other reach (12 named exceptions, all scratch fixtures or text). A read-only scan of today's test sources gives 108 hits in 72 files, so the law is red without the patch; the law itself was run only with the patch (11 pass). The patch then had 111 files (now 121, see below).

### Test series: stopped, state of the files

One `bun test` per file, today's files (before) and the patch over a `node_modules` with only the names of the new lock (after). Logs and junit results: scratch `s9b-patch/logs/{b,f}`. The two copies of the tree are deleted.

- Before: all 58 files done. After: 57 done, open: `M/🖥️server/🎛️coordinator/🏗️builder/💾️storage/🧪️tests/🔌️nx/🟦️.ts`.
- Without results on both sides, no Nx involved: `L/⚡️caching/📦️artifacts/🔒️bounded/🧪️tests/🍎️image/🟦️.ts`; `L/⚡️caching/🚀️bootstrap/🛠️tools/🧪️tests/🔖️bundle-isolation/🟦️.ts`; `L/⚡️caching/🦀️cargo/📦️units/🧪️tests/🟦️.ts`; `L/🧪️tests/🥾️cross-platform-bootstrap/🟦️.ts`; `L/🏗️build/🏃️execution/🧪️tests/🕸️graph-owners/🟦️.ts` (in this order: package `@semio-tech/process/…` not found; no Python test interpreter; the copy lies outside the repository; the copy is no git repository; the log holds only the Bun header).
- Over the files done on both sides: before 486 pass, 116 fail, 18 skip; after 491 pass, 111 fail, 55 skip.
- Newly red: one, `authored command shorthand …` in `📐️portable-model` (`oracle.env` asserted without the guard). Fixed in the patch after the series; **not run again**.
- The six tests that show as failing only after are in two files that did not load before (causes in "Failures on the running set").
- Changed test files outside the series (33) were not run in it. The last type check (no new diagnostics) was before the one-line fix.

### Newly skipped (37): before → skipped

- `M/🎛️dashboard/🧪️tests/🔬️unit/🧫️dashboard-independent-oracles/🟦️.ts`: Nx independently schedules every inferred command discovery vector (passed); Nx independently schedules every configured renderer language selection (passed)
- `L/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️outputs/👁️observation/🧪️tests/🔑️kernel/🟦️.ts`: actual native content watches stay scoped and logical links invalidate their recorded endpoints (passed); actual alias retarget and directory replacement rebind before immediate content changes (passed)
- `L/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️outputs/🧪️tests/🟦️.ts`: Nx graph native constructors authenticate before creation and every cached reuse (failed); Rust promotion refuses a replaced revision after the real output reader waits (failed)
- `L/⚡️caching/🕸️graph/🔏️seal/📥️membership/📥️journal/🧪️tests/🟦️.ts`: repository journal joins installed native watcher, Git census and no-follow scope (passed)
- `L/⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧪️tests/📥️native-caller/🟦️.ts`: actual Nx graph uses dependency leaves and preserves original selected task edges (file did not load); original frozen mode selects inherited native dependencies with unchanged argv (file did not load); actual dispatcher issues two distinct selected dependencies without rebasing original authority (file did not load); actual Nx dependency forwards only its original literal arguments (file did not load); actual dispatcher refuses foreign or altered native authority before delegation (file did not load); native dispatch preserves authentic zero and nullable original parent authority (file did not load); actual run-many dispatcher retains the installed Nx project and target selection (file did not load); actual native private argument transport preserves selected child argv (file did not load)
- `L/⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧪️tests/🟦️.ts`: the actual Nx schema admits every original CLI argument into the owner boundary (failed)
- `L/⚡️caching/🚀️bootstrap/🔌️nx-plugin/🧮️engine-digest/🧪️tests/🟦️.ts`: a scheduling file among a target's inputs moves its real Nx task hash unless the target names schedulingSourceExclusions, an output-producing file always does (independent oracle: the Nx native hasher) (passed)
- `L/⚡️caching/🚀️bootstrap/🛠️tools/🔁️probe/🧪️tests/🟦️.ts`: the rendered Nx workspace is accepted by the schemas shipped with Nx itself (passed); the Nx probe invocation pins the sandboxed runtime and strips ambient task controls (passed)
- `L/⚡️caching/🧪️tests/🔗️import-edges/🏛️graph/🟦️.ts`: ordinary Nx retained Process sources agree with canonical current dependency authority (failed); ordinary Nx published dependency graph equals the full canonical current graph (failed)
- `L/⚡️caching/🧪️tests/🗿️artifact-source/🟦️.ts`: artifact verification reruns for semantic provider, fixture, DDL and shared control edits (failed)
- `L/⚡️caching/🩹️patches/🧪️tests/🟦️.ts`: output baseline and RPC replies await the actual observation barriers (passed); zero Source events still drain output and marker delivery before graph reuse (passed); Native startup failure settles its allocated watcher and retains both errors (passed); private marker delivery signals shutdown without awaiting its own stop (passed); fatal shutdown reports primary and independent observer failure before exiting (passed); missing daemon ownership exits with one bounded readable error (passed)
- `L/🏗️build/📏️incremental/🤝️concurrent/🧪️tests/🟦️.ts`: the installed Nx writes a run record whose own start and end the harness accepts inside its window and refuses outside it (passed)
- `L/🏗️build/📏️incremental/🧪️tests/🟦️.ts`: the installed Nx writes a run record that the observer reads: a miss executed, local and remote hits restored (passed)
- `L/🏗️build/🔧️tools/🏗️bazel/🎯️affected/🧪️tests/🟦️.ts`: the installed Nx's affected locators give every fixture case the same answer (passed)
- `L/🏗️build/🔧️tools/🏗️bazel/🧪️tests/📥️sources/🟦️.ts`: Bazel caret inputs name the same projects and patterns as Nx's own native hash planner (passed)
- `L/🏗️build/🧪️tests/🕸️graph/📌️pinned-publication/🟦️.ts`: a pinned Nx publication is the only plugin authority (passed)
- `L/🏗️build/🧪️tests/🕸️graph/🔌️nx-engine/🟦️.ts`: portable source glob matching agrees with the installed Nx implementation (passed)
- `L/🏗️build/🧪️tests/🕸️graph/🛂️admission/🟦️.ts`: selected graph admission agrees with independent Nx task prerequisites (passed); selected resource ownership agrees with independent Nx prerequisite edges (passed)
- `L/🧪️tests/⚡️production-cache-input-boundary/🟦️.ts`: native input vocabulary is total while owner overrides and unknown refusals remain exact (file did not load)

## The three open checks and the 22 newly skipped tests (23 Dec, third round)

The tree copies are deleted; the runs used only the files a test imports (`s9b-patch/run`, `mini.py`), one file at a time, with no process above 500 MB.

- **`📐️portable-model`:** 6 pass, 0 fail. `portable models compile under the independent bundler without Nx runtime` was filtered out: `esbuild` passes 500 MB there. It passed in the full series; the patch does not touch the bundled source.
- **Coordinator storage `🔌️nx` test (the open file):** fails at its first line, `Original Next Nx proof resources required`, as it does without the patch; no skip line was added there, the patch only moves two reads to the helper. It is the only failure (0 pass, 1 fail); the run shows that the file loads, nothing about Nx.
- **Type check:** the full check needs more than 500 MB (killed at 499 to 530 MB with 12, 6 and 3 files), so it was not run. Run instead: all changed files without loading their imports (under 460 MB): no undefined name, redeclaration or syntax error that is new; every new message comes from the missing imports. **Unchecked:** types across imports in every changed `.ts` file (signatures, missing exports); the last full check was before the one-line guard and the four tests below.
- **Still applies:** dry run on the live tree after 0c, 7-owners, 7a, 8-mcp and P0, no failed hunk, no fuzz, no offset; every patched file equals the one the patch was cut from, so nothing was re-cut for drift.

### The 22 tests that passed before and are skipped without Nx

| Tests | Why they need Nx | The law without Nx |
|---|---|---|
| dashboard: inferred command vectors, renderer language selection (2) | Nx's task graph is the oracle | checked by the Rust tests of the command tree on the same fixtures (not run here) |
| output kernel: scoped watches, retarget and rebind (2) | the Nx native watcher is the port under test | retarget, rebind, inode replacement and alias invalidation: the fake-port tests beside it; system membership: the first kernel test |
| membership journal: native watcher, Git census, no-follow (1) | Nx native watcher | **was unchecked for our adapter → new test** with a stand-in watcher |
| engine digest: scheduling file and task hash (1) | Nx native hasher | **was unchecked → new test**: the named patterns cover scheduling and no producing files (minimatch and our matcher), the projection keeps the named input |
| probe: invocation pins runtime, strips controls (1) | resolves the Nx CLI | **was unchecked → new test** with a stand-in toolkit |
| probe: workspace accepted by Nx's schemas (1) | Nx's schema files | the rendered workspace equals the fixture (test beside it); acceptance by Nx only matters with Nx |
| `🩹️patches` (6) | they run the patched vendor source of Nx | not checked without Nx; the code under test is not there either. Runs wherever `tools setup nx` ran |
| pinned publication: only plugin authority (1) | patched vendor source | same as above |
| run records written by the installed Nx (2) | Nx's writer is the oracle | our reading of records is checked against fixtures and the Python oracle |
| affected locators (1), caret inputs against Nx's hash planner (1) | Nx as oracle | authored answers with a Python walk; SQLite closure and the refusal test |
| glob matching (1) | Nx matcher was the only expectation for these vectors | **was unchecked → new test** against `minimatch` |
| admission against Nx's task graph (2) | Nx as oracle | `closes canonical source and producer owners` and `keeps resource owners outside prerequisite source groups` assert the same expected values |

The four new tests pass without Nx (`nx-engine`, engine digest, probe, journal). Changed by this: those four test files in the patch.

## Open

- **Downloads.** The table above; in this checkout `.nx/installation` is a dangling link today, so it applies here: it needs the user's yes.
- `project.json` files and generators name `node_modules/nx/schemas/project-schema.json` in `$schema`; after the next install that path is gone (editor help only). Not changed.
- The payload schema repeats the Nx version as a constant; a law checks it against the recipe.
- Not run: everything that needs a managed Nx, the Python oracles, the sealed-supply test, the e2e tests. The full `bun` acceptance of the new root lock was not repeated.
- With a free machine: the full type check and the bundler test of `📐️portable-model`.

## Product workspaces (23 Dec, fourth round)

Five product manifests named Nx in `patchedDependencies` and in their own `bun.lock` (`♻️mit-bestand`, `✏️s`, `🌎️hub`, `🎓️teaching`, `🏢️semio-tech`); the earlier cuts had missed them. 9b now removes them; no lock line is new, no nx entry is left, the edges kept resolve as before. The recipe law has a new test, `no product workspace manifest or lock names Nx` (red without the change, green with it). Not run: Bun's frozen check of these five locks.
