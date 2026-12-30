# 🌱️ Slice 7: plans from live declarations

State: 23 Dec, read against the tree copy of today's live state. Nothing was built or run; counts come from reading manifests. `B` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`, `G` = `../graph-without-nx`.

## Answer

| Part | What it serves | Needs |
| --- | --- | --- |
| `7-owners` | `run <project>:<target> --dry-run --exclude-dependencies` without a usable sealed generation, for a Cargo crate's `build`, `check`, `test` and for any declared target; the closures of no-op targets the direct planner already decides | today's live state |
| `7b` | plans with dependencies, running a crate target from such a plan, cached tasks from such a plan | turn 17 |

A plan of a crate target **with** its dependencies cannot be served from today's state. If the run that wanted 4.4 GB was such a plan, only `7b` removes it.

## What is live

| Piece | State |
| --- | --- |
| Declaration planner for script targets and no-op aggregates (`selected_source::{plan, execution}`) | live; declines every crate (`Cargo.toml` must be absent) |
| Cargo leaves, build modes, Cargo path closure and generator preparation (`assembly::project_document`, `cargo_target`, `prepare_native`, `targets::normalize`) | live in the native producer |
| Generated task dependencies from script imports, named input groups, precision rules, source sets | **not live** (turn 17) |
| Declared computed imports, `direct_answer.rs` | **not live** (turn 17) |

## Facts a plan needs, and where they are

| Fact | Source | Without a graph |
| --- | --- | --- |
| project name to folder | `📋️build-owners.json` (one file, 2,611,865 bytes, 5,791 owners) | known |
| crate leaves exist | the owner's `Cargo.toml` with `[package]` | known |
| declared targets, fixed mode, default mode | the owner's `📋️project.json` | known |
| target defaults | `⚡️caching/🔣️policy.json`: 38 rows, only empty `dependsOn`, no mode | known, compiled in |
| declared `target` and `project:target` dependencies | the manifests of the named owners | known |
| generator preparation of a crate | the `Cargo.toml` of its path closure, root `Cargo.toml`, `🔣️taxonomy.json` | derivable, but not sufficient alone |
| generated task dependencies (script imports) | static import walk, turn 17 | **missing** |
| `^` dependencies | project graph edges, including TypeScript import edges | **missing** |
| inferred targets (component, print, Wasm, root) | inference passes, partly turn 17 | **missing**; the target is unknown natively, so it is declined |

No fact of `7-owners` needs a tree walk or a full owner scan. The one whole-repository file is the registry, which already maps every name and folder.

## Rule that proves equality (`7-owners`)

TypeScript's dry run prints only `roots`, task ids, `dependencies`, `continuousDependencies` and `selected` (`buildDryRunPlanV1`). With `--exclude-dependencies` the closure is the one selected task with empty lists (`planBuildTasksV1`), so four facts decide the whole document:

1. **Owner.** The registry row's folder, confirmed by the manifest there naming the same project (`📋️project.json`, else the Cargo package). Provider-owned roots are declined.
2. **Target exists.** It is declared, or it is `build`, `check` or `test` of a `[package]`. Inference passes only add or overwrite targets, never remove one.
3. **Mode.** Name rule, then declared `buildMode.fixed`, then declared `defaultConfiguration`, else `prototype`: the rules of `targets::build_modes`, which the native producer shares. No pass after it sets a mode, and no target default holds one.
4. **Excluded dependencies still refuse.** TypeScript throws for a literal `target` or `project:target` that names a missing target of an existing project. Every such entry is looked up; one that cannot be confirmed declines. `^` and object forms never throw.

Anything else declines: an unregistered name, a target that is neither declared nor a leaf, forwarded arguments, a mode conflict, an unreadable manifest, a registry or manifest that changed while being read.

The one difference left: TypeScript refuses to build the graph when some *other* project is broken; the native plan of an unaffected target is still served. The rule is "equal whenever TypeScript produces a plan".

## When the native plan is used

Only after `read_task_plan` fails with `NoLocalGeneration` (or `Incomplete`, `Changed` after the retries), or when there is no storage backend, and only for a dry run. A generation that is merely stale is still served with its notices, as today. A decline prints its reason in English and German and leaves the request to TypeScript.

