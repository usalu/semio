# Cargo launcher map: TypeScript exports, consumers, Rust targets

Author: Launcher-capture agent. Spec for the later migration agent that deletes the TS launcher.
Consumer counts come from a grep of every importer under `🧰️framework` (`prod` = non-test files, `test` = files under `🧪️tests`). Paths are shortened to the nearest directories. "Rust" columns name the native target: `capture` = `🛤️native/📸️capture`, `graph` = `📸️capture/🕸️graph`, `receipts` = `🛤️native/🧾️receipts`, `session` = `🏗️build/⌨️command/🦀️cargo/🛤️session`.

Status legend: DONE (ported, vector-tested), PART (ported with a documented approximation), LANES (owned by the Launcher-lanes agent), OPEN (not ported).

## Shared contracts (schema-first)

| Contract | File | Notes |
| --- | --- | --- |
| Capture result `semio.cargo.capture/v1` | `🛤️native/🧬️schema/capture.json` (`Result`, `Graph`, `Observation`, `Exit`, `Diagnostics`, `Profile`, `Messages`, ...) | built by `cargo-capture-schema-build.py` from the TS schemas; the TS graph schema is copied verbatim |
| Provenance receipt `semio.cargo.provenance-receipt/v1` | `🛤️native/🧬️schema/receipt.json` | TS receipt definitions hoisted, plus transport `Request`/`Reply`/`Provisional`, `Environment`, `Limits`, `Messages` |
| Policy subsets embedded in the crate | `capture-policy.json`, `receipt-policy.json` | crate source gate 262144 bytes; tests prove subset equals the full schema |

Regenerate: `python3 -I cargo-capture-schema-build.py <repo-root>` (ticket folder).

## `🚪️launcher/🟦️.ts`

| TS export | Prod/test consumers | Rust target | Status |
| --- | --- | --- | --- |
| `launchRepositoryCargoV1` | 9 / 8 (admission, inventory, runtime command, test-file run) | native `repo cargo` run (`⌨️command/🦀️cargo/🦀️.rs::run`) | PART: runs through the native admission; no TS-only knobs |
| `RepositoryCargoCaptureContextV1`, `RepositoryCargoCapturePolicyV1`, `readRepositoryCargoCapturePolicyV1` | 2 / 1 | `capture::definition("CapturePolicy")` + `--capture` | DONE (policy is data in `capture.json`) |
| `RepositoryCargoGeneratedCapturePolicyV1`, `readRepositoryCargoGeneratedCapturePolicyV1` | 2 / 2 | `capture.json#/definitions/GeneratedCapturePolicy` | LANES (generated sources) |
| `RepositoryCargoProvenanceV1` | type | `receipts::Provenance` | DONE |
| `repositoryCargoPlanningPortV1` | 3 / 4 | `graph::Port` trait; machine impl `session::Machine` | DONE (see session notes) |
| `repositoryCargoSourceMemoV1` | 6 / 6 | `graph::foreign_source_inventory` per package inside `plan` | PART: no cross-run memo; the source inventory is recomputed per launch |
| `commandWriteBytesV1` | 1 / 2 | none: `std::io::Write` | DONE (not needed) |
| `RepositoryCargoIsolatedStoreV1`, `withRepositoryCargoIsolatedStoreV1` | 2 / 2 | `⌨️command/🦀️cargo/🦀️.rs::Scratch` | DONE (peer) |
| `RepositoryCargoAgentLaneV1`, `withRepositoryCargoLaneV1`, `withRepositoryComponentLaneV1`, `cargoPreparationViewV1`, `componentHeadroomClassesV1`, `cargoHeadroomClassesV1` | 1-3 / 1-3 | `lanes::acquire_pooled_lane` | DONE (lanes agent) |
| `cargoLaneGrowthDecisionV1`, `retryCargoLaneGrowthV1`, `requireCargoLaneGrowthV1` | 1 / 1 each | `broker::growth` | DONE (growth agent) |
| `captureCargoWardenCancelV1`, `runCargoWardenAttemptV1` | 1 / 1 each | warden handled by admission | OPEN: re-check when the TS launcher is deleted |

## Siblings

