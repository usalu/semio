# Raw cargo / rustc refusal

## Design
Two refusal points already sit in front of cargo's first compiler probe; both now answer fast, in English and German, with the exact command.
1. `.cargo/config.toml` `build.rustc` is the ingress script (`...compiler/🚪️ingress/📜️script.ts`). `repo cargo` sets `RUSTC=rustc`, which overrides it, so only raw runs reach it. The native `repo` now serves it in `main()` before installation dispatch and before bun: no runtime start, ~37 ms.
2. `RUSTC=rustc cargo ...` (config wrapper `repo` still applies): `repo rustc -vV` runs without the grant marker `SEMIO_CARGO_WRAPPER=1` that `repo cargo` exports to its children (cargo, build scripts, native kernel children). Ungranted `rustc`/`clippy-driver` operands are refused. Granted ones are dispatched earlier to the scheduler, unchanged.
The hint is built from the parent cargo process argv (`/proc/<ppid>/cmdline` on Linux, `sysctl KERN_PROCARGS2` on macOS), `+toolchain` dropped, shell-quoted: `repo cargo --store=shared --configuration=prototype -- <same args>`. Windows / unreadable parent: placeholder `<cargo arguments>`.
No rustc argument, env var passed to rustc or config value changed, so unit hashes/fingerprints are untouched.

## Files
Changed:
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/🦀️.rs` (decision, hint, parent argv, unit tests on vectors)
- `.../🚪️ingress/🔣️policy.json`, `.../🚪️ingress/🧬️schema/🔣️.json` (launcher, store, configuration, grant variable, compilers, en/de hints, placeholder)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🚪️entrypoint/🦀️.rs` (check first in `main()`; the later duplicate call removed)
Created:
- `.../🚪️ingress/🧪️tests/🚫️raw-cargo/🔣️.json` (vectors: decisions, commands, message, quotes, procargs, cmdline)
- `.../🚪️ingress/🧪️tests/🚫️raw-cargo/🟦️.ts` (sh as third-party oracle for quoting, timing, raw cargo, `repo cargo`)
Deleted: none. Ticket outputs live in `🗑️generated/raw-cargo/`.

## Commands and exit codes
- `cargo check -p semio-framework-io-ordered-json` (raw): exit 101 in 4.5 s total (cargo loads the workspace first); stderr has the en+de hint with the exact `repo cargo ... -- check -p semio-framework-io-ordered-json`. `raw-cargo.txt`.
- `RUSTC=rustc cargo check -p ...`: exit 101, same hint (wrapper route). `raw-rustc-env.txt`.
- `repo <ingress script> -vV`: exit 1, 0.037 s wall.
- `repo cargo --store=shared --configuration=prototype -- check -p semio-framework-io-ordered-json -v --message-format=json`: exit 0 (`unit-after.*`). Earlier plain run before the change: exit 0.
- `bun test ./...🚫️raw-cargo/🟦️.ts`: exit 0, 7 pass (includes <100 ms refusal, raw cargo refused, `repo cargo` check exit 0). `bun-test.txt`.
- `repo cargo ... -- test -p semio-framework-repo-cli --lib compiler_ingress`: exit 101, twice. Cause: unrelated peer edit, syntax error in `semio-framework-repo-command-examples` (`🎛️commands/📚️examples/🦀️.rs:96`), not my code. Unit tests NOT run (rerun at 12:4x also failed: `semio-framework-repo-cli` lib test does not compile because of peer edits in `📦️.../🛤️session/🦀️.rs` tests: missing `🧪️tests/snapshot-root.json` path, `manifest_of`, `source_root`).

## Fingerprint identity
Run after the change (installed repo contains it) in the warm lane previously built by the pre-change binary: every unit, including `semio-framework-io-ordered-json`, reported `Fresh`; Cargo would rebuild on any fingerprint or metadata difference. Unit file `libsemio_framework_io_ordered_json-96ebc6d4db79eb61.rmeta`. Gap: my planned before-capture with `-v --message-format=json` failed (host recovery wait, exit 2, empty), so there is no byte-level before-hash; the Fresh result is the proof. Nothing hashed was edited.

## Gaps
- `RUSTC=rustc RUSTC_WRAPPER= cargo ...` (and `--config`) puts no `repo` process in the path: accepted gap.
- Direct `rustc` goes through the rustup proxy: not interceptable from the repo.
- Total raw `cargo` wall time is ~4.5 s: cargo loads the workspace before its first `rustc -vV`; only the refuser is <100 ms.
- Windows: ingress `.ts` script cannot be executed by cargo; exact args not read (placeholder); wrapper path is unix-only. Untested on Windows/Linux.
- Rust unit tests for the module (vectors) not run, blocked by the peer's compile error; rerun `repo cargo ... -- test -p semio-framework-repo-cli --lib compiler_ingress`.
- Legacy TS path with `RUSTC_WRAPPER=repo` unset now gets this refusal instead of "unknown flag".


Related change: see `cargo-output-streaming.md`.

## Final verification round (generation f0356726)

- `repo leases status --json` on f0356726: 10 lock-order violations, all 124 to 477 hours old; none new (idle snapshot, not measured under load).
- Nx graph suite (`repo test-file` on the nx graph tests), two runs: exit 1 both times. Every test that needs a native image timed out waiting on `semio.native-image.attach/v1` (exclusive), held for 30+ minutes by foreign process 15168 (a `bun` loader of another agent), plus the sandbox `native-fixed-image` lease. The first run also ended with `diskutil image attach ... interrupted`. No assertion failed; the suite cannot reach the observe/confirm code until that machine-wide lease frees. The observe/confirm unit tests (3 pass) are the evidence for the split.
- Not done: artifact-publication test and under-load re-measurement (same attach lease blocks them; earlier atomic exec-loop and fake-fs tests pass).

## Round after the attach hang

- Attach slot hold bound (90 s, 5 s grace, typed bilingual deadline, no second attach, stranded detach): admission 13 pass, attach no-retry tests pass; hdiutil inventory reader retries and ends in `NativeImageInventoryExhaustedErrorV1` (information 13 pass, roster 19 pass; two new attach tests not yet run green).
- Regression found by the nx suite and fixed: `captureOwnedCommandV1` refuses a signal that differs from its control's; the hold-bound signal now goes through `withRequestedIssuedResourceControlV1(control,0,run,signal)`.
- Nx suite (7 runs): last run blocked by the host: a fresh plain `diskutil image attach` of a 100 MB sparse image hangs for 120+ s with no repo code involved (see `rust-image-wedge.md`), plus a failure of the sibling-image agent's in-progress change ("sibling parent root must be the mount directory"). Artifact-publication test and under-load re-measurement not run: both need an image attach.
