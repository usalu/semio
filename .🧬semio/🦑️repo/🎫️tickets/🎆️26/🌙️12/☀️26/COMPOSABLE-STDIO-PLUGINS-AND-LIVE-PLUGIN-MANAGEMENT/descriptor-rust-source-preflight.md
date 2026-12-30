# Descriptor Rust source preflight

The supported source check is `repo limits <files-or-directories> --json --language=en`: it checks missing Rust path modules, manifests and locks without invoking a compiler. Crates are paginated 200 at a time; use `--page 2` and further pages as reported. The sealed graph needed by `repo show project os-plugin-describe-rs` was unavailable, so this check scanned the broader OS SPR, Store and plugin roots plus framework replication, not a proven exact emitter closure. No graph rebuild or compilation was run.

As observed around 13:38 UTC, the owner check found these missing paths:

- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/📜️replay-coverage-wire/🦀️.rs`, referenced at archive/🦀️.rs:23; this is the registered descriptor emitter failure.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/replay-ingress.rs`, referenced at envelope/🦀️.rs:22; descriptor closure membership is not established.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🔏️coverage/🧪️tests/🦀️.rs`, referenced at history/🦀️.rs:1392; test-only.

A separate literal-only heuristic also reports two plugin reactor companion test paths; it can match inactive Rust and documentation and is not a substitute for the repository scanner. Limits separately reports missing lock dependencies for `semio-os-channel-archive -> semio-framework-replication-codec` in root and framework locks. Replica conflict query found no matching records for the missing replay modules. Store ordinary replay and its test appeared during this scan, illustrating that observations are not an atomic source cut.

## Emitter dependency and source selection

The managed source admission at `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts` uses `captureCargoCompilationGraphV1`. Its `🕸️units/📥️capture/🟦️.ts` adapter runs Cargo metadata and the original selection projected to locked, offline `--unit-graph -Zunstable-options`, then observes the selected workspace units. `📥️source/🟦️.ts` follows each unit root under its compiler cfg and fails on unresolved selected modules. This path is not a blanket traversal of every dev dependency; `repo limits` physical-root inventory is a broader advisory check and must not be mistaken for that graph.

The emitter is `🔌️plugin/🖨️describe/📦️packages/🦀️rust/Cargo.toml`. Its direct `semio-os-kernel` declaration is a dev dependency, but that does not remove kernel from release: its normal `semio-plugin-interpreter-runtime` dependency normally depends on kernel. The archive is also reached by normal dependencies: describe → guest-contract → plugin-abi → os-channel → os-channel-archive.

A read-only manifest superset traversal parsed framework Cargo manifests, resolved workspace package aliases, included normal and build edges and all target/optional edges, excluded dev edges, and reached 392 packages with no unresolved semio names. It did not reach `semio-plugin-instance-docs-envelope`, owner of the missing replay-ingress module. This supports treating that warning as unrelated to the release emitter; it is not an actual Cargo unit graph or proof against selection/cfg drift. Confirm with the exact current Cargo unit graph or observed emitter failure before allocating work to it. Do not remove compiler or source checks. If an actual unit graph ever includes an unrelated dev-only unit for a build, fix request projection to preserve the original Cargo command, target, features and dependency kinds, then validate against Cargo unit-graph fixtures; never strip units from a compiler-issued graph.

## Native WGPU retry preflight

The prior native run `20261229T112808126Z-45268-wx9a89` selected `semio_renderer_wgpu_shell_actions::staged_actions__shell_actions::dispatch_action_child::plugins_chat::native_hub_group::tests::native_hub_group_plans_portable_source_bound_cases` and failed on the then-missing Store large source. The current manifest superset shows a direct all-normal, nonoptional path from `semio-renderer-wgpu-shell-actions` → `semio-renderer-wgpu-program-bridge` → `semio-plugin` → `semio-plugin-instance-docs` → `semio-plugin-instance-docs-envelope`. The envelope root unconditionally mounts `📥️staging/replay-ingress.rs`, still absent at 13:47 UTC. The native test is not ready for a decisive retry while that source cut is incomplete. An exact Cargo unit graph was not captured; the listed manifest path is not a dev-only route.

The earlier missing SPR archive observation above is superseded: at 13:47 the archive replay coverage module is present, 7,175 bytes, SHA-256 `0959b229bee9ea1727cc24fe1f899008afc471f00a39f55221abeb9b0a0e29ca` (peer receipt `20261229T134702361Z-33433-qsy9a9`). Store replay ordinary source and test, derived probe source and fixture are now present. Presence alone does not establish semantic or compiled correctness, nor an atomic stable snapshot. No compile was run.
