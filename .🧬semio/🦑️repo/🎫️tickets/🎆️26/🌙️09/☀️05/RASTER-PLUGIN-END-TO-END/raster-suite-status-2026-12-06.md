# Raster suite status 2026-12-06

Result: blocked. No Raster test could run today, because the `repo` front door failed before reaching Cargo. No Raster source was changed.

## Packages selected

Native Rust, as one governed invocation:

`SEMIO_OFFLOAD=never CARGO_BUILD_JOBS=2 RUST_MIN_STACK=67108864 repo cargo --store=shared --configuration=prototype -- test --no-fail-fast -p <crate>...`

The crates are semio-framework-raster, semio-hub-raster, semio-hub-raster-component, semio-hub-raster-editor-app, semio-hub-raster-viewer-app, semio-raster-mutation-bridge, semio-s-artifact-raster-raster, and the test crates -command-tests, -editor-layer-tests, -editor-mounted-tests, -editor-scene-tests, -editor-tests, -editor-wire-tests, -host, -model-tests, -mutations-pixels-tests, -mutations-tests and -tests.

TypeScript: `@semio-tech/raster-js` (`repo run @semio-tech/raster-js:test`). Not attempted, because the same front door is needed.

## Attempts

| Time | Command | Outcome |
| --- | --- | --- |
| 16:35 | `repo cargo ... -- metadata --offline` (lock refresh) | Bun SyntaxError: `memorySafetyActiveV1` not exported by `warden/🪓️memory-safety/🟦️.ts`. Another agent was editing it, and it was fixed minutes later. |
| 16:40 | native test run (log `🗑️generated/native-20261206.log`) | Source snapshot taken (81 s). Refused with `Uncaptured implementation import refused: ../../../🧭️routing/🟦️.ts` imported by `🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts`. |
| 16:41 | lock refresh retried | `Actual single evaluated immutable loader required` (front door start failure, exit 75). |
| 16:43 | native test run retried (`native-20261206-b.log`) | Same loader error. |

The last two failures come from the repo tooling's own sealed front door and its source capture (the live tree had 71 unpromoted changes). Both are outside Raster. Another agent owns repo tooling at the moment, so I did not touch it. I did not fall back to raw `cargo`, because CLAUDE.md requires the `repo` binary.

## Raster Cargo.lock

`repo limits` still reports the lock stale: `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.lock` lacks dev-dependencies of the stdio png, xml and jpg crates (png, semio-framework-async-macros, semio-framework-trace, semio-framework-test-fixtures, semio-framework-value and others). The lock is unchanged at 21355 lines. A backup was kept in the session scratchpad.

Planned fix, once the front door works: `repo cargo --store=shared --configuration=prototype -- metadata --offline --format-version 1 --manifest-path <lock's Cargo.toml>`. It adds only the missing entries and keeps existing versions. Then confirm with `repo limits` on that manifest and check the root `Cargo.lock` and `🧰️framework/Cargo.lock` the same way.

## Not done

Pass/fail counts, the wasm32-wasip2 build check, the hub and framework crates, the TypeScript tests and the ALIGN-RASTER-UI-WITH-THE-SEMIO-WINDOW-MODEL compile check are all still open.
