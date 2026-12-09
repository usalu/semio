# Components Port Stages 1 and 6

Status: complete for the pure parts. Oracle exit 0; all three crates pass: D 23 tests, S 6 tests, E 11 tests (each run on its own via `repo cargo`, exit 0). Nothing faked.

## Ported (pure parts only)

Crate E `semio-plugin-describe-emitter` (`...🔌️plugin/🖨️describe/🛠️emitter`): closed emitter selection, pin, request, binding, cargo arguments, freshness of the compiler receipt (`stale_inputs`), prerequisite rebuild, release handoff, sealed files. Ports: `EmitterPorts`, `FileDigests`, `CargoProjection`, `FileReader`, `ReleaseAuthority`.

Crate S `semio-plugin-describe-stage` (`...🖨️describe/🧩️component-stage`): `describe_arguments`, profile, cargo invocation, canonical descriptor diff, `settle_descriptor`, profile independence sample.

Crate D `semio-plugin-build-driver-stages` (`...🏗️build/🧩️driver-stages`):
- contract: invocation arguments, closed facet, stage graph, `run_component_describe` over `DescribePorts` with progress and cancellation.
- pass plan: discovery over `SourceTree` (disk and memory), recorded ICU collation (`🧬️schema/🔣️collation.json`), lean policy read from the profile schema, primary groups, native build plan admission (Rust port of the TS Draft-07 subset with identical messages, patterns via `semio-framework-schema-validator::PatternMatcher`).
- plan: snapshot plan projection, independent singleton selections, lock scope, describe plan, closure start/plan source/run, iterate original, summaries, retained build authority, completion enablement.
- trait boundary for stage 2: `ComponentPass` (`run(pass, progress, cancelled)`) and `run_plan`.

Not ported (later stages, no fake versions): cargo component pass execution, wasm-opt, jco.

TS refactor (behaviour kept): new leaf `📸️plan/🧭️closure/🟦️.ts` holds the extracted pure functions; `🧩️driver-stages/🟦️.ts` and `📦️materialization/🟦️.ts` call them; four source-shape assertions in `🧪️tests/🟦️.ts` updated. No TS module deleted (all still have callers). Native front not wired: the build drivers still run as TS and Rust describe output does not yet fully replace it.

## Vectors and oracle

Oracle: `components-port-stage-1-6-oracle.ts` (run `repo tools exec bun -- run <file>`, `--check` compares). Fixtures: emitter, stage, driver (about 190 KB), real-plugin (about 244 KB, 105 manifests, equality with the live repo asserted), collation table. Oracle run exit 0.

Hand-derived (no TS oracle): release job state machine, cargo-lock staleness projection, `components_describe_plan` (unit test only), native-build job-id and stage-dependency refusals.

## Test results

- `repo cargo --store=shared --configuration=prototype -- test -p semio-plugin-build-driver-stages`: exit 0, 23 passed (compiled first time after the admission schema path was fixed to 9 `../`).
- `... -p semio-plugin-describe-stage`: exit 0, 6 passed (one earlier failure was a vector-count threshold of 150 in my test; the fixture has 147, threshold now 140).
- `... -p semio-plugin-describe-emitter`: exit 0, 11 passed (earlier failure: test expected an `ok` wrapper the vector lacks; the test also wrote `rel/x.rs` into the package dir, now only absolute paths are written and the stray dir was removed).
- Earlier attempts exited 75 (volume under 8 GiB) and 143 (capacity kill); `repo cache gc --reclaim=5GiB` was cancelled by the host (exit 144) but space recovered on its own.
- Oracle: `repo tools exec bun -- run components-port-stage-1-6-oracle.ts` exit 0 (generate); `--check` exit 0, every fixture reported `same` (emitter, stage, driver, driver-real, collation), so the stored vectors equal what the TS produces now.

## Files

Created: crates E, S, D (all `🦀️.rs` modules, `Cargo.toml`, `📋️project.json`, tests, fixtures listed above), collation.json, closure leaf TS, oracle, this report.
Changed: `🧰️framework/Cargo.toml` (3 members), `📋️build-owners.json` (3 owners), driver-stages `🟦️.ts`, `📦️materialization/🟦️.ts`, `🧪️tests/🟦️.ts`.
Deleted: none (scratch `rel/` dir removed).

## Left for stages 2-5 and 7

Stage 2: implement `ComponentPass` over cargo, wasm-opt, jco (plus `DescribePorts`); stages 3-5: executing the stage graph, emitter handoff IO, snapshot capture and lock reconciliation; stage 7: wiring the native front and deleting the TS once no caller remains.