| TS module / export | Consumers (prod/test) | Rust target | Status |
| --- | --- | --- | --- |
| `🧾️observation`: `createCargoInvocationObservationV1`, `publishCargoInvocationObservationV1` | 2 / 1 (attestation, observation) | `capture::Observer` (`line`, `finish`, `diagnostics`) | DONE: same limits, same invalid rules (`ObservationLimits`), collects diagnostics |
| `observeCargoInvocationV1`, `attestCargoInvocationV1`, `cargoAttestingCommandV1` (attestation) | 3 / 0, 3 / 0, 3 / 1 | `capture::attesting_command`, `Observer` | DONE: format appended once before `--`, human formats refused with `needsJson` |
| `📮️transport`: `cargoReceiptRequestV1`, `cargoReceiptLaunchV1`, `readCargoReceiptReplyV1`, `writeCargoReceiptReplyV1`, `discardCargoReceiptReplyV1`, `publishProvisionalCargoReceiptV1` | 2-3 / 1-2 | `receipts::request`, `launch`, `read_reply`, `write_reply`, `discard_reply`, `publish_provisional` | DONE as pure functions. The native ingress refuses `SEMIO_SCRIPT_PROCESS_INVOCATION`, so the hand-off is not reachable from `repo cargo` today; wire `launch` into the ingress when that env is admitted |
| `writeCompletedCargoInvocationProvenanceV1` (`native-build`) | 7 / 5 | `receipts::observe` + `receipts::write` | PART: dep-info candidates, base-directory heuristic, input digests, artifact digests, invocation inputs are ported; build-script resource witnesses, compiler (proc-macro) resources and staged artifacts are NOT observed (fields exist, always empty) |
| `encodeCargoProvenanceV1`, `decodeCargoProvenanceV1` | 2 / 4, 13 / 13 | `receipts::encode`, `receipts::decode` | DONE: byte-identical to the TS stream encoder (vector) |
| `cargoProvenanceMerkleRootV1`, `cargoProvenanceRowsDigestV1`, `cargoProvenancePathV1`, `cargoUnitLeafV1`, `cargoInvocationLeafV1`, `cargoDepInfoSourcesV1`, `cargoDepInfoChecksumsV1` | native-build | `receipts::merkle_root`, `rows_digest`, `provenance_path`, `unit_leaf`, `invocation_leaf`, `dep_info_sources`, `dep_info_checksums` | DONE (vectors) |
| `cargoBuildRunLeafV1`, `cargoCompilerDepInfoV1`, `cargoUnitIdentityV1`, `cargoLiveRecordSourcesV1` | native-build | none | OPEN (follow the build-script / compiler resource witnesses) |
| `🪪️request`, `📥️request`: `readRepositoryCargoLaunchV1`, `admitRepositoryCargoLaunchV1`, `REPOSITORY_CARGO_LAUNCH_POLICY_V1` | 11 / 7 | `semio_framework_repo_cargo_request::read_request` (existing) | DONE (existing ingress) |
| `🪪️request/🔍️inspection`: `isolatedCargoInspectionV1`, `isolatedCargoInspectionArgumentsV1` | 2 / 0, 1 / 1 | none | OPEN (inspection is a separate verb) |
| `🧵️session`: `openRepositoryCargoSessionV1`, `RepositoryCargoSessionV1` | 1 / 0 | `session::Launch` + `Session` trait | DONE (see below) |
| `🏷️history-profile`: `repositoryCargoHistoryProfileV1` | 2 / 1 | `semio_framework_repo_cargo_native::profile_of` (existing) | DONE (peer) |
| `⏳️capacity-refusal`: `CARGO_CAPACITY_REFUSAL_POLICY_V1`, `createCargoCapacityObserverV1`, `settleCargoCapacityV1` | 1-2 / 1 | `capture::CapacityObserver` (`line`, `settle`), policy `CapacityRefusal` | PART: ported and tested; not fed from the live path because the observer needs the child's stderr, which the native tee owns |
| `📈️overhead`: `createCargoOverheadSamplerV1` | 3 / 1 | `⏱️ledger` phases | DONE (peer) |
| `🍎️sdk-environment`: `normalizeCargoLaunchEnvironmentV1`, `defaultSdkRealPathV1` | 4 / 1, 1 / 0 | none | LANES (image shards / SDK) |

