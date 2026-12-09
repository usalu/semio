# Repo verification tooling: root causes and fixes (2026-12-06)

## 1. `repo run` / graph service: "exact managed workspace Source binding required"

- Cause: the launchd job of the graph service runs the retained launcher seed `~/.local/share/semio/launcher/bin/repo` (built 2026-11-29). Its workspace classifier predates the neutral dependency-consumer receipts, so every new service instance died at start with that message (`host-<id>.log`), and every `repo run`, `run-many`, `affected` and snapshot runner child failed with "the graph service ended while it started". `~/.local/bin/repo` (rebuilt 2026-12-06) was current, which hid the problem for `repo service host status` run from a shell.
- Fix: rebuilt the seed from the checkout with the framework installer (`bash 🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📥️install/🐚️.sh`, default destination). `~/.local/share/semio/launcher/bin/repo repo service host status` answers again and a new service starts. macOS asks once more for the Documents consent because the launcher bytes changed (the service runs under the calling app meanwhile).
- Same cause for the unit-cache tests `snapshot-roots` and `cross-root` under `repo test-file` (their runner child entered the stale launcher).
- Remaining hazard (not code): peers promote the sealed implementation while their edits are half done (`memorySafetyActiveV1` twice, `firstConflictStreamV1`); a promoted broken snapshot starves every command until the next promotion (`SEMIO_REPO_SEAL=promote`) and a service restart (`repo service host stop`).

## 2. `repo cargo --manifest-path <plugin>/Cargo.toml`: "Cargo workspace path escapes repository"

- Cause: a `repo cargo` command runs in a snapshot lane (`~/.l/<id>/s/<lane>`) whose working directory is the lane, while the sealed implementation keeps the original checkout as `workspace`. `cargoWorkspacePreparationInvocationV1` resolved the relative manifest against the lane working directory and took it relative to the original checkout: `../../.l/3f08/s/repo/✏️s/...` (fault detail `SEMIO_FAULT_DETAIL=1`, frame `physicalPlan` from `launcher.ts` `cargo.body.prepare`).
- Fix: `cargoManifestRelativeV1(root, manifest, environment)` in `🗂️workspaces/🦀️cargo/🟦️.ts` makes a manifest inside the lane relative to its lane (the lane holds the same tree). The lane root comes from the new `📸️snapshot/🪞️lane-root/🟦️.ts` (`snapshotLaneRootOfV1`, read from the receipt variable the snapshot door binds).
- Tests: `🗂️workspaces/🦀️cargo/🧪️tests/🪞️lane-manifest/` (language-agnostic vectors `🔣️.json`, TypeScript check, independent Python oracle `🐍️.py`).

## 3. `repo test-rust` did not find the sourcing extension crates

- Cause: discovery ran `cargo metadata` of the root workspace only; the extensions (`✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/*`) are nested workspaces.
- Fix: for a path whose crate the root workspace does not hold, `testRustWorkspacesV1` (pure, `🏗️build/🦀️test-rust/🟦️.ts`) names the owning nested workspaces from the Rust ownership graph (`rustReadCratesV1`), the command describes each with `--manifest-path`, packages carry their `workspace`, and the merge group includes the workspaces so requests of different workspaces never merge. The `repo cargo -p` call already selects the owning manifest.
- Tests: new `workspaces` vectors in `🧪️tests/🔣️.json` (schema, TypeScript, Python oracle) and a merge-group test.

## 4. Read-only manifest queries wait for the exclusive Cargo preparation

- `repo cargo -- metadata --no-deps` took 9+ minutes because it queued behind the exclusive `cargo-preparation` lease of a peer. `cargoManifestQueryInvocationV1` (`metadata --no-deps`) now returns before any owner preparation, like the lock-only commands.
- Not done: scoping the workspace-wide preparation itself to the selected closure and per-workspace leases (separate ticket; large change in `🛠️preparation`).

## 5. `repo run` graph read in a snapshot: root `🧪️tests` missing

- `📸️snapshot/🔣️.json` `roots` lacked the repository-level `🧪️tests` directory, which the sourcing plugin tests import (`../../..../🧪️tests/🗿️artifact-runner/🟦️.ts`), so the project graph could not be read from the lane. Added to `roots`.

## 6. `repo test-file`: "Vitest config ... not loadable"

- Cause 1: the captured Bun loader (`📥️source/🔏️closure/🍞️bun/🟦️.ts`) refused an import with no importer for a file inside an installed package (`vite/misc/false.js`, reached through vite's `#module-sync-enabled` subpath import). Installed package roots that were resolved through an owner are now trusted for importer-less absolute resolutions.
- Cause 2: tsconfck resolves `extends` through a resolver whose importer is the `tsconfig.json` itself; the loader refused it as an uncaptured import. A `.json` importer cannot execute code, so it now resolves natively.
- Diagnostics: the refusal reason now lists the cause chain (`testFileVitestReasonV1`), which is how cause 2 became visible.

## 7. Further lane/live mismatch in the Cargo configuration

`sourceRootOfV1` (`⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/⚙️configuration/🟦️.ts`) now falls back to the snapshot lane of the environment when the request names no source root, so the workspace selection reads the lane manifest against the lane.

## Verification status

| Check | Result |
| --- | --- |
| `repo test-file` native-build test | 1 pass (ran remotely and locally) |
| `repo test-file` lane-manifest, test-rust (14 tests incl. Python oracle) | pass |
| `repo test-file` snapshot-roots, cross-root | harness runs now; 2 product failures remain (unit-cache keys differ per checkout root; also fail with plain `bun test` on the live tree) |
| `repo cargo -- check --manifest-path ...🪟️windows/Cargo.toml --lib` | passes lane/manifest preparation and compiles the framework dependency closure; two cold runs ended by my 1500 s timeout and by the host warden (memory level danger, exit 137), no compiler error seen |
| `repo run @semio-tech/sourcing-extension-windows-rust:test`, Beams, Slabs, curation domain tests | not completed: the graph read is cold after every promotion (25+ min, one run timed out at 1700 s); repeat after the machine is quiet |
| Cargo.lock regeneration for the new crates | not reached (no lock error surfaced before compilation was cut off) |

## Open

- Each `SEMIO_REPO_SEAL=promote` by any agent moves the implementation digest and restarts the cold graph read; peers' half-edited files (warden, observation) blocked promotion several times.
- Workspace-wide Cargo preparation scoping, per-workspace leases and memoization (coordinator request) are not done; only `metadata --no-deps` bypasses it.
- The Rust mirror of the `workspaces` vectors in `🏗️build/🦀️test-rust/🦀️.rs` is missing (TypeScript and Python oracle agree).
