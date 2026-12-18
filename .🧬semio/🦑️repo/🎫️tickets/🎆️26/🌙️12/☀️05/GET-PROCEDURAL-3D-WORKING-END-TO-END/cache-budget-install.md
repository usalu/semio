# Cache Budget Install Investigation

The closed budget schema omitted fields still used by the authored image policy, while the policy lacked the new host floor, native budget, and lane budget. The schema and policy were reconciled. The production reader accepted the policy and the existing floor suite passed 7 tests and 105 assertions with its Python and Ajv oracles.

Install run 20261216T225436632Z-38484-dhielm passed the budget guard but failed with ENOENT on .cache/b/l/fixed.dir. Fault f5e7d518 identifies fixedPersistentState. The active leases partition contains fixed.dmg and image.json; current fixedPlatformV1 selects only the directory backend. Doctor storage dry-run reports healthy. The supported inactive reset profiles exclude leases and their reset first opens leases, so that path cannot repair this state. No live lease partition was moved or modified.

## Browser Prerequisite

With `SEMIO_MACHINE_STATE_DIRECTORY=/Users/ueli/Library/Caches/semio/state/3f08bbea`, `repo tools verify chromium` passed: pinned and found revision 1248 at `.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright/chromium-1248`. The registry supplies `repo tools setup toolchains chromium` when provisioning is needed; no browser installation was necessary.

## Directory Custody Compilation

Removed the obsolete mounted graph attachment and selected the existing directory attachment while preserving identity, lease, journal and receipt checks. Switched compiler partition lookup to `RepositoryBudget::partition_directories()` and removed obsolete mounted backend matches from cache task status. Structural verification passed; the official isolated reinstall provides the native compiler check.

A later shared-tree update reintroduced the mounted request variant while its observer and provider remained directory-only. The variant and branches were removed again after rechecking the live provider and callers. Pinned rustfmt parse `20261217T003544148Z-29229-itfeeg` passed; a compiler check remains pending.

## Flow List Lock

The direct `repo cargo` lock regeneration was refused because the installed repo binary has a stale tool-registry contract. The Flow list, Generation2D and Generation3D locks were corrected against their current manifests, then each was refreshed through `repo capacity run --memory=256 --jobs=1 -- repo tools exec cargo -- update --workspace --offline` and verified with the same command plus `--locked`. All three locked checks succeeded without changing external selections.

Each resolver and recheck used `SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off SEMIO_MACHINE_STATE_DIRECTORY=/Users/ueli/Library/Caches/semio/state/3f08bbea` and this command template, with `--locked` inserted immediately after `--workspace` for the recheck:

```text
repo capacity run --memory=256 --jobs=1 -- repo tools exec cargo -- update --workspace --offline --manifest-path '<manifest>'
```

| Manifest | Resolver receipt | Locked recheck receipt |
| --- | --- | --- |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📃️list/Cargo.toml` | Exit 0; locking 0; 102 unchanged | Exit 0; locking 0; 102 unchanged |
| `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.toml` | Exit 0; locking 3; 64 unchanged | Exit 0; locking 0; 64 unchanged |
| `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml` | Exit 0; locking 2; 95 unchanged | Exit 0; locking 0; 95 unchanged |

The Generation2D resolver added `semio-plugin-decl-original-read`, `semio-s-artifact-stdio-semio-drawing-svg-export`, and `semio-s-artifact-stdio-xml-snapshot-writer`. Generation3D added the first and last of those. The native capacity commands did not print run IDs; the exit codes and Cargo output above are their observed receipts.

## Flow Extension Locks

The same environment and resolver template were applied to `✏️s/🔌️plugins/🌊️flow/🧩️extensions/<owner>/Cargo.toml`, for owners `🏗️bim`, `📐️brep`, `📖️dictionary`, `🖍️draw`, and `🧠️logic`. Each initial `--locked --offline` check exited 101 because its lock required an update. Each subsequent `--workspace --offline` refresh exited 0, followed by a successful exit 0 with `--workspace --locked --offline`. Cargo reported locking 0 packages for every refresh and recheck; BRep reported 50 unchanged dependencies and the other four reported 102 each. These native capacity commands did not print run IDs.

## Terminal Action Protocol

The terminal session handler now constructs the current incarnation-bound `TaskAction` using `SessionInfo::task_action`, handles accepted and refused results, and retains the existing queued stop handling. Terminal unit coverage checks all three action envelopes. A lightweight Ajv check (`20261217T002628361Z-20666-w1061z`) accepted restart, stop and kill and rejected empty incarnations. The Rust test has not yet been compiled or run; no dashboard was launched.

Pinned `nightly-2026-07-20 rustfmt --emit stdout --edition 2021 --config skip_children=true` parsed both edited Rust files with exit 0. `repo limits` against the exact terminal-core manifest found one unrelated stale root Cargo.lock edge from job-context-step to the retired decoding package; the installer owns that lock refresh.

## Host Capacity Policy

The shared tree reintroduced `hostCapacity.attaches`, which the closed host-capacity schema rejects and no production policy consumer reads. The option was removed. The isolated lightweight loader probe `20261217T003718021Z-30334-irx4j9` exited 0 without the prior fallback warning.

The field reappeared at 00:43 UTC and blocked the warm browser run at catalog loading. The schema still rejected it and the host-capacity implementation still had no consumer, so it was removed again. Isolated loader probe `20261217T004459047Z-36256-cz9lmb` passed without fallback. The local replica adopt journal showed only an older overwrite, not a contemporaneous origin, so the writer was not identified.

## Native CLI Lane Admission

The task-cache selector now uses its current one-argument contract. Lane placement retains the last published disk floor, uses the more conservative of current volume and published free bytes, and fails closed if a known floor has no free-space observation. Focused Rust cases cover these decisions. Pinned rustfmt parse `20261217T010323335Z-57035-she3b9` succeeded; compilation and the Rust tests remain pending.
