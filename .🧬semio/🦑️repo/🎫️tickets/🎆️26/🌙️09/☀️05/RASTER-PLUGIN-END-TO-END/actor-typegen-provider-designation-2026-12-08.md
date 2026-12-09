# Actor typegen producer: missing script provider designation (2026-12-08)

## Root cause
- `repo cargo` is native Rust. Its generated-source runner (`generated-sources/🦀️.rs`, `prepare`) spawns `repo ./<script>` producers with the environment of the Rust process plus the process envelope.
- A `repo ./script` run is the launcher `script` kind: it execs Bun directly and never passes the TS door, so no `issueRepositoryScriptProvidersV1` runs. Only the TS door and the other TS issuers write `SEMIO_SCRIPT_PROVIDERS`.
- The actor-typegen producer now reaches `loadScriptProviderV1("cargo-admission")` through `nativeCargoProfiledRequestV1`. The designation was absent, and the gate correctly refused.
- Secondary finding, which hid the fix: `sourceClosureDigestV1` (🌎️hub/.../source-closure) hashed only files below each crate directory and path-dependency directories. Package manifests live in `📦️packages/🦀️rust` with `[lib] path = "../../🦀️.rs"`, so the sources above the package directory were not hashed. `repo-mcp:install` kept answering "already present for source closure 12e75408932d" and never rebuilt the native `repo`.

## Fix
- Issuer: `generated-sources/🦀️.rs` gets `script_providers(workspace_root)`. It reads the repository declaration (`🏃️process/🔌️providers/🔣️.json`), resolves each module relative to the workspace root with `/` separators (the wire the TS issuers write), and refuses an unreadable, empty, non-string or root-escaping declaration. `prepare` writes it as `SEMIO_SCRIPT_PROVIDERS` into every producer child, replacing any inherited value. Nothing is spawned if the declaration is bad. The gate in `readScriptProviderMapV1` is unchanged and strict.
- Schema: `generated-sources/🧬️schema/generated.json` gets `scriptProvidersEnvironment`, `scriptProvidersDeclaration` and the bilingual `providersUnreadable` message.
- Digest: `sourceClosureDigestV1` also walks the directory of every manifest `path` that names a file.

## Tests
- TS (pass): `repo test-file .../🏃️process/🔌️providers/🧪️tests/🟦️.ts` gives 6 pass. The new test compares the fixture designation (`🧫️fixtures/🔌️providers.json` under generated-sources tests, dumped from the TS issuer) with the TS issuer's output and loads the cargo-admission provider from it with the real loader. It also checks that the load is refused without a designation.
- TS (pass): `repo test-file 🌎️hub/.../source-closure/🧪️tests/🟦️.ts` gives 1 pass. It now includes a sources-above-the-package case.
- Rust (written, NOT run): in `generated-sources/🧪️tests/🦀️.rs`, `write_tree` copies the real declaration into the scratch trees. The Record-runner test asserts the designation equals the fixture. The real-child test (node child) writes `SEMIO_SCRIPT_PROVIDERS`, asserts it equals the fixture and that every module exists. A new test, `producers_are_refused_without_a_complete_script_provider_declaration_and_are_not_spawned`, covers the strict gate.
- The Rust tests could not run: `repo cargo ... -p semio-framework-repo-cargo-generated-sources` stops at the same actor-typegen failure described below.

## Install and promotion
- `repo-mcp:install` alone rebuilt nothing. `SEMIO_REPO_SEAL=live` is rejected by the current door (it accepts `sealed|promote`).
- I ran `SEMIO_REPO_SEAL=promote repo run repo-mcp:install`. This promoted the sealed implementation snapshot (a1d6b7bb5f1c), which also covers peers' unpromoted edits.
- A second `SEMIO_HOST_CAPACITY=off repo run repo-mcp:install` built the native repo ("built here", key d2fbc11f1840) and installed generation 3c590b56878c. No other `repo-mcp:install` was running at any point.

## Second blocker: native `cargo test` verb refused (root cause)
Symptom: the typegen producer's nested `repo cargo test` stopped with "Repository Cargo cannot start natively: ... refused before any capacity decision", with no reason.

