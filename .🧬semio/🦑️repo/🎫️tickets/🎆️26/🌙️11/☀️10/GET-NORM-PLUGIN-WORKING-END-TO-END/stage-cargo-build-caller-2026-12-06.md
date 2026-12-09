# repo stage cargo: "Original Repo build caller required"

## Cause
- Throw site: `readOwnedBuildInvocationV1` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🪪️owned/🟦️.ts`. It requires `sameWorkspaceCheckoutV1(capabilities, root)`: the root the nested `repo cargo` resolves must be the checkout the original caller envelope names.
- `stageCargoIngressV1` (`🚉️land/🎭️stage-run/🦀️cargo/🟦️.ts`) spawned `repo cargo` with `cwd=<overlay>` and the outer process environment, which carries the outer `repo stage` caller envelope (workspaceRoot = live checkout). The nested repo resolved the overlay as its root, so the envelope did not match and the kernel refused before any compiler output. Plain `repo cargo` has no foreign envelope; `repo stage lock` shares the same ingress and had the same defect.
- `repo land check` avoids this: its Rust gate (`🦀️rust-change/🚦️gate`, `rustDoorV1`, `rustDoorArgumentsV1`) starts `repo` from the live door (cwd = live root, `SEMIO_WORKSPACE_ROOT` = live root) and names the overlay through an absolute `--manifest-path`.

## Fix
In `🚉️land/🎭️stage-run/🦀️cargo/🟦️.ts`:
- `StageCargoRunV1` gains `root` (the live checkout); `stageCargoV1` and `🔒️lock/🟦️.ts` pass `request.root`.
- New `stageCargoSpawnV1`: uses `rustDoorV1`; with the live door it spawns from the live root with `SEMIO_WORKSPACE_ROOT`/`SEMIO_MACHINE_STATE_DIRECTORY` as the land gate does. Only without a sealed implementation store (or `SEMIO_LAND_RUST_DOOR=overlay`) it boots cold inside the overlay as before.
- New `stageCargoArgumentsV1`: a relative `--manifest-path` (separate or `=` form) is made absolute into the overlay; without one the overlay `Cargo.toml` is named before a cargo-level `--`. This also covers the `stage lock` arguments.

## Regression test
`🚉️land/🎭️stage-run/🦀️cargo/🧪️tests/🟦️.ts`, last test: the live door starts from the checkout root with `SEMIO_WORKSPACE_ROOT` = root and overlay manifest path; the overlay door (forced) keeps cwd = overlay. Passes with the pinned bun (`bun test ./🟦️.ts -t "live door"`).

## Verification
- Sealed door promoted with `SEMIO_REPO_SEAL=promote repo` (ended `Sealed snapshot dcd03aad1fb1 (promoted)`).
- Pre-existing, unrelated: `🔒️lock/🧪️tests` fail 6 of 13 here because rustup has no default toolchain in this shell (`rustup could not choose a version of cargo`); they call real cargo.
- Live check: stage of `Cargo.toml` created in `🗑️generated/stage-fix/s`; `repo stage cargo … -- --version` was started with `--version` only (no compile) and was still building the overlay at report time. Because `HOLD-HEAVY` existed, no `check -p <crate>` was run. After the file is gone run: `repo stage cargo <stage> --store=shared --configuration=prototype -- check -p <crate>`.
- `🗑️generated/stage-fix/` is mine; delete it when finished.

## Live result (update)
The `--version` stage run finished after 414.9 s. It no longer fails with "Original Repo build caller required". It was refused by the Cargo allowlist (first argument must be build, check, test, ...), which is expected for `--version`, and shows the nested `repo cargo` now passes the caller check. A real `check -p <crate>` is still to run once `HOLD-HEAVY` is gone.

## Follow-up 2026-12-07: inner errors swallowed
Findings (window2 `sc5.log`): the inner `repo cargo` inherited `SEMIO_RUN_ID`/`SEMIO_RUN_DIRECTORY` of the stage, so the launcher (`run-record` `Run::inherited`) opened no run of its own; the wrapper's `output.log` stays empty because only the wrapper process's own writes are teed. The failure tail was the last 40 output lines, i.e. `[script]`/`remains active` heartbeats, and a signal or exit without a diagnostic printed nothing about how the inner ended.
Fix (`🚉️land/🎭️stage-run/🦀️cargo/🟦️.ts`, schema `🧬️schema/🔣️.json` Cargo `noise`/`runLine`/`runVariables`, texts `cargo.status|signal|silent|run` en/de):
- `stageCargoOwnRunV1` strips the run variables for the inner call, so it opens its own run in `.cache/f/runs`; its `Run <id>: ... in <path>` line is streamed and named again in the failure lines.
- `stageCargoFailureLinesV1`: failure lines start with the exit status or signal, the inner run log path, a note when the inner printed no diagnostic, then the last 40 lines without heartbeat/capacity-wait noise.
- Ingress outcome now carries `signal`.
Tests (`🦀️cargo/🧪️tests/🟦️.ts`): failing inner output shows its error, file position and run path in en and de, no heartbeat; killed inner names the signal; run variables not inherited. Pass with pinned bun.
Promoted (`Sealed snapshot d7bf7233be45`). Live repro (`check -p no-such-crate-xyz`) was still queued behind host capacity; log at `🗑️generated/stage-fix/repro.log`.

## Follow-up 2026-12-07: "Cargo workspace path escapes repository" for the overlay root manifest
Cause (by code reading, not yet by a green end-to-end run): the failure comes in `cargo:build-entry`, after preparation. `withRepositoryCargoConfigurationV1` (`⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/⚙️configuration/🟦️.ts`) chooses the root it reads the manifest from with `sourceRootOfV1`, which knew only the snapshot lane. For a manifest inside the overlay (`--manifest-path <overlay>/Cargo.toml`) it fell back to the live workspace, so `withCargoWorkspaceSelectionV1(live, <overlay>/Cargo.toml)` saw an absolute path outside the root: "Cargo workspace path escapes repository". `SEMIO_LAND_OVERLAY_ROOT` was honoured only by `cargoManifestRelativeV1`.
Fix: `sourceRootOfV1` now also returns the overlay (`SEMIO_LAND_OVERLAY_ROOT`) for manifests inside it, exact path containment, never for other manifests. Test vector added in `…/⚙️configuration/🧪️tests/🧭️source-root/🟦️.ts` (root manifest, nested manifest, sibling `st-agent-10`, live, lane precedence); 5 tests pass. Promoted (sealed `a6b39e7db37a`).
Not verified: two direct `repo cargo … --manifest-path <overlay>/Cargo.toml` repros on overlay `st-agent-49680f` were killed (exit 137) while waiting for memory capacity (host swap crowded) before reaching the build entry. `repositoryCargoConfigurationPathV1` still names the live `.cargo/config.toml` for overlay manifests, which matches the live `compilerConfiguration` of the storage admission; if the run still refuses with "Cargo configuration belongs to original repository admission", that pair is the next place.
