# Cargo test callers census / Cargo-Test-Aufrufer Zaehlung

Source: `cargo-test-callers-census.mjs` over every `script.ts` importing `testing/cargo`: 232 files, 433 calls (A 97, B 72, C 129, D 26, E 5, F 92, G 9, H 3).

## Call shapes and the new command line

| Shape | Call sites | TS | New command |
|---|---|---|---|
| package-level | 25 | `resolveTestLevel(segments[, minimum]) then runAdmittedCargoTestsV1({manifestPath,packages,cwd,extraArgs:rest}, readCargoTestPolicyV1(env) | admittedCargoTestPolicyV1(manifest,cwd,env), ...)` | `repo cargo test --packages semio-example --manifest-path /work/crate/Cargo.toml --level quick -- --lib` |
| package-raw | 17 | `runAdmittedCargoTestsV1 with extraArgs: args | segments (no level resolution: SEMIO_TEST_LEVEL or fundamental)` | `repo cargo test --packages semio-example --manifest-path /work/crate/Cargo.toml -- --lib name` |
| package-literal | 51 | `runAdmittedCargoTestsV1 with extraArgs: [literal ...] or [literal ..., ...rest]` | `repo cargo test --packages semio-example,semio-example-tests --manifest-path /work/crate/Cargo.toml -- --lib --no-fail-fast --success-output immediate` |
| package-bare | 4 | `runAdmittedCargoTestsV1 without extraArgs` | `repo cargo test --packages semio-example --manifest-path /work/crate/Cargo.toml` |
| package-other-directory | 4 | `runAdmittedCargoTestsV1 with cwd other than the manifest directory (resolve(this.root, ..))` | `repo cargo test --packages semio-example --manifest-path /work/crate/Cargo.toml --cwd /work/other -- --lib` |
| package-deadline | 10 | `runAdmittedCargoTestsV1 with signal and remainingMilliseconds: the script cancels the child with SIGINT and passes the remaining time` | `repo cargo test --packages semio-example --manifest-path /work/crate/Cargo.toml --deadline-ms 600000 -- --lib` |
| workspace-packages | 201 | `runAdmittedCargoPackageTestsV1(packages, cwd, invocation, extraArgs) and runArtifactRustTests / runArtifactRustPackagesTests / runArtifactRustPackageMain: one command per Cargo workspace scope, the manifest of the first package of the scope` | `repo cargo test --packages semio-example,semio-example-tests --manifest-path /work/crate/Cargo.toml --cwd /work --level long -- --lib` |
| workspace-default | 8 | `runAdmittedCargoPackageTestsV1([], cwd, ...): the manifest is <cwd>/Cargo.toml and no package is selected` | `repo cargo test --cwd /work/crate -- --lib` |
| lint | 5 | `runAdmittedCargoLintV1 | runCargoLintV1 with the same request and policy` | `repo cargo lint --packages semio-example --manifest-path /work/crate/Cargo.toml` |

## Classes
- A direct `runAdmittedCargoTestsV1`: 97 sites; extra args are rest after `resolveTestLevel` 25, raw passthrough 17, literal(+rest) about 51, none 4. `cwd` is `this.root` in 93; 10 pass a signal or remaining milliseconds (`--deadline-ms`).
- B `runAdmittedCargoPackageTestsV1`: 72 sites; needs package-to-workspace manifest selection (`cargoPackageSelectionsNearV1`, not ported). The TS helper passes `--manifest-path` of the first package per workspace scope and issues one command per scope.
- C `runArtifactRust*`: 129 sites, all through `caching/artifacts/rust/ts` helper `runArtifactRustPackagesTests` (`resolveTestLevel(segments)` then B). Single migration site.
- D `runAdmittedCargoCommandV1` check: 26 sites; maps to the existing `repo cargo --store=shared --configuration=<mode> -- check ...`, not the test policy.
- E lint: 5 sites; `repo cargo lint ...`.
- F exact laws 92, G build artifacts 9, H store 3: out of scope.
- `resolveTestLevel` minimum: `long` 5 sites, `quick` 2 sites.
- No A caller uses a package from the 52-entry budget floor table; budgets keyed by `--packages` equal TS.

Per-call data: `🗑️generated/census2.json` (throwaway; regenerate with the census script).
