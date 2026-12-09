# Nested producer cargo refusal (2026-12-08)

## Outcome
After the installed `repo` was really rebuilt (generation 5b013d08…), the nested `repo cargo test` of the `actor-typegen` producer no longer refuses. `check --tests -p semio-s-plugin-norm-app-surface` now gets past `actor-typegen` and fails later, in producer `ui-contract` (`Repository Cargo ingress unavailable: the installed repo is older than the checkout's Cargo contract`). The cargo contract JSON was edited at 15:04, after the 14:59 install, so one more `repo run repo-mcp:install` is needed once that file stops changing.

## Findings
- The refusal text `UNADMITTED` is only printed when `capacity_observation::take_refusal()` is empty, i.e. when `tools::exec::prepare`/`try_light_exec` returned `None` through a bare `?` or `return None`. About 25 such exits existed, none named.
- Replaying the exact nested command (args, cwd, env captured through a `SEMIO_REPO_BINARY` spy) outside the producer reproduced the refusal with the 47b9 binary. Removing individual `SEMIO_*` variables (grant, scheduled job, providers, workspace root, tool repo, typegen out) did not change it, so no inherited env/grant/cwd marker was the cause.
- Why installs did not help: `repo run repo-mcp:install` reported "already here for source closure a1ae…" because the tool code ran from a stale sealed snapshot with the old source-closure code (live closure was f519…). Deleting `built-artifacts.json` and the coordinator's seal promotion (1c769f31) made the installer rebuild. The earlier installs therefore never contained the Rust edits (or the nested path fixes landed since 47b9).
- The exact bare-`None` exit that fired in the old binary was not isolated: the rebuilt binary does not reproduce it. `SEMIO_TOOL_REPO` in a producer env pins the old generation; replays must drop it.

## Changes
- `🧰️tools/🚀️exec/🦀️.rs`: every refusal exit of `prepare`/`try_light_exec` records a named reason (`deny(...)`). A concurrent agent extended this with path and value arguments, `preparationUnreasoned`, and `unrecorded_refusal(site)`.
- `🌡️host-capacity/⌨️command/🏃️run/📖️texts/refusals.json`: bilingual texts for every reason.
- Language-agnostic vector `🏃️run/🧪️tests/prepare-refusals.json`, checked by a Rust test in `🏃️run/🦀️.rs` and a source-scan test in `🧰️tools/🚀️exec/🧪️tests/🦀️.rs`.
- The Rust unit tests were not run by me.
