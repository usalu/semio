# 🦀️ Native `repo cargo` (stream: cargo)

## Result
`repo cargo --store=… --configuration=… [--parallelism=N] [--fresh-lane] -- <cargo args>` now runs entirely in the `repo` binary. `cargo_request::try_run` validates the request (existing schema crate `semio-framework-repo-cargo-request`, fields now public), then runs Cargo through the existing native `tools exec cargo` path: registry tool resolution, sanitized environment, host capacity gate (`capacity_observation::tool_admission` with cargo history sizing and `CargoChild` job capping), run record, owned child, progress and cancellation. It never returns `None` to hand over to Bun; failures exit non-zero (2 for unavailable ingress/admission, Cargo's own status otherwise).

## Mapping from the TS launcher
| TS (`launchRepositoryCargoV1`) | native |
|---|---|
| admission / capacity grant | `tools exec` admission (cargo operation, sized from unit history) |
| store shared | default lane from `.cargo/config.toml` (`.cache/b/r/m/u/l/d`) |
| store isolated, `--fresh-lane` | private `t`/`b`/`tmp` under `.cache/b/r/m/u/{isolated,l}/<nonce>`, removed on exit (Drop) |
| configuration | `SEMIO_BUILD_MODE=<prototype|release>` |
| compiler ingress | `RUSTC=rustc`, `RUSTC_WRAPPER=` (empty) for the child, as `repositoryCompilerLaunchEnvironmentV1` did |
| parallelism | `-j N` for compile kind, then capped by the grant |
| cancellation / exit codes | owned child + `observe_cancellation`, status propagated |

## rustc ingress
`rustc-wrapper = "repo"` makes Cargo run `repo <ingress script> …` when no launcher env is set. `compiler_ingress::try_run` (in `⚡️caching/…/🚪️ingress/🦀️.rs`, called first in the entrypoint) matches the policy `program` suffix, prints the en/de refusal and exits 1, without Bun. `policy.json` and its schema gained `refusalDe`.

## Not ported (deliberately, not yet)
Pooled per-agent lanes, seeded lanes and unit-cache retention, image headroom admission, jobserver/telemetry/admission-broker, generated-sources preparation, lock ensuring, receipts/timing ledger. The shared store uses the single default lane (Cargo's own build-dir lock serialises agents). The ~600 KB TS under `🏃️process/🦀️cargo` is therefore NOT deleted: it still serves other TS callers (`stage cargo`, component builds, tests). Windows: `tool_admission` is unix-only, so native `repo cargo` refuses with exit 2 there.

## Exit-0 bug
The "[implementation] pinned partition holds no complete snapshot" message came from the sealed Bun door, which `repo cargo` no longer enters. The exit-0 handling of the sealed door for other commands was not changed.

## Verification status (honest)
Not yet verified end to end. Builds of `semio-framework-repo-cli` were blocked by concurrent in-flight edits of other streams (doctor probes `include_str!` paths, fleet-status readers, graph-producer path, a lockfile with a duplicate package, and the Bun capacity gate failing on `memorySafetyActiveV1`). In the last compile that reached type checking, none of the 7 errors was in the files of this stream. Still to do once the tree builds: `cargo test -p semio-framework-repo-cli` (`compiler_ingress` unit test), then run the built `repo cargo --store=shared --configuration=prototype -- check -p semio-framework-repo-cli` with no overrides, and add a language-agnostic fixture for the isolated/fresh-lane directory layout and the `-j` splice.
