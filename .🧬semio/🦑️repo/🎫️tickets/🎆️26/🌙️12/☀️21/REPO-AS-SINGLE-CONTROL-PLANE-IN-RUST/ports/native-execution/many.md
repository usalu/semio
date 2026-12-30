# Slice 6: native `run-many`, `affected`, `exec`

## What exists (turn 5 + slices 2 to 5)

- `run <project>:<target>`: `current_plan::request` admits it, `answer` reads the sealed frames of one task, `direct_engine::serve` runs the closure (one grant, lane, envelope, custody, run record).
- Native planners in the task model: `dry_run_document` for `run-many` and `affected`, `exec_plan` for the owner selection of `exec`.
- `run-many` and `affected`: only dry runs are native (pinned inputs). Executing goes to TypeScript.
- `exec` is a task form, not a plain process start: TypeScript plans one uncached `<project>:repo-exec:<mode>` task per selected project, ordered by project dependencies, and sends it through the same scheduler. It therefore goes through `direct_engine` too.

## What this slice adds

- `Plan::parse_current_many`: admits an executing `run-many` / `affected` with the execution flags of single `run`.
- A selection read: the whole sealed graph (`projection::current::read`), then the existing `dry_run_document`, then the same execution document as the single task. The task rows are built by one shared function.
- `exec`: the project order of `buildProjectOrderV1` in Rust and the `repo-exec` view definitions, planned by the same planner.
- `affected`: changed files from `--files`, `--all`, or the bounded Git observation that dry runs use already.
- Texts in English and German for every new refusal and for an empty affected selection.

## Order of checks (all before the first task starts)

1. Arguments are admitted (else TypeScript answers).
2. Run record, cancellation, direct capacity, language, selected build mode.
3. Sealed generation read; a stale generation is declined, never run.
4. Changed files (affected); any Git doubt declines.
5. Selection and closure. Empty affected: print the line, exit 0. Empty `run-many` / `exec`: decline, TypeScript reports its error.
6. `direct_engine`: refusals of the closure, sealed inputs from the same generation, remote cache, runtime, issuer.
7. Grant (sized by the heaviest selected target), lane, envelope, custody, run.

## Stays with TypeScript

- Watch, report files, graph output, deferred targets (`dev`, `serve`, ...), deferred argument flags.
- Forwarded arguments that a dependency also receives, orchestration tasks, Rust unit tasks, native-owner commands, owner arguments, non-text environment values.
- Stale or incomplete sealed generation, unreadable Git state, nested callers the envelope does not describe.

## Decisions taken in the code

- One rule for all four commands: the sealed route executes only when the tool is `semio`, named (`--tool=semio`, `SEMIO_BUILD_TOOL`) or by default. The registry's default is `nx` today, so an unnamed `run-many`, `affected`, `exec` and a cached `run` still go to Nx; only `run` of an uncached literal script starts natively under every tool, from its declarations. Making `semio` the default is one change in the registry of build backends and a decision of its own: it also moves these commands from the Nx cache to the semio store.
- The selection read rejects a stale generation and, like the single-task read, a natively produced head (`OutputScope::Selection`).
- The forwarded arguments of `affected` are the ones of the request; the selection namespace holds no configuration for these three commands, as in TypeScript.
- Sealed inputs are read once per cacheable task, all within one deadline; a large cacheable selection can decline with "inputs" before anything starts.