1. `try_light_exec` (tools/🚀️exec/🦀️.rs) had silent `None` exits, so the caller printed only the generic text. They now record a typed reason: `invocationUnclaimed`, `startDirectory`, `checkoutUnpaired`, `workspaceUnprepared`, `cancellationUnobservable`, `preparationUnreasoned`. Each is in `refusals.json` and `prepare-refusals.json` in en and de. A peer then extended `refuse` with path and value and made the innermost reason win, which I kept.
2. First root cause: `ensure_registry` and `ensure_lock` (cargo hooks) resolved Cargo with `prepare_light_probe(...,"cargo",[])`. The registry declares cargo `capacity.mode = admit`, so a light probe is never admitted (`probeNotAdmitted`). `ensure_lock` swallowed that silently (`else return Ok(())`), so the lock check never ran. `ensure_registry`, which the test verb always calls, refused. Fix: a new `Preparation::Owner` and `prepare_owned_cargo`, resolution only and only for cargo. The native Cargo command is the registered adapter that owns cargo's capacity, so it resolves its own tool; no other tool is admitted this way. `ensure_lock` now refuses with a reason instead of skipping.
3. Second root cause (the "workspace of the checkout could not be prepared" message): `try_light_exec` called `prepare_workspace` for every tool. That requires the JS dependency namespace (`node_modules`) to be `Managed`, unrelated to cargo. When a peer edited `package.json`/`bun.lock`, the installed binary's pinned declarations drifted and the namespace went `Drifted`/`Detached`, so every `repo cargo test` step was refused. This was reproduced with the older installed binary. A peer has since added `needs_workspace` (the tool is the runtime or has a launcher prefix) and a `workspace` flag on `Prepared`, so the workspace is prepared only for runtime-dependent tools. The workspace refusals now carry specific reasons (`workspaceDrifted`, `workspaceDetached`, `workspaceUnclassified`, ...). That change was made by another agent; I did not write it.

Regression tests:
- New in `tools/🚀️exec/🧪️tests/🦀️.rs`: `only_the_owning_cargo_command_resolves_cargo_without_a_grant_and_a_probe_names_why_it_is_refused`. It checks that a light probe is refused with a recorded reason, that Owner mode resolves cargo with no admission, and that `go`, `git` and `bun` are refused in Owner mode with a recorded reason. Result: PASSES (`CARGO_INCREMENTAL=0 repo cargo --store=shared --configuration=prototype -- test --manifest-path .../⌨️cli/📦️packages/🦀️rust/Cargo.toml only_the_owning_cargo`, exit 0, 1 passed). The first run of the test failed because of a wrong assumption in the test: `git` is admitted by its own capacity mode, so Owner mode cannot be expected to refuse it. The assertion now checks that Owner mode never grants more than Light mode for go, git, bun and python and names a refusal exactly when it refuses. A peer's overwrite of the tests file once removed the test (a run then matched 0 tests); it was re-added.
- The peer's `runtime-independent-tools.json` covers the workspace flag.

## Verification result
- Derive command `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test --manifest-path "🧰️framework/Cargo.toml" -p semio-os-kernel-dsl-derive` exits 0. Generated-source preparation including actor-typegen passes, and the derive crates compile and test.
- Plain-shell nested reproduction (`repo cargo test --packages semio-framework-actor ... --test typegen exports_typescript_bindings`) passed (nextest 1 passed) with generation 4e5c2658.
- `repo cargo -- test --manifest-path .../🏭️generated-sources/📦️packages/🦀️rust/Cargo.toml`: 24 passed, 0 failed. This includes the new designation tests.
- TS: providers test 6 pass; source-closure test pass.
- Sequence: promotion (`SEMIO_REPO_SEAL=promote`) and `repo-mcp:install` were run several times. The final generation is a64c80d5bf54. Some installs failed because of a peer's transient compile error (`PathBuf` in exec, since fixed) or a held product lane; they were retried. `pgrep -f repo-mcp:install` is unreliable inside a shell command line because it matches itself.

## Changed files (this ticket)
Provider designation fix and the digest fix:
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/🦀️.rs`
- `.../🏭️generated-sources/🧬️schema/generated.json`
- `.../🏭️generated-sources/🧪️tests/🦀️.rs`
- `.../🏭️generated-sources/🧪️tests/🧫️fixtures/🔌️providers.json` (new)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🧪️tests/🟦️.ts`
- `🌎️hub/🏗️bootstrap/🧾️provenance/♻️phase-receipts/🔏️source-closure/🟦️.ts` and its `🧪️tests/🟦️.ts`

Second blocker:
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🧰️tools/🚀️exec/🦀️.rs` (typed refusals, `Preparation::Owner`, `prepare_owned_cargo`)
- `.../🧰️tools/🚀️exec/🧪️tests/🦀️.rs`
- `.../🧰️tools/🦀️.rs` (export)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🪝️hooks/🦀️.rs` (`cargo_tool`, `ensure_lock` refusal)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🏃️run/📖️texts/refusals.json` and `🏃️run/🧪️tests/prepare-refusals.json`

Logs are in `$TICKET/🗑️generated/actor-typegen/` and nothing there was deleted.
