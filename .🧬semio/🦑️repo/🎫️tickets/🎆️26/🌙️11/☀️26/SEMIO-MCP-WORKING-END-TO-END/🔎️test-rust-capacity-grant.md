# test-rust refused: "carries no capacity grant to borrow"

## Reproduction (2026-12-08)
`repo test-rust semio-os-mcp-dispatch::request_targets_resolving_to_one_guest_share_one_session_instance` and MCP `test_rust` fail with exit 1 (MCP shows: "The process runs inside a scheduled job but carries no capacity grant to borrow"). The CLI shows only the generic pre-admission text because the nested producer output hides the recorded reason.

## Root cause
- Refusal `inheritWithoutGrant`: `🌡️host-capacity/⌨️command/🏃️run/🦀️.rs` `tool_admission` denies when `SEMIO_SCHEDULED_JOB` is set but `SEMIO_HOST_CAPACITY_GRANT` is empty. Right for `repo run` jobs (they hold a grant and nested tools must borrow it; booking fresh could deadlock).
- The route that reaches it is the TypeScript `🦀️test-rust/⌨️command/🟦️.ts` (the native `merged.rs` is not declared as a module anywhere in this checkout; the native handler only serves `--no-merge`). It submits a scheduler ticket through `runScheduledInvocationV1`, which sets `SEMIO_SCHEDULED_JOB=<job>` on the environment object for the duration of `work`. The ticket is a scheduler slot only (no physical capacity grant), yet `judge` handed that environment to the `repo cargo ... test` child. Everything below the child (Cargo, and the generated-source producers it runs first, e.g. `actor-typegen` running its own `repo cargo test`) inherited a job token without a grant and was refused. The plain `cargo` route has no ticket, hence no token, so it books its own grant.

## Fix
`🦀️test-rust/⌨️command/🟦️.ts`: new exported `ungranted(environment)` removes `SEMIO_SCHEDULED_JOB`; `judge` runs the Cargo child with `ungranted(child)`. The child books its own capacity exactly like the cargo route; the strict gate for real granted jobs is unchanged.

Test: `🦀️test-rust/🧪️tests/🟦️.ts` "the Cargo child of a ticket never claims the ticket job, which holds no capacity grant" (schedule stub sets the job token, run stub records it; expects absent). `repo test-file` on that file: 15 pass, 0 fail. The file's existing Python oracle test stays green.

## Verification status
- Unit level: passed (above).
- End to end: NOT achieved. After the fix `repo test-rust semio-os-mcp-dispatch::request_targets_resolving_to_one_guest_share_one_session_instance` no longer shows `inheritWithoutGrant`, but fails earlier in a second, independent defect: the generated-source producer `actor-typegen` runs `repo cargo test --packages semio-framework-actor ... --test typegen exports_typescript_bindings`, and `repo cargo test` refuses with the unrecorded pre-admission text ("refused before any capacity decision") before printing any progress line. Reproduced by hand without any ticket, job or grant in the environment (cwd the actor package, `SEMIO_LANGUAGE=en`, `SEMIO_BUILD_MODE=prototype`), with both installed generations `ae2c...` and `a9de...`. `repo cargo -- check` and `repo tools exec --light cargo -- --version` work. The failing step is the `ensure_registry` probe (`prepare_light_probe(... "cargo", [] ...)` in `🧰️tools/🚀️exec/🦀️.rs`), a Light preparation that returns `None` when `admitted_here` is false. Other agents currently have uncommitted edits in `🧰️tool-registry/⌨️command/🚦️admission/🦀️.rs` that the installed binaries do not contain, so a reinstall (`repo run repo-mcp:install`, 20-45 min) is likely required to verify; not done here.
- Note: cargo started with the MCP session cwd (the ticket folder) is refused too; run from the checkout root.
- Note: without `SEMIO_LANGUAGE` or a locale (Bash tool: LANG empty) nested producers cannot resolve a language.

## Re-run after native reinstall (2026-12-08, later)
`SEMIO_LANGUAGE=en repo test-rust semio-os-mcp-dispatch::request_targets_resolving_to_one_guest_share_one_session_instance` from the checkout root:
- No `inheritWithoutGrant` and no "refused before any capacity decision": the generated-source producers (incl. actor-typegen) now pass, so the earlier infrastructure defect is gone after the reinstall; no further infrastructure change was needed.
- The final step `repo cargo --store=shared --configuration=prototype -- test -p semio-os-mcp-dispatch --lib --no-fail-fast -- <test> --exact` was admitted and has been in a cold prototype compile of the dependency graph for over 60 minutes (still compiling crates such as semio_hub_space, artifact_reference); the run had not finished when this was written (PID of `repo test-rust` still alive). Test outcome therefore UNVERIFIED here; no test failures observed yet. Re-run the same command (warm cache will be fast) to get the verdict.

## Outcome of the long run and a retry
- Run 1 (88 min): after the full cold compile, `cargo test` exit 75 "NOT RUN (capacity, retry later): 1 unit refused for lack of memory ... not a compile error". Host has 16 GB; other agents' jobs (repo-mcp:install, graph-plan, hub-stdio-component) held the managed budget. This is correct scheduler behavior, not an infrastructure defect; no code was judged wrong.
- Retry (warm cache): queued behind those jobs ("not enough free memory, need 1901 MB, short by 4643 MB") and was cancelled by my 560 s timeout (exit 130). Still UNVERIFIED. Re-run `SEMIO_LANGUAGE=en repo test-rust semio-os-mcp-dispatch` when the host is calm (no timeout).
