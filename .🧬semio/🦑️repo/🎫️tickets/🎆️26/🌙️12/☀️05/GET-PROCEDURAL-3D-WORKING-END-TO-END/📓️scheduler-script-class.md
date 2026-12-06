# Scheduler: script class and closure-scaled cargo reservations

## Root cause

- `runScheduledInvocationV1` (`🏗️build/🧭️invocation/🗓️schedule/🟦️.ts`) built every job with `class: scheduledInvocationClassV1(args)` (always `compile` except interactive capacity services) and `estimateClass: "phase:compile"`. The reservation (`reserveMegabytes`, 9651) is the learned `phase:compile` peak x 1.25, so every job of every kind shared one learned, workspace-maximum number.
- `repo run <project>:<target>` (`🧭️invocation/🏃️run/🟦️.ts`) never looked at what the planned tasks execute. Every target is `executor: repo:script` with `options.command` (`repo ./📜️script.ts <sub>`), so the executor name carries no signal; the command line does.
- `repo cargo ...` (`🌡️host-capacity/🟦️.ts`, `schedule()`) passed an estimate only for the light cargo inspection path; a normal `check -p one-crate` fell through to `phase:compile`.
- The Rust side (`⌨️command/🏃️run/schedule.rs`) only schedules `capacity run` with explicit or `phase:compile` memory; it never classifies `repo run` or `repo cargo`, and the Rust tick/store pass `class` through without switching on it (only `plan` and `service` are special). No Rust twin of the classifier exists, so none was added.

## Change

- New `🧭️invocation/🗓️schedule/🏷️work-class/🟦️.ts` with schema `🧬️schema/🔣️.json` (policy constants and vector schemas):
  - `workKindOfTasksV1(graph, tasks)`: a planned closure is `script` only when every task, dependencies included, is a no-op or a command whose every chained segment is `repo <x>script.(ts|mjs|js) <subcommand>` with the subcommand authored as compiler-free (`journeys`, `journeys-*`) and no word that is a compiler program (`cargo`, `rustc`, `tsc`, ...). Unknown tasks, unreadable graphs, other subcommands: `compile` (conservative).
  - `scriptScheduledEstimateV1`: class `phase:script`, floor 2048 MB, learned from scripts only (so browser journeys book roughly 2 GB, not 9651).
  - `cargoEstimateClassV1` / `cargoScheduledEstimateV1`: buckets by package closure size (1, 4, 16, 64 -> `phase:cargo:le<N>`). A bucket books its own measured peak x 1.25; until it has measured data it books the flat `phase:compile` reservation (never an unmeasured guess, so no new hard-limit kills) and teaches its own class. Whole-workspace or unresolved selections stay flat.
- `🗓️schedule/🟦️.ts`: `cargoReachV1` extracted from `cargoFingerprintV1` (shared closure), `cargoClosureSizeV1`, `scheduledCargoEstimateV1`, new `class` option on `runScheduledInvocationV1`.
- `🏃️run/🟦️.ts`: `plannedWorkV1` classifies the plan from the handoff slice graph and passes `class:"script"` plus the script estimate for every scheduled attempt.
- `🌡️host-capacity/🟦️.ts`: the non-inspection cargo path now passes the closure-scaled estimate.
- Schemas: `JobClass` and the finished-job class enum gain `script`; the learned-estimate schema's estimate class is a pattern covering `phase:script` and `phase:cargo:le<N>`.

## Tests

`🧭️invocation/🗓️schedule/🧪️tests/🏷️work-class/`: neutral `🔣️.json` vectors (16 class cases, 9 bucket cases, 10 cargo closure cases), independent Python oracle `🐍️.py` (shlex plus breadth-first walk) compared with the TypeScript results, schema validation with Ajv, and a learning test with a real file store (script floor, flat fallback, bucket teaches and then reserves less).

Limits: script-only subcommands are an authored allowlist (`scriptOnlySubcommands`); other `repo ./script.ts <sub>` targets stay compile until listed. Jobs already queued keep their stored 9651 reservation; they are not touched.
