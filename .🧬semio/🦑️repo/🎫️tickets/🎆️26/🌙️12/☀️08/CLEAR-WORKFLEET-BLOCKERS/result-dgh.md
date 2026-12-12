# Result DGH: semio-framework-diagnostic --lib hang

## Done
- Listed 25 lib tests; ran each alone under `perl alarm 60`: all pass in 0-1 s. Ran the whole binary 3x (alarm 120): 0.3-1.1 s each. Ran via `repo cargo ... test -p semio-framework-diagnostic --lib` (alarm 400): 25 passed in 0.89 s.
- The 2h07m hang did NOT reproduce. Only unbounded external waits in the lib tests are the two Bun/Ajv oracle tests (controlled_diagnostic_independent_ajv_schema_oracle, controlled_diagnostic_text_error_retains_explicit_kind_and_span_corpus): `child.wait_with_output()` with no deadline. The ~24% CPU test binary fits a bun child stalled under fleet load/cold start. No deadlock or busy loop exists in the Rust code.
- Hardened both: `run_bun_oracle` helper (stdin written on a thread, wait on a thread, 120 s hard bound, SIGKILL child, panic with message). Oracle comparison unchanged. Files: `🧰️framework/🔨️modules/⚠️diagnostic/🧪️tests/🎛️controlled/🦀️.rs`, `.../🚧️text-error/🧪️tests/🦀️.rs`.

## Verified-by
Repo cargo test after edit: 25 passed.

## Not done
Root cause of the original stall unproven (not reproducible). Helper is duplicated in two test files (kept close, per repo rule). No runtime code changed: no INSTALL REQUEST.
