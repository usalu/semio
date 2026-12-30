# 🏁️ Native execution of `run`, `run-many`, `affected` and `exec`

State: design, 22 Dec. Nothing here is compiled. `B` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`, `E` = `B/🔧️tools/🐙️semio`.

## What is already Rust, and what is missing

| Step of a run | TypeScript | Rust today |
| --- | --- | --- |
| Arguments, selection, affected projects | `B/🧭️selection` | `B/🧭️selection/🏃️run-many`, `B/🧮️task-model/🗓️dry-run/🎯️affected` |
| Closure of a request over a graph | `B/🧮️task-model/🟦️.ts` | `B/🧮️task-model/🗓️dry-run/🏗️execution` |
| Plan from a sealed generation | graph service | `projection::current::read_task_plan` (one task) |
| Plan from live declarations | - | `selected_source::execution` (one uncached closure) |
| Declared inputs expanded | `buildTaskInputsV1` | `B/🧮️task-model/📥️declared-inputs` |
| Files chosen by the inputs, key | `E/🏁️scheduler`, `E/🟦️.ts` | `E/📥️cache-inputs/🔍️selection`, `E/🔑️action-key`, both only as workers of a TypeScript parent |
| Cache decision | `buildCacheDecisionV1` | **missing** |
| Store: lookup, flight lock, capture, publish, restore, log | `E/🗄️store`, `E/📜️log` | **missing** |
| Start of a task body | `E/🚀️exec` | one literal script command, `current_plan::step` |
| Parallel run, continuous tasks, bail, cancellation, output | `E/🏁️scheduler`, `E/📺️output` | sequential loop, `current_plan::execute` |
| Capacity grant, serial lane, run record, envelope | `B/🧭️invocation` | `direct_grant`, `direct_lane`, `Run`, `direct_envelope` |

So the work is an engine that joins existing parts, not a rewrite of the planner.

## Shape

One new crate, `semio-framework-repo-semio-engine` (`E/📦️packages/🦀️rust`, library `E/🦀️.rs`), with one `🦀️.rs` beside each TypeScript twin. It knows no command line, no graph image and no capacity: it receives a planned closure and ports, as `runPlannedSemioTasksV1` does. It compiles and tests without `repo-cli`, the largest crate here.

`repo-cli` supplies the plan, grant, lane, envelope and run record, and calls the engine in place of its sequential `execute`.

## Rules that decide correctness

1. **One key, one store.** Key bytes, entry, blob, log and lock formats are those of the TypeScript engine, so both routes hit and wait for each other. No second cache.
2. **A key only from complete inputs.** A plan carries whether its input groups are complete. A sealed generation of the TypeScript producer is; a plan from live declarations or from the native producer is not until turn 17 has shown parity (`producer-gap.md`). Without it a task runs, is not looked up and not stored, and the line says why.
3. **Unknown means uncached or declined, never guessed.** Unsupported inputs run uncached, as today. A form the executor does not know declines the whole run before any task starts, so a run never changes route halfway.
4. **Inputs are read again after the task.** A changed digest publishes nothing. The TypeScript engine does not do this today; it is stricter, and changes no key.
5. **Restore is checked, then swapped in.** Every blob is hashed while it is written to a temporary neighbour of the output; only a complete tree replaces the old output, by rename. Modes, links and removed old outputs are part of it. A blob that fails its hash is a miss with a line, not an error.
6. Continuous tasks hold no slot; `parallelism: false` takes all slots; the first failure stops new work only under `--bail`; tasks behind a failure are `skipped`.
7. **The cache never decides the verdict.** A failed capture copy or publish (full disk, detached image) leaves a green task green, says so, and leaves no readable half entry. A declared output that was not produced still fails the task, as today.
8. **Parallel only within the grant.** The number of slots comes from the machine grant the run already holds; the engine asks for no capacity and queues nothing on the machine.
9. **Outcomes have names.** Exit codes come from the `repo-outcome` crate, texts from the schemas in English and German; the outcome law list does not grow. The engine crate uses only `Outcome` and its own `Failure`, so it compiles before and after the new fault contract; slices 5 on use that contract (`FAULTS.fault(code).with(name, value)`) and need `ports/outcome-packages/P0-foundation.patch` first.

## Task bodies

A single literal `repo ./…` command starts this executable directly, as today. Other command texts keep their portable shell, the pinned `bun exec`: that starts Bun for the task body, not for the kernel. Replacing that shell is not part of this work.

## The store on this machine

The store is `semio/actions` inside the products image, `.cache/b/p/m`. Reading it from Rust exists (`observe_settled_repository_products`), writing does not, but the diagnostics partition has the same kind of writer (`custody/report.rs`), so a products writer is a small addition to that crate.

- One custody of the store covers the whole run, as in the TypeScript engine. The flight lock files live in the image, so it must not be detached while a task runs.
- The writer proves that boot recovery settled for this boot, and does not ask for the image sweep stamp the graph route asks for. The stamp only throttles a cleanup that detaches abandoned images (scratch, or without a backing file) and never one with a held lease; the writer holds both image leases for the run and observes the images after taking them. With the stamp the native cache would work only within five minutes of a TypeScript start.
- The image exists here but is not mounted (seen 22 Dec, 23:30). An unmounted or unborn image means "no build cache": tasks run, one line says so in both languages, nothing is created. Attaching a born image natively is not in slice 4: the Rust attach code runs the command only, and the absence proof and admissions before it exist only in TypeScript (`products-writer.md`). It moves to slice 9, which then covers macOS too. Giving birth to an image stays with TypeScript.
- The Rust products writer is macOS and Linux first, as the custody crate is. Windows gets it in slice 9. Until then the line "no build cache" names the reason, on every platform.

## Slices

Every slice is a patch. 1 to 3 add new files only (plus the workspace member) and change no behaviour.

| # | Patch | Useful and testable alone | Touches | Needs |
| --- | --- | --- | --- | --- |
| 1 | `1-cases` | shared cases and the Python oracle, held against the TypeScript engine | new `E/🧪️tests/🦀️native/` | - |
| 2 | `2-engine-cache` | crate: cache decision, outputs, input choice, key, output digest, log, store | new `🦀️.rs` in `E`, workspace member, `Cargo.lock` | 1 |
| 3 | `3-engine-run` | commands, process trees, slots, continuous tasks, bail, cancellation, output styles, run result | new `🦀️.rs` in `E` | 2 |
| 4 | `4-products-writer` | writer of the products partition | custody crate | - |
| 5 | `5-run` | `run X:Y [args]`: cached and uncached tasks, parallel closure, forwarded arguments, all command forms | `current_plan.rs`, `direct_*`, policy texts | 3, 4, turns 5, 6 |
| 6 | `6-many` | `run-many`, `affected`, `exec` | `pinned_inputs.rs`, `script_runtime`, `catalog.json` | 5 |
| 7 | `7-owners` | groundwork: plans of one target without dependencies from live declarations (`owners.md`) | `selected_source.rs`, registry accessor, one call in `current_plan.rs` | 5 |
| 7b | `7b-dependencies` | plans with dependencies from live declarations, then running crate targets and cached tasks from them | `selected_source.rs`, producer accessors | 7, turn 17 |
| 8 | `8-mcp` | progress and cancellation of the four MCP tools, shared CLI and MCP case | MCP build runner tests | 6, turn 10 |
| 9 | `9-windows-store` | products writer on Windows; native attach of a born, unmounted image on macOS | custody crate, attach | 4 |

**What each step reaches** (`census.py`, 4180 authored targets of 668 projects; a target counts by itself, its dependencies are not considered, and the sealed graph adds more):

| With | Targets |
| --- | --- |
| today's direct route | 516 to 709 |
| cached tasks | 1675 |
| forwarded arguments, `^` and object dependencies | 1690 |
| several commands, shell forms | 1808 |
| continuous tasks | 1838 |
| Cargo-owned crates | 4039 |
| orchestration, compiler units | 4076 |

So caching and Cargo-owned crates carry almost everything; slice 7 starts with the crates. A plan from a sealed generation covers them already in slice 5.

**Old route until the last slice:** everything a slice does not know still goes to TypeScript, with its reason. Kept there on purpose: recovery and machine-wide targets, `--tool=nx|bazel`, orchestration and compiler-unit executors, watchers, the remote cache (a configured remote cache declines), image birth. Deleting the TypeScript kernel is not a slice here: it needs turn 17's parity first and gets its own list in `README.md`.

## How equality is proven

1. **Same plan.** The existing vectors (`🗓️dry-run/🧪️tests/🔣️.json`, `direct-run.json`) stay the judge; new rows for forwarded arguments, `run-many`, `affected`, `exec`.
2. **Same key, same outputs.** One language-neutral case list. Each case is a small workspace (files, tasks, environment) with expected decision, chosen files, key, entry, output digest and restored tree. `🐍️.py` computes the expected values from the written rules with the standard library only; TypeScript and Rust are both held against it. No implementation writes expected values.
3. **Interchange.** A store written by TypeScript is read by Rust and the reverse, including a lock held by the other side and a holder that dies while holding, in both directions.
4. **Same course.** Scheduler cases give a task graph with exit codes and state the allowed set of outcomes (status per task, exit code, what never overlaps), not a timing.
5. **Real targets.** Plan and key of real targets from both routes, listed with every difference.

## Output

Task output goes to stdout as today. The engine's status lines (`[semio] executed X (1/3)`) move to stderr: the MCP server turns stderr lines into progress, and nothing parses them from stdout.

## Measuring

Before and after, same machine state, five runs each: process start to first task start, and planning alone, from `SEMIO_REPO_PROFILE=1`. Targets: one uncached script target, one cached target that hits, one closure of several tasks, one `run-many`. A cached hit aims below 1 s.

## Open risks

- No sealed generation exists on this machine, so slices 5 and 6 can be proven on fixtures here, but on real targets only where the declarations suffice or after a seal.
- Turns 5 and 6 are not all live. Slices 5 to 8 are built on a copy that has their patches applied, and must be checked again if those change.