## Cost against the goals (below 300 ms warm, no TypeScript, below 300 MB)

| Step | Files | Bytes |
| --- | --- | --- |
| registry | 1 | 2.6 MB |
| owner manifests of one target and its literal dependencies | 1 to a few | a few KB |
| `7b` only: Cargo path closure of one crate, median / 90 % / largest | 312 / 553 / 816 | 0.6 / 1.2 / 3.3 MB |
| `7b` only: root `Cargo.toml`, taxonomy | 2 | 0.2 MB, 1.4 MB |

Memory is far below 300 MB by size. Time is **not measured**. The one risk is the registry: `capture` validates it against its schema and `declared_registry` parses it again. `7-owners` must parse it once and use the remembered identity (`capture_remembered`).

## Turn 17: what `7b` takes instead of building it twice

| Need | From turn 17 |
| --- | --- |
| generated task dependencies | `G/generated-dependencies/generated_dependencies.rs`, wired by `G/driver/wire.py` |
| input groups for keys | `G/source-set/apply.sh` (source-set crate), `G/named-groups`, `G/native-groups`, `G/precision`, all wired by `driver/wire.py` |
| parity proof | `G/compare-producers.py` with an empty difference for the served targets |

Order: `7-owners`, turn 17 (`source-set/apply.sh`, `driver/wire.py`, `direct-generated/computed-imports.patch`), `7b`. `driver/imports.rs` and `generated_dependencies.rs` hold the scanner and `Walker::read`; turn 17's owner keeps both, and `7b` carries no copy.

`7b` declines a walk with an unresolved or missing module and declines a generator found by a walk that may be larger than TypeScript's (`generated-inexact`). A computed import declines nothing (see below). Until `compare-producers.py` has run on this tree, equality on real targets is unproven.

`7b` also holds running a crate leaf with `--exclude-dependencies`: a run needs the task's definition, not only its id, and TypeScript may wrap a command after reading its script closure. The parity comparison has to show the leaf definitions equal first.

## Shape of `7-owners`

- `selected_source.rs`: one function beside `plan` for a single excluded-dependency task, using the registry, the owner's manifests and `targets::build_modes`; it renders through the existing overlay, so the document has the same form.
- registry crate: one accessor that returns every owner row, also crates without `📋️project.json` (4,089) and owners with packages, which `declared_registry` leaves out. Provider roots stay excluded.
- `current_plan.rs`: one call in the failure arm of the sealed dry run (turns 6 and 7 touch this file).
- Shared cases first: a small made-up workspace, expected documents computed by TypeScript's `planBuildTasksV1` and `buildDryRunPlanV1` over the same declarations, and the decline cases.

## Decisions after 7b's first version (23 Dec)

- **Computed imports do not decline a plan.** TypeScript collects only literal names (`scopedImports`, `⚡️caching/📥️inference/🟨️.mjs:22`), so a computed name adds no dependency there either. The guard stays for direct runs.
- **The scan of all owners is affordable.** Measured 23 Dec at load 11: 11,582 paths, 1,972 files, 4 MB; warm 26 to 29 ms for file times and 74 to 79 ms for reading, cold 536 and 373 ms. 92 files (305 KB) name a producer. The index is remembered.

## Checked against turn 17's scanner (23 Dec)

- **A specifier with a scheme is skipped, and TypeScript does the same.** Probed with `relativeScriptInputs(…, requiredSources=true)` for static, side-effect, dynamic, `require` and re-export forms: `virtual:`, `https:`, `data:`, `node:`, `bun:`, `npm:`, `jsr:`, `cloudflare:`, `workspace:`, `file:`, `macro:` are all accepted, a bare package that does not exist too; only a missing relative module refuses. The command walk requires only relative names (`commandSourceImports`), everything else is followed when it is a workspace package and dropped otherwise. An earlier note that TypeScript refuses an unknown scheme was wrong; the shared case now expects a plan.
- **The walk declines more than TypeScript** for an unresolved bare package and for a workspace export whose file is absent. That is a decline, never a wrong plan.
- **Scripts.** `Walker::entries` takes every module a command names, TypeScript takes only `📜️script.ts` behind `repo`, `bun` or `node` (`bindBuildCommandV1`), and `entries` drops a script that does not exist where TypeScript refuses the owner. The declared plan binds commands itself (`Bound` in `selected_source.rs`); the sealed generation still uses `entries`.

