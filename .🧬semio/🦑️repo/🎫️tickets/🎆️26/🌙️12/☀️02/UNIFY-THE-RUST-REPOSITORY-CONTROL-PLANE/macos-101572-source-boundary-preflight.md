# macOS 101572 Source Boundary Preflight

The production `live-unique-workspace-release.log` stopped before compiler execution at package `semio-framework-repo-cache-store`, target `semio_framework_repo_cache_store`, library: 23 of 32 source files, 271,088 of 262,144 source bytes, exceeding the byte limit by 8,944. Its frozen source receipt digest is `101572518e9b1998975f6b4b003e6150568e1d36e5ca8ec1346f85526e153fd9`, root `.cache/s/101572518e9b`. The release had reached source-admission unit 128/375; later units were not admitted, so this refusal is not evidence that the rest passed. The log does not report this unit’s active-line count. Store refactoring is owned separately.

## Provisional one-pass scan

To expose the next likely boundaries without a compiler or Cargo link, the maintained `audit-native-source-envelope.mjs` analyzed the frozen source once with `macos aarch64 --project-ui`, the rebased **c1cb Linux** unit graph and c1cb generated-output map, inferred cfg and each proxy unit’s recorded features/release profile. No strict flag was set. It returned 375 first-party rows, no errors or missing generated names, and exactly one excess, Store. The Store proxy measures 25 files and 272,135 bytes, differing from the production 23 files and 271,088 bytes. This difference proves the proxy is not the actual macOS closure. Rows below are screening results, not release admission or exact predictions. Units present only in the actual macOS graph can be absent, differing features and cfg can select different modules, and 15 generated inputs were borrowed from c1cb rather than produced by 101572. UI inputs were projected by the source cut’s producer. The attempt to obtain the exact locked macOS graph with `repo tools exec --light cargo -- -Z unstable-options build --unit-graph --locked --offline --release --target aarch64-apple-darwin -p semio-framework-repo-cli --bin repo --manifest-path <cut>/Cargo.toml` entered the shared capacity queue; it was cancelled without starting a compile. A `rustc --print cfg` query likewise queued and was cancelled. No shared Cargo link or build was started.

| Package / target and kind | Files / limit | Bytes / limit | Active lines / limit | Byte headroom |
| --- | ---: | ---: | ---: | ---: |
| `semio-framework-dsl-record-model` / `semio_framework_dsl_record_model`, library | 26 / 32 | 262,017 / 262,144 | 2,363 / 4,000 | 127 |
| `semio-framework-dsl-record-emission` / `semio_framework_dsl_record_emission`, library | 8 / 32 | 261,923 / 262,144 | 1,723 / 4,000 | 221 |
| `semio-framework-repo-mcp` / `build-script-build`, build script | 3 / 32 | 260,802 / 262,144 | 68 / 4,000 | 1,342 |
| `semio-framework-pack-json` / `semio_framework_pack_json`, library | 17 / 32 | 259,043 / 262,144 | 3,274 / 4,000 | 3,101 |
| `semio-framework-repo-library-build-unit-planner` / `semio_framework_repo_library_build_unit_planner`, library | 28 / 32 | 258,142 / 262,144 | 3,390 / 4,000 | 4,002 |
| `semio-framework-value-native-decoding` / `semio_framework_value_native_decoding`, library | 19 / 32 | 258,083 / 262,144 | 1,547 / 4,000 | 4,061 |
| `semio-framework-repo-dashboard-fleet` / `semio_framework_repo_dashboard_fleet`, library | 20 / 32 | 257,181 / 262,144 | 2,122 / 4,000 | 4,963 |
| `semio-framework-repo-cli` / `semio_framework_repo_cli`, library | 189 / 192 | 2,828,300 / 3,145,728 | 17,921 / 18,500 | 317,428 |

Repeated proxy units with identical observations are collapsed in this table. The CLI has three files and 579 active lines of proxy headroom, with twelve c1cb generated inputs included; exact source-cut generated output could change those figures. Other checks remain required even where a proxy row is far from its limits.

## Native and cross-target distinction

For a real macOS preflight, resolve the exact frozen cut’s locked offline release graph for `aarch64-apple-darwin`; use the compiler’s actual per-unit cfg, profile, edition, feature set and selected targets. Audit the physical no-follow source closures and projected UI inputs; generated source must come from the matching build-script executions and be included under its producer’s real `OUT_DIR`, then pass strict audit and normal source-seal qualification. The preliminary pre-build pass can report missing generated inputs but cannot assert the final envelope.

The earlier c1cb cross-target work (`c1cb-cross-source-envelope.md`) derived separate `x86_64-pc-windows-msvc` and `aarch64-unknown-linux-musl` graphs. Host libraries, procedural macros and build scripts run under `aarch64-apple-darwin` cfg; target units use their respective target cfg and feature/profile selections. A graph solved for Linux or Windows does not establish the macOS graph, even when it shares many packages. The c1cb audit used the actual c1cb macOS release-generated files for cross preflight; it explicitly did not prove cross-target build-script equivalence or compilation. A cross-target source pass is therefore neither a macOS source pass nor a Windows/Linux compiler or runtime test.

The proxy graph and JSON output are temporary generated files; only this report is durable. Re-run the exact graph and strict audit on the final source cut after the Store change, using that cut’s output map; changes to the live checkout do not alter 101572.
