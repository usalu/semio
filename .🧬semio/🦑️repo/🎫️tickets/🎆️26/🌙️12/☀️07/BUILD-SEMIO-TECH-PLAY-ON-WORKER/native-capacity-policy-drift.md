# Native capacity policy drift: refusal on every policy edit

## Root cause

`capacity_observation::policy_holds(root)` (host-capacity/⌨️command/🦀️.rs) compared the checkout `🔣️policy.json` `hostCapacity` subtree and the whole host-capacity schema byte/semantically against copies embedded with `include_str!` at build time. Any value edit by any agent made `tool_admission` deny `contractChanged` ("Repository Cargo cannot start natively ... reinstall repo"). The same gate guarded the doctor/status observation, the inherited graph read, test-file parent verification and the capacity worker. The readiness stage `repo-mcp` cannot keep up with that edit rate, so native Cargo was refused most of the time. Observed in attempt 16 (generation c1810e6a); the ledger also showed grant format 7 vs reader 6.

## Design

Data over embedded copies. New module `checkout` (`⌨️command/📜️contract/🦀️.rs`):

- `of(root)` reads the policy from the root the run is bound to (the snapshot root under snapshot execution, via `version::start_directory`/`paired_root`) and returns a validated `Arc<Value>` of `hostCapacity`, or `None`.
- Validation: (1) the checkout schema must keep the ledger contract declared by the schema's own `x-contract` pointer list (another agent's `schema_contract`/`without_annotations`: prose edits pass, Protocol/Grant/Limits shape edits refuse; schema-first, the contract is data in the schema); (2) the policy must conform in shape (every key of the compiled policy present with the same JSON kind; values and extra keys free); (3) `GatePolicy::from_document` must accept it (the real schema validation). Equal to the compiled policy returns the compiled `Arc`.
- The compiled policy remains only as the shape reference, not the operating policy. Every consumer now takes the checkout policy: `tool_admission`, `inherited_graph_read`, `verify_test_file_parent`, `observe`, `idle(root, ...)`, status model, grant event stale interval (`checkout::bound()`), capacity worker, inherited/supervisor runs, and the Cargo session growth port.
- Removed `policy_holds`, `contract_holds`, `CONTRACT`, `POLICY`, `host_capacity_policy`. Refusal text `contractChanged` (en/de) now names the real causes.
- Only a genuinely incompatible shape refuses; schema tunables that the binary reads from its embedded schema still count (they sit in `x-contract`).

## Files

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/📜️contract/🦀️.rs` (new) and `📜️contract/🧪️tests/contract.json` (new vectors)
- `.../⌨️command/🦀️.rs`, `🏃️run/🦀️.rs`, `🏃️run/inherited.rs`, `🏃️run/supervisor.rs`, `🏃️run/📖️texts/refusals.json`
- `.../🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs` (growth port uses `checkout::bound()`; another agent later added `&*`)
- `.../🏗️build/🩺️doctor/🔎️probes/🦀️.rs` (`idle(&ctx.root, ...)`)
- Foreign fix: removed a duplicate `import { refuseBuildV1 }` line 1 in `🕸️graph/🧮️derived-nodes/🧩️closure-kinds/🟨️.mjs` that blocked every `repo` Cargo command.

## Tests (5 pass)

`semio_framework_repo_cli::repo_cli::capacity_observation::checkout::tests`: `policy_values_are_free_but_its_shape_is_not` (vectors), `schema_ignores_prose_and_refuses_contract_edits`, `a_checkout_with_edited_values_is_read_not_refused`, `a_checkout_with_another_grant_format_or_a_broken_policy_is_refused` (grantFormat bump, `pollMilliseconds=0`, missing `memory`, absent root), `the_checkout_equal_to_the_build_returns_the_compiled_policy`.

`repo test-rust` could not complete across 8 attempts (other agents' broken TS edits, missing package `repo-cargo-base`, broker/memory failures). Validated instead with raw offline Cargo (the `.cargo/config.toml` rustc wrapper is bypassed with `--config`):

```
RUSTUP_TOOLCHAIN=nightly-2026-07-20 CARGO_HOME=$PWD/.cache/b/r/m/cargo/home CARGO_TARGET_DIR=<ticket>/🗑️generated/raw-target ~/.cargo/bin/cargo test --offline -j2 --config build.rustc=\"rustc\" --config build.rustc-wrapper=\"\" -p semio-framework-repo-cli --lib capacity_observation::checkout::tests
```
Result: `5 passed; 0 failed`. Not covered: end-to-end `repo run` of a Cargo task and a third-party schema validator cross-check.

## Install

`repo run repo-mcp:install` exit 0. `current.json` now points to generation `6298b4c5a1fe8ea96b9c63ac8a0751776afe8314927268d249c2d1158e82d166` (binary sha256 `ab177cec...513e`, 19:39). `strings` of the generation binary contains the new refusal text ("unreadable or no longer fits this repo binary") and not the old one. The dispatcher `~/.local/bin/repo` is unchanged and execs this generation.