## `7c-owner-runs.patch` (after `7b`)

No second run route. Under "only where a test holds the task definition equal", a `7b` plan can run nothing that the existing direct route (`selected_source::execution`) does not already run: a crate target has no equality test (and its leaves are cached), and a generated dependency is a generator task without one. A second planner for runs would serve no target.

What `7c` does to the existing route:

- **Equality.** `declared-run.test.ts` runs TypeScript's own inference (`inferReadOnlyBuildProjectSourcesV1`) over the shared workspace and holds `execution`, `cache`, `continuous`, `inputs`, `configurations`, `defaultConfiguration`, `metadata`, `outputs`, `parallelism` and the dependency edges; the Rust test holds `execution()` to the same file. One difference is by design: TypeScript wraps a command whose sources reach the process context in `owner-command`; the direct run issues that process envelope itself (`direct_envelope`).
- **Recheck.** `execution()` returns what it read (`Held`); `direct()` checks it again after the grant and lane wait, right before the first task, and starts nothing if anything changed (`directRun.superseded`, exit 1).
- **Not covered by this test:** dependencies TypeScript adds for imported generated files (the guard is turn 17's `direct_answer`), and Cargo owners.

## 7d: cached execution of crate targets (23 Dec): no kind is served

`7d-crate-definitions.patch` (after `7c`) is the equality test only. There is no 7d route: every kind of crate target fails one of the two conditions, so crate targets keep stepping aside as in `7c` (`sidecar`).

| Kind of target on a Cargo package | Why it declines |
| --- | --- |
| `build`, `check`, `test` leaves; declared targets whose command reaches the Cargo test driver or a native build driver | TypeScript wraps them into `native owner-command` (`nativeOwnerCommand`, `ownerArguments`). The engine's `closure()` (`direct_engine.rs`, rules of `5-run`) refuses both, on the sealed route too: the Rust engine creates no entry that a second route could hit, and `5a`/`6`/`6b` used as they are would refuse the live one. |
| targets reaching the process context | wrapped into `owner-command` (`ownerArguments`), refused the same way |
| declared targets reaching neither driver | the definition is plain, but the inputs are `nativeSources` and `^nativeSources`. In the sealed graph these are closure tokens from the whole source-set preparation (turn 17, `source-set`, never compiled), which the live declarations path does not run. The file list, and therefore the key, is not shown equal. |

How many declared `build`, `check`, `test` targets of Cargo packages are of which kind (static import walk of the live tree, an estimate, not an inference): 558 reach a native driver, 8 the process context, 28 have another command, 1 reaches neither.

What the test holds: `declared-crate.json` (three made-up crates) has the definitions of six targets as TypeScript's `projectWithDefaults` infers them inside a made-up workspace, with the sandbox root written as `{root}`; `declared-crate.test.ts` passes (1 test, 30 checks). Its Rust twin in `selected_source.rs` compares `project_document` with stage against the same values. It parses with rustfmt and was never compiled or run.

For a route, both would be needed: the engine running a native owner command (a change of the `5-run` refusal rule), and the source-set preparation in the live path with a shared case whose key equals the sealed one.

Seen while writing the cases, not followed up: TypeScript puts the absolute workspace path into `command` and `nativeOwnerCommand.arguments` of a crate leaf. The action key hashes `execution`, so unless the sealed form makes it relative, the key of the same leaf differs between checkouts.

Second proof on real targets (not run; needs the parity turn after turn 17): write the TypeScript and native graph documents of the tree, then `python3 -I ../graph-without-nx/compare-producers.py typescript.json native.json report.json`, and read the rows `targets.build.*`, `targets.check.*`, `targets.test.*` of projects with a `Cargo.toml`. It compares definitions and input rows, not keys.
