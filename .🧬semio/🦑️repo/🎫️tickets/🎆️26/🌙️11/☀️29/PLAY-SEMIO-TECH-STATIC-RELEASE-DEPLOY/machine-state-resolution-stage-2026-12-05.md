# Machine-State Resolution Stage (2026-12-05)

Implements [machine-state-selection-rule-2026-12-05.md](machine-state-selection-rule-2026-12-05.md). Stage: `🗑️generated/r` (`stage.json`, `base/<sha256>`, `tree/`), built by `machine-state-resolution-stage.py` with `python3 -I` only (no `repo` command). New fixture source: `machine-state-resolution-src/resolution.json`. It must not land while a release compiles.

## Decision (coordinator constraint)

The path helpers (TS `machinePathV1`, Go `MachinePath`, Rust `path`, the mjs helpers, the resident host identity) keep reading **only the declaration**. The resolution runs **once at the process entry** and is exported into the environment, as the TS door does. This fixes the three live Go failures: the helper no longer computes the protected default (so `TestManagedWorkspaceGenerationsAreReadBelowTheDeclaredState`, `TestRuntimePinSelectionAndLocation` and `TestStartRunWritesTheCentralRecord` read `<root>/.cache` again when the declaration is absent or dropped, e.g. a macOS `t.TempDir()` longer than 120 characters). `defaultMachineStateDirectory` and `machineStateProvisioned` stay pure helpers called by `ResolveMachineState` only. `TestInvocationRepositoryPrefix` is not touched.

## Files (15, 14 edited and 1 new)

- Shared: new `🏠️machine-state/🧪️tests/🧫️fixtures/resolution.json` (22 vectors: declaration, relative/empty/120/121-character declaration, provisioned, `b` as file or link, protected default, canonical-link root, linux, win32, case folding, literal `/Users/ada/...` and `/Volumes` vectors with pinned ids). Placeholders: `$tmp` (canonical temp dir), `<id>` (sha256 of the canonical root, 8 hex), `$declaration`.
- Oracle: `🧪️tests/🐍️protection.py` gains an independent `resolve` and runs every vector in temp dirs.
- TS: `🏠️machine-state/🟦️.ts` gains `machineStateResolveV1(root, env, platform, home?)`; `machineStateDeclareV1` now writes exactly its answer. `🧪️tests/🛡️protection.test.ts` runs the vectors.
- Rust: `🏠️machine-state/🦀️.rs` gains `resolve`, `export` (entry), vector test. Uses `semio_framework_hash::sha256_hex`.
- Go: `🧭️workspace-root/🐹️.go` gains `ResolveMachineState`, `ExportMachineState`; `📦️main/🐹️.go` calls it after the root is known. `🧪️tests/🏠️machine-state/🐹️.go` runs the vectors.
- mjs: no change. The mjs helpers read the declaration, which the entries export (the mjs install runs below the Go or door entry).
- Cargo: dashboard daemon `Cargo.toml` and `Cargo.lock` gain `semio-framework-hash` (the daemon includes `machine_state` by `#[path]`).

## Entries covered (resolve once, export before spawn)

- TS door `🚪️door/📜️script.ts` (already `machineStateDeclareV1`, now the shared resolution; unchanged file). It also covers the resident host, the graph service and its detached or launchd start, which run behind the door and receive the declaration through the allow-listed `SEMIO_*` environment.
- Go launcher `📦️main`: `ExportMachineState`.
- Rust `repo` CLI: `entrypoint::bind_repository` (`🧭️repo-cli/🚪️entrypoint/🦀️.rs`) calls `machine_state::export`. Without `--repo`, `main` (`⌨️cli/🚪️entrypoint/🦀️.rs`) calls `entrypoint::export_discovered_machine_state(cwd)`, which exports for the nearest checkout found by the new `semio_framework_repo_workspace::discover_repo_root` (`🏠️workspace/🦀️.rs`; `find_repo_root` now delegates to it). Outside any checkout nothing is exported.
- Rust dashboard daemon: `lifecycle::serve` calls `export`.
- Warden loop: `🛡️warden/⌨️main/🟦️.ts` declares before ports are built.
- Replica supervisor: `🔁️replica/📜️script.ts` declares right after the boot root is known.

## Not found or not changed

- No standalone graph-service main outside the door: found none.
- `🔁️replica/📜️script.ts` still spells `.cache/f/boot` in the checkout (boot stage, written by the boot installer); the declare only affects what its children resolve.
- TS readers of declaration only, left as they are by the rule: `📸️snapshot` (876, 41), `🦀️rust-change/🚦️gate`, host identity `hostEndpointsV1` and Rust `identity::runtime`. They follow the exported declaration.
- Not verified (no build allowed): `semio-framework-hash` as a daemon dependency (`Cargo.lock` hand edited, source-boundary budget of the daemon crate), the static machine-state import in the replica script (a failing import stops the daemon), Rust `std::env::set_var` (edition 2021, safe).

## Commands after the release

1. `repo land stage-check` is not assumed; use the usual overlay: `repo land` on stage `r` after `repo stage typecheck` and `repo stage test` for it.
2. `python3 -I 🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🧪️tests/🐍️protection.py` (run from the staged tree).
3. TS: `repo stage test` on `machine-state` (`🛡️protection.test.ts`, `🟦️.ts`, spelling) and `repo stage typecheck`.
4. Go: `repo run @semio-tech/repo-launcher-go:test`.
5. Rust: `repo run` the cargo tests of the repo-cli and dashboard daemon crates (`shared_machine_state_resolution_vectors`, `shared_machine_state_routing_vectors`); a non-`--locked` run refreshes `Cargo.lock` if the manual edit is off.
6. `repo land` of stage `r`.
