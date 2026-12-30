# Native graph: what waits for "install captured"

| file | what | checked |
| --- | --- | --- |
| `native-private-only.patch` | native fresh graph seals into `.cache/b/g/native` only; shared head never written; test `shared-head-untouched.json` | `git apply --check`, rustfmt; not compiled, not run |
| `native-identity.patch` | own producer identity; native readers admit it for queries and refuse plans and task inputs; shared case, Rust and TypeScript test | `git apply --check`, rustfmt; not compiled, not run |
| `compare-producers.py` | differences between two graph documents per project and part | its case holds |
| `named-groups/` | `default` and `production` from facts | rustfmt only; expected values by hand |
| `facts/` | owner, tools, owner tree, output exclusions | rustfmt only; by hand |
| `interning/`, `compaction/` | shared groups (ordered list type); exact files into closure tokens, own glob matcher | rustfmt only; by hand |
| `native-groups/` | `cargoToolchain`, `ownerPrivate`, `nativeSources`, `nativeInterface`, `nativeTestSources` | rustfmt only; by hand |
| `artifact-groups/` | suites, typed closure fixed point, both artifact groups | rustfmt only; by hand |
| `private-reader/` | stamp check of files and directories instead of preparing the tree; says when it prepares in full | rustfmt only; producer and CLI calls are written by `driver/wire.py` |
| `driver/` | facts → all groups (incl. artifact closure recipes, lock and source closures) into the project node; `python3 -I driver/wire.py <tree>` (after a751's source-set apply step) wires `assemble` and the manifest | wire script tried on a copy, rustfmt; not compiled |
| `source-set/` | counterpart of `cargoSourceSetV1` (a751a5ae56419227a) | theirs |

| `generator-outputs/` | contract inputs, output owners, output paths, check/generate coupling | rustfmt only; **expected values are the TypeScript component's own cases** (its `🔣️.json`), path cases checked against a Python model |
| `fields/` | artifact inputs and receipts, stored Wasm packages, contract checks, coupling, `ownerPrivate` | rustfmt only; by hand |

## Turns
- Turn 3: `native-private-only.patch`, `native-identity.patch`, `native-run/native-run-hold.patch`, `tree-index/three-additions.patch`, `run-direct` catalogue entry. Nothing else from this folder.
- Parity turn, after turn 15: `sh source-set/apply.sh <tree>` (moves a751's crate and adds the workspace member), then `python3 -I driver/wire.py <tree>`; compile `repo-graph-producer` and `repo-cargo-source-set`; then the TypeScript producer writes the expected values and `compare-producers.py` measures. `private-reader/` is wired in the same turn once its CLI call exists.

Expected values: written or checked by the TypeScript producer (22.12., generation 276c3e149235) with `expected/oracle.ts` and `expected/oracle-composed.ts` (`sh one-at-a-time.sh repo capacity run --memory=1024 -- <pinned bun> <script> <workspace> <report> [part] [--write]`). The second script runs one part per call: `release`, `print`, `providers`, `fields`. Not compared: `driver.json`, `generated-dependencies`, the artifact typed closure (not exported). The compaction case with injected helper names stays hand-made (the producer drops helpers outside its workspace); the case added beside it has the checkout's real helpers. Open: the `fields` harness was corrected after its first full run (authored inputs only, cache classification, a producing target) and has not run again (no capacity); `fields.json` is unchanged apart from the contract's `target`.

Open:
- not ported: the `.go` analysis of a project script, declared source contracts, the per-target fields and generator augmentations of producer-gap.md;
- the driver supersedes `artifact-groups/` in the producer (closures stay recipes, resolved by TypeScript); `typed_closure` there is the oracle text for the resolver;
- not ported because no tracked project declares them: declared source contracts (`metadata.sourceInputs`, 0 manifests); not ported: the `.go` analysis; the classes below are written and uncompiled;
- private reader: calls are wired by `driver/wire.py`; the tree index cursor (📇️tree-index) and change log would replace the stats, neither is used yet, and the under-1-s goal is unmeasured;
- `serde_json` has no `preserve_order` here: the driver passes groups and outputs in the authored order, or shared group digests differ from TypeScript;
- the lock in agent-rules.md stays until the installed binary holds `native-private-only.patch`; then compare the shared head's bytes before and after one native fresh run.

## `.go` analysis of project scripts
Text search over all project roots: no project needs it. 23 roots hold their own `go.mod` (found by file); the 4 roots below a Go owner without `🐹️go` in their path (client CLI, library and coordinator TypeScript packages, coordinator Rust) do not call `go` in their script. It is not ported.

## `preciseInputsV1`

`precision/` ports the engine (`precision.rs`, `scan.rs`), its native host (`host.rs`) and a test that runs the TypeScript case file
`📥️inputs/🎯️precision/🧪️tests/🔣️.json`, so those expected values are the TypeScript producer's own. `driver/wire.py` wires it: the
driver narrows each cached target between the Wasm receipt and the owner-private group, as `projectWithDefaults` does.

Differences: no program receipts (a program read is derived each time); the import closure follows relative specifiers only. Where a
specifier is neither an installed third-party package nor `node:`/`bun:`, the host marks itself inexact and the target keeps its broad
inputs. Such targets will differ from the TypeScript producer and show up in `compare-producers.py`.

## Missing target classes by projects concerned (tracked files, 22.12.)

| projects | class | state |
| --- | --- | --- |
| 12 | `wasm` tooling (`withWasmTooling`) | `toolchain-targets/` |
| 2 | host platform outputs | `toolchain-targets/` |
| 2 | release pipeline preparation | written (`release-preparation/`), never compiled; the case is hand-made, no TypeScript corpus covers it |
| 1 | component pass preparation | written (`release-preparation/`), never compiled |
| 79 | `component` and `component-model` targets (79 component crates, 78 of them Cargo-only projects; an earlier count of 1 was wrong) | written (`component-targets/`), never compiled |
| 1 | print catalog targets | written (`print-documents/`), never compiled; command inputs from the relative import closure, to be compared |
| 1 | script providers | written (`script-providers/`), never compiled |
| 0 | root command targets | nothing to port: the root script's `router` is built by `registerRootCommandsV1`, so `rootCommandTargets` finds no `.register` call and returns nothing |

Cargo `build`/`check`/`test` leaves (1366 projects) are already native; stored Wasm packages (10) are in `fields/`. The case file of `toolchain-targets/` is hand-made.

## Private reader calls

`driver/wire.py` also wires `private-reader/` (turn 16). `seal_native` keeps the projects with the stamps of every walked directory,
roster file, script source and project manifest. The CLI answers `show projects` (and `--json`) from them while every stamp holds,
prints the hint in the chosen language, says when the tree moved and it has to prepare in full, and otherwise takes the normal route.
Only project names are answered: `.rs` files are not stamped, so input groups must not be served from this document. The time for the
stamp check is unmeasured. The CLI edit applies to `native_graph.rs` with or without `native-private-only.patch`.

## Print catalogue

Declaring the targets in `📋️project.json` instead would copy the catalogue into 178 targets, and the per-document targets are used (publication tests run `build-<id>`), so the producer expands the catalogue.

## Generated task dependencies

Estimate (static import count over 4109 tracked script targets, an upper bound): 215 projects, 2144 targets; 2137 of them reach `@semio-tech/ui-rs:generate` through 5 modules. Without it: 13 projects, 260 targets.

`generated-dependencies/` ports it; the driver applies it after the artifact fields and before `preciseInputsV1`, the order of `projectWithDefaults`. `driver/wire.py` also adds `value_specifiers` to `imports.rs` (type-only declarations erased). Never compiled. Expected values are the TypeScript graph fixture's (`🧫️fixtures/🕸️graph/🔣️.json`: `sourceDemand.traversal`, `generatedCompileOutputs`).

As TypeScript: the walk stops at declared tool entry modules (the stops of the late `target-sources` recipe; a tool closure holds no generated import by law); scheduling files are pruned from input lists only, after the generated tasks are read.

`compare-producers.py` also compares the withheld-project rows (`unavailable`, whole row by root), so reason codes and their values count once P14b is in.

Larger than TypeScript, never smaller by intent, each listed per target in `generated-dependencies.inexact.json` beside the private generation and counted by `compare-producers.py … report.json generated-dependencies.inexact.json`:
- router words: the whole router is walked;
- compiler programs (`closure.typescript`): every module of the project, type imports included;
- ambiguous producers: all of them;
- an edge onto the target's own output is dropped in an inexact walk (an exact one is refused).

Still possibly smaller, also listed: specifiers that resolve to nothing (`unresolved`, `missing`). A module name in `import()` or `require()` that is not one string literal is listed as `computed` with its file (`computed-imports.json`, held against the TypeScript parser by `computed-imports.check.cjs`).

Risk for parity: over-approximated edges between generators can form a task cycle that TypeScript does not have.

## The native graph answers queries only

`native-queries-only.patch` (turn 3, any order with `native-private-only.patch`): a case that `run`, `run-many`, `affected`, `exec`, `stage`, `capacity` and `tools` never take the native route. `native-run/native-run-hold.patch` is something else (one capacity policy line, `reachableHoldMilliseconds`).

## Direct runs and generated files

The route that runs a target without the sealed graph is `direct()` in `queries/current_plan.rs` with `selected_source::execution`. `serve_fresh_direct` only prints a dry-run plan (an earlier version of this note said otherwise). Neither applies generated dependencies.

`direct-generated/check-direct.ts <workspace>` (pinned Bun) approximates the admission of the direct route from the declarations and follows each admitted script's imports. 22.12.: 4188 targets, 976 admitted, 2 load a generated file at start without its generator: `@semio-tech/print-viz-inference:build` and `:test` (`ui-styling-tokens:generate`, output ignored by git, so absent on a fresh clone). `direct-generated/print-viz-declare.patch` (turn 3) declares the dependency; `execution` then declines the closure as `generator` and the sealed route runs it. File reads and started processes are not followed.

The installed binary (11:57) declines every direct run as `contract` since the producer schema changed at 12:13; the gap returns with the next install.

### The rule (turn 17)

`direct-generated/computed-imports.patch` (built by `computed/apply.py` on a scratch copy of the edited files) holds sealer and reader together.

- Walk: `graph/🎲️computed-imports` follows what a script can load. `🎲️computed-imports/🔣️.json` beside each of 26 loaders (40 sites) declares what its computed names can be. Per site it records the digest of the enclosing top-level declaration, together with the declarations the argument comes from (and, for a parameter, the callers in the same file), taken from the parser's tokens without comments and white space. A change makes the declaration invalid: its targets take the sealed route and the test names file and site. Callers of an exported loader in another file are not covered.
- Sealer: `graph/🎲️computed-imports/🔏️answers` writes after a rebuild (a child process started by the graph host, so the parser stays out of the graph closure) one answer per task: command, directory, `free`, and every file read with size, time and digest, plus the probe paths that did not exist.
- Reader: `queries/direct_answer.rs`, asked by `direct()` after admission. Any missing, stale or `generated` answer declines with its own reason in English and German.
- Deviation from "one lookup in what is loaded anyway": answers live in `.🧬semio/🦑️repo/⚡️cache/build/direct-answers/`, one small file per task, because the owner registry is tracked by git. The cost is one file read and one stat per named file; a digest is computed only when size matches and time differs. Not measured: nothing is compiled yet.
- Shared cases: `queries/🧪️tests/direct-answer.json` (9 cases), run by the TypeScript test now; the Rust test is uncompiled.
- Preflight: `undeclaredMessage` is wired by another agent after turn 15.

Measured with the declarations: of 976 admitted targets 974 reach no generator output by any import, 2 do (`print-viz-inference`, above), 0 reach an undeclared loader. One declared loader reaches a generator output: `print/🧪️tests/🧬️chart-mutations` (`ui-styling-tokens:generate`). A generator output that appears after a seal is seen at the next one.

### What the check cannot see

Files a script reads as data and whatever a started process reads or imports, including code passed to a child as a string. `direct-generated/process-starting-targets.md` lists the direct targets that start processes: 179 with a start call in the target's own script, 968 of 974 with one anywhere in the loaded closure. It matches call names, so it over- and under-counts.

`compare-producers.py` lists every dependency cycle of both documents with its path (limit 1000, said when reached; `compare-producers.cycles.case.json`).

## `rootCommandTargets` removal (turn 16)

`remove-root-command-targets.patch`. Proof that nothing registers: the function reads only the initializer of a variable named `router` in the root `📜️script.ts` and follows `.register("name", …)` call chains. The file holds no `.register(` at all, its `router` is `registerRootCommandsV1(new ScriptRouter(…), …)`, and the function's own walk run with the TypeScript parser over the file returns `[]`. References removed: the preparation law, the test-body stub and the output-stamp probe.

## Replay of turn 17 with turn 5 in place (22.12., late)
Replayed on copies of the affected files: `source-set/apply.sh`, `driver/wire.py`, `remove-root-command-targets.patch`, `direct-generated/computed-imports.patch` all apply; both `compare-producers` cases hold; the Rust of the copy passes rustfmt's parse. Nothing compiled.

Two changes in `driver/wire.py`, both inside what it writes, none to an interface (`ports/native-execution` needs no change):
- `seal::seal` in `seal_native` now spans two lines (it says `storeBusy` while waiting; already so in the tree, not from a to d). The script anchors on the line with that call's end and keeps the stamps right after the seal.
- `serve_private_projects` passes `&written` to `native_graph_output::exit`, which takes a reference.

`show projects` has two answers after turn 17: the private reader (a private seal exists and the tree has not moved) and the names memo of `d` (`.cache/declared-names`, never sealed). The private reader is asked first and returns to the normal route when nothing is kept.

## computed-imports.patch rebased on native-run's 5-run (23.12.)

`direct-generated/computed-imports.patch` now needs `ports/native-execution/5-run.patch` in place: its three new declines call `step_aside(…, noted)` and their rows sit beside 5-run's new reasons (`computed/apply.py` changed the same way). Checked in a copy of the edited files with 5-run applied: applies, Rust parses, JSON parses, list and both languages agree (42 reasons). Nothing compiled. 5-run's sealed-generation route (`direct_engine.rs`) asks no verdict: its closure comes from the sealed generation.

## ⏱️ Measuring one native seal

`measure/measure.rs` is an example binary of `repo-graph-producer` (copy it to `🧪️tests/measure.rs` of a build copy and add
`[[example]] name = "measure"`, path `../../🧪️tests/measure.rs`). `measure/measure-seal.sh <binary> <tree> <empty scratch folder> [threads]
[seconds] [baseline]` runs one cold seal (no caches read or written, every output below the scratch folder) under `/usr/bin/time -l` with a
time limit and compares with a baseline graph document, saying its age. 23.12.: there is no baseline in the tree (no sealed generation, no
graph document of the TypeScript producer). Not yet run on a built binary.

## 📥️ One import scanner for seal and plan

Turn 17 replaces `imports.rs` with `driver/imports.rs` (`driver/wire.py` refuses when the live file is no longer the one it was cut from);
`native-execution/7b-scanner.patch` is taken over and must not be applied on top. `generated-dependencies/scanner.json` is the shared case:
`node generated-dependencies/scanner.check.mjs <tree>` runs it through the live TypeScript scanner (23.12.: 22 cases, 0 differences), the
Rust tests in `imports.rs` and `inputs/generated_dependencies.rs` run it after the build. A JavaScript transliteration of the Rust scanner (`generated-dependencies/mirror`: `diff.mjs <tree>`, `urls.mjs <tree>`)
named the same module sets as TypeScript on all 31,685 tracked modules in both scopes, and missed no URL reference; it also names URL paths
written in strings and comments in 28 files (a larger closure). These files are named in `generated-dependencies/url-text-paths.json` (checked by `mirror/url-text.mjs`): one of them widens a walk, to a sibling test module; none reaches a generator output, so no difference is expected from them and `compare-producers.py` prints their names while counting every difference. The Rust itself is not compiled.

## 🧳️ 11a, producer half

`11a-producer-half.patch` applies on top of turn 17 (never inside it) and goes live in one step with
`native-execution/11a-relative-commands.patch`: its test reads that patch's case file, and with one half alone the two producers name every
wrapped script differently.
