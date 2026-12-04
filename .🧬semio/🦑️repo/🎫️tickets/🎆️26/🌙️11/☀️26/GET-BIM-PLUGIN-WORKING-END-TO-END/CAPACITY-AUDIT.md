# Capacity and Native Scheduler Audit

## Observed Capacity

On 2026-12-02, `repo capacity status` reported 5,173 MB available, a 2,048 MB floor and −1,048 MB spare after reservations. Graph planning held 2,340 MB and requested growth to 7,224 MB; the existing 768 MB command was waiting. A later leases sample reported −1,158 MB spare. The global scheduler reported idle, so reprioritizing it would not create capacity. Admission backfills only work that cannot delay the queue head. No other job was stopped or altered.

## Supported Progress Paths

- `repo test-file --dry-run <test-file>` reports the suite route without graph loading or running tests. `repo test-file <test-file>` also avoids the project graph but still uses the suite launcher, native caller grant and budget; it cannot bypass an actual capacity shortage. `--remote-only` requires a verified eligible worker result and fails rather than falling back locally. Fleet status showed four healthy workers, eleven working and no idle workers; remote availability was not established.
- Read-only inspection via `repo tools exec --light bun -- -e ...` completed while larger tool calls queued. This can examine bounded source and existing results, but does not constitute a test.
- Keep an already running authorized test and its existing execution handle; starting duplicate jobs adds queue and memory pressure. A completed or attached handle is evidence only for the precise revision and result it ran. No reusable handle was independently established in this audit.

## Exact Native Scheduler Target

The scheduler source is `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🦀️.rs`. Its standalone manifest is `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️rust/Cargo.toml`; package and binary are both `semio-build-scheduler`. Its Rust unit tests include `tests::bounds_front_end_threads`, `tests::compiler_workers_fit_their_admission`, and `tests::bounds_front_end_threads_in_argument_files`.

A narrowly filtered `repo cargo --store=shared --configuration=prototype -- test --manifest-path <manifest> --bin semio-build-scheduler tests::bounds_front_end_threads -- --exact` is a candidate once admitted. It is not equivalent to the BIM browser workflow, and its capacity demand and execution were not measured here. The language-agnostic corpus and independent Python oracle are exercised by `🎟️admission/🧪️tests/🧵️frontend-threads/🟦️.ts`, which compiles or uses `SEMIO_TEST_SCHEDULER`; use `repo test-file --dry-run` to inspect its actual route before running. A prebuilt scheduler is valid only if provenance confirms the current source; do not assume one is fresh.