## Compilation graph (`native-build/🕸️units`)

| TS export | Prod/test consumers | Rust target | Status |
| --- | --- | --- | --- |
| `readCargoCompilationGraphV1` | 3 / 14 | `graph::read_graph` | DONE: equals the TS reader on three real unit graphs (test, check -p b, build --workspace); validated against `capture.json#/definitions/Graph` |
| `cargoCompilationUnitKindV1` | in graph | `graph::unit_kind` | DONE |
| `captureCargoCompilationGraphV1` | 12 / 10 | `graph::plan` | DONE with a `Port` stub vector; live path below |
| `captureCargoCompilationPlanV1`, `cargoPlanKeyV1`, `cargoPlanMemoV1` | 2-3 / 1-3 | none | OPEN: no plan memo; every launch plans fresh |
| `projectCargoCompilerPlanningArgumentsV1` | 1 / 1 | `graph::project_planning_arguments` | DONE |
| `cargoEffectiveRustFlagsV1`, `cargoPackageCompileEnvironmentV1` | 2 / 1 | `graph::effective_rust_flags`, `package_compile_environment`, `cfg_matches` | DONE |
| `foreignSourceInventoryV1` | 1 / 1 | `graph::foreign_source_inventory` | DONE |
| `actualCargoCompilerPlanningPortV1`, `cargoPlanningOutputBytesV1` | 13 / 12, 9 / 5 | `session::Machine` (Cargo and rustc children cloned from the prepared child) | PART |
| `ensure Cargo.lock` (`🔒️lock`, `registerCargoLockEnsurerV1`) | n/a | `graph::Port::lock(force)` hook, default `Ok(true)` | LANES |

## Session hook for the Launcher-lanes agent

* Capture requested: `repo cargo --capture <path> ... -- <cargo command>` (or `--capture=<path>`). `session::take_capture` strips the option before ingress (the ingress schema refuses unknown options) and remembers the path; `Launch::arguments(&mut words)` adds `--message-format=json-render-diagnostics` once (a user supplied `json`/`json-render-diagnostics` is kept; human formats are refused with `needsJson`), and refuses non-compiling commands with `captureUnsupported`. `repo cargo test|lint` refuses `--capture`.
* `Session::attach(child, jobs, memory)` is the single hook: with a capture it swaps the child's stdout for a pipe read by a reader thread feeding `capture::Observer` (compiler-artifact, build-script-executed, build-finished); JSON lines are echoed only when the user asked for JSON, other lines (program output) are always echoed. It also snapshots the prepared Cargo child (`Template`: program, cwd, explicitly set or removed variables) so planning runs in the same toolchain, store and lane.
* `session::finish_with(code)` (the old `finish()` keeps working) plans after the child ended, writes `<path>` (`semio.cargo.capture/v1`) and `<path>.receipt.json` (`semio.cargo.provenance-receipt/v1`), prints `captureWritten` in English and German.
* Extension points for lanes: `graph::Port::lock(force)` (settle Cargo.lock before locked planning, `force` after a stale failure; `Ok(false)` = no lock to settle), `graph::Port::source_inputs(manifest)` (foreign source inventory; the seeded lane / image shard agent may replace it by memoized inventories), and `receipts::UnitRow.artifacts[].staged_path/staged_sha256` for staged artifacts of image shards. Generated sources: `capture.json#/definitions/GeneratedCapturePolicy` is the schema; `receipts::observe` takes the units from the observer, so generated-source evidence belongs in `buildScripts` rows, which are copied verbatim.

## Verification

* `cargo test -p semio-framework-repo-cargo-native --lib -- capture receipts` (14+ tests): policy subsets equal full schemas, TS graph vectors, planned graph validity, result schema, TS receipt vectors (decode, byte-identical re-encode, leaves, Merkle, rows digest, paths, dep-info), observer, capacity settlement, attesting command, locale order.
* Oracles (re-run to refresh the vectors): `node --experimental-transform-types launcher-capture-receipt-oracle.ts`, `launcher-capture-graph-oracle.ts` (ticket folder).
* Live: `repo cargo --capture <file> --store=shared --configuration=prototype -- check -p <crate>`; the produced receipt decodes with the TS decoder and re-encodes byte-identically.
