# Why `repo tools exec --light cargo --version` / `rustc -vV` hangs

## Evidence

- Reproduced live (`timeout 120 repo tools exec --light rustc -- -vV`, gateway build running): the process printed
  `[tools] cargo waits for machine capacity.` and then
  `[capacity] waiting for tool-query: not enough free memory (need 512 MB; 238 MB spare = 6792 MB available - 3276 MB floor - 2050 MB reserved but not yet resident ..., short by 274 MB); behind @semio-tech/framework-os-mcp-rs:build (running, 3 job(s), 3802 MB), repo-mcp:install, cargo-growth ...`.
  It was admitted only after 69 s; with the host fuller it simply keeps waiting.
- While waiting: 0.0 % CPU, state `SN`, **no child process** (the watchdog's "no child" signature), only `timeout` + the `repo` binary.
- `sample <pid>` of the `repo` process: main thread in
  `run_native_build -> tools::exec::try_light_exec -> tool_process::run_admitted -> capacity_command::scheduled_run::ToolAdmission::run -> scheduled_run::owned -> capacity_run_admission::wait_with_ownership -> std::thread::sleep -> nanosleep` (25 ms poll turns, the rest is host sampling via `platform_query`).
- `lsof`: only stdio, no lock files; so no stdin pipe, inherited pipe or tool-integrity wait.

## Cause

`--light` only skipped admission for tools whose registry capacity mode is `none`/`inherit` (`admitted_here`).
Cargo's mode is `admit`, so a light `cargo --version` / `rustc -vV` / `rustdoc -V` was still routed through the machine
capacity gate as a `tool-query` and asked for an exact 512 MB reservation. The gate queued it **behind the very build
that was preparing its tools** (the build's own heavy reservations, "reserved but not yet resident", leave less spare
memory than 512 MB), i.e. a self-queue. In `owned()` every admission was built with `Ports { deadline: None }`, so the
wait had no bound at all: reported (a progress line) but indefinite.

## Fix (schema first)

1. Schema `🧰️tools/🧬️schema/🔣️.json`: `CapacityRule.lightExempt` (boolean): a pure identity query that reads and
   writes nothing; a light run takes no admission, every other run is admitted as declared.
2. Registry `🧰️tools/🔣️.json`: the nine `--version` / `-V` / `-vV` rules of `cargo`, `rustc`, `rustdoc` carry
   `lightExempt: true`.
3. Rust `tool-registry/⌨️command/🚦️admission/🦀️.rs`: `rule_of` (shared first-matching-rule lookup, also used by
   `declared_request`), `admitted_here` returns true for a light run of a `lightExempt` rule (Windows native-toolchain
   custody for `rustc`/`cc` unchanged).
4. TS `🧰️tools/🏃️run/🟦️.ts` (+ type in `📖️registry/🟦️.ts`): `runToolV1` skips admission for `heavy === false` runs of a
   `lightExempt` rule, same law as the native CLI.
5. Bounded, reported waits: host-capacity `run/🧬️schema/🔣️.json` Protocol gets `boundedWaitMilliseconds: 300000`
   and `boundedWaitOperations: [tool-query, tool-format]`; `run/🦀️.rs` `owned()` passes a deadline for a
   `Launch::Tool` of those operations (waits are still reported through the existing progress lines) and ends with a
   bilingual refusal (`... got no machine capacity within 300 s and was stopped; retry once the host is free`,
   exit 2) instead of waiting forever. Builds (`cargo`, `command`) keep queueing as long as the host needs.

## Tests

- Language-agnostic: `🚀️exec/🧪️tests/🔣️.json` routing rows (`light-compiler-version-query`, `light-compiler-identity-query`,
  `light-doc-version-query`, `ordinary-compiler-version-query`, `light-compiler-build`, `managed-windows-compiler-identity`);
  `🧪️tests/🧫️fixtures/🎟️capacity.json` (`lightExempt` flag, `cargo --version`, `cargo -V --verbose`, `rustc --print sysroot`);
  `rustup-capacity.json` (delegated light `rustc --version` takes no admission); `run/🧪️tests/bounded-wait.json`.
- Rust: `admits_inherited_and_unmetered_tools_without_skipping_compiler_custody` (cargo/rustc/rustdoc version light
  true, `cargo build` and `rustfmt --version` false), `registered_tool_route_matches_portable_cases`,
  `only_fixed_small_operations_queue_with_a_bound_and_name_it_in_both_languages`.
- TS (third-party oracle: SQLite `json_each` query in the existing capacity test, now also deciding the exemption):
  `🧰️tools/🧪️tests/🏃️run/🟦️.ts` 19/19 pass (run via `repo tools exec --light bun -- test`). The heavy run of the same
  query is asserted to be admitted.

## Caveat

No cargo build was allowed, so the Rust edits and tests are **not compiled or run** (only the TS suite ran). Run
`repo run` for `@semio-tech/framework-repo-cli` tests and the `capacity_command` tests once the gateway build is done.
`🧰️tools/🧪️tests/📖️registry/🟦️.ts` "points at files that exist" fails on a pin source (null pin version); that is
unrelated to this change.
The workaround watchdog `🐚️kill-hung-tools-exec.sh` is no longer needed once the Rust change is built.
