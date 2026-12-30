# 📥️ The download gate (rule: `../../download-rule.md`)

Gate: `📚️library/🏗️build/📥️downloads` (schema, texts in English and German, cases against a package server on localhost: fetched, missing, wrong hash, cancelled, offline; read-only operations).

## Led through the gate

| Site | Behaviour |
| --- | --- |
| `ensureBuildEnvironmentV1` install step (root command gate, task dependencies, `dependencies ensure`) | announces `bun.lock`/`uv.lock`; refuses while off |
| `dependencies sync`, `dependencies lock`, the Python repair after `ensure` | refuses while off |
| `cache ledger` | installs nothing (refusing installer, `command.query-never-installs`) |
| `tools setup` | while off: verifies, then names every missing tool and refuses |
| `pinnedFetchV1` upstream (every pinned artifact that uses it, Binaryen included) | announces url and size; refuses while off; a cache hit still works |
| Binaryen | `fetchLockedV1`: locked size and sha256 |
| `dev mcp inspector …` | `bun x --no-install`, version 2.19.0: never downloads |
| `repo debugger setup` (turn 12) | system packages: confirmation; refused while off |
| `repo --offline`, `SEMIO_REPO_DOWNLOADS=off` in the entrypoint (turn 12, `wire.py`) | exports `CARGO_NET_OFFLINE` and `UV_OFFLINE` to every child |

## Trace of the remaining sites

Paths below `📚️library/⚡️caching/🚀️bootstrap` unless named otherwise. "Patch" means `rest-of-gate.py` (not applied).

| Site | Source and version | Hash check | Switch |
| --- | --- | --- | --- |
| native bootstrap `sh`/`ps1`: Node, uv, rustup, Zig, dotnet-install script, MSVC bootstrapper | pinned URLs in `🔩️native/🥾️bootstrap/🧬️schema` | sha256 | patch |
| same: .NET SDK fetched by dotnet-install | builds.dotnet.microsoft.com, SDK version pinned | **none of ours** | patch |
| same: apt/dnf/pacman/zypper, Homebrew, winget | system repositories, mostly floating | package manager's | patch, plus confirmation |
| same: `uv tool install/upgrade` (ps1) | PyPI, **floating** | uv's | patch, plus confirmation |
| same: MSVC components installed by the pinned bootstrapper | Microsoft, release pinned | installer's | patch (bootstrapper download) |
| `🗺️topology/🥾️provision/🐚️.sh`: avahi, NFS, OpenSSH | system repositories, floating | package manager's | patch (a person starts `provision` as root) |
| Rustup bootstrap | pinned | sha256 | gated by `pinnedFetchV1` |
| Rustup distribution manifest and its `.sha256` when no manifest pin exists | static.rust-lang.org, dated channel | **same-server checksum only** | patch |
| Rustup toolchain archives | static.rust-lang.org | manifest digest | gated by `pinnedFetchV1` when pinned; patch at install |
| `rustup toolchain install` | pinned channel | rustup's | patch |
| Bun runtime | GitHub release, pinned | size and sha256 | gated by `pinnedFetchV1` |
| Bazel | GitHub release, pinned | size and sha256 | gated by `pinnedFetchV1`; own offline input |
| Nx packages | registry.npmjs.org, lock | lock integrity | own offline input; patch: visible fetch for `--tool=nx` instead of the refusal, reads still refuse |
| pinned native tools (`🛠️tools/🧰️native`) | pinned | size and sha256 | gated by `pinnedFetchV1` |
| Binaryen | pinned | size and sha256 | gated (in the tree) |
| Fleet crates | group store or fleet cache server, `Cargo.lock` | sha256 | patch: no remote while off (local store stays) |
| Fleet Python install pack | same, `uv.lock` | sha256 and publisher signature | patch (same context) |
| `🛰️fleet-fetch/🧰️setup` install projection | same | projection sha256 | patch (same context) |
| Cargo fetch from any route | crates.io, `Cargo.lock` | cargo's | turn 12: entrypoint exports `CARGO_NET_OFFLINE` |
| devcontainer image | base image by digest; Node with sha256; apt floating; features by major tag, **not by digest** | partial | patch: build refuses while off; features are fetched by the devcontainer CLI before any of our code |
| journey driver | requests localhost only | n/a | nothing to do |
| Android | no Gradle or manifest file in the tree | n/a | nothing to do |

## Decisions (coordinator, applied in the patch)

- Unattended starts confirm in the versioned file, with the package list beside it: devcontainer compose environment, both devcontainer CI actions, fleet provisioning (`sh` and `ps1`). Everything else asks. Variables: `SEMIO_SYSTEM_PACKAGES=confirmed`, `SEMIO_UNVERIFIED_DOWNLOADS=confirmed`.
- Downloads without our hash need confirmation and say "not verified" (`confirmUnverifiedDownloadV1`, `confirm_unverified`, `Confirm-Unverified`).
- `🔁️source-change`: the test is corrected.

## Hash missing (add at the next lock update)

- .NET SDK archives (bootstrap `sh`/`ps1`, `tools setup` dotnet row).
- Devcontainer features in `.devcontainer/devcontainer.json`: pinned by major tag only. They are fetched by the devcontainer CLI before our code, so the gate cannot ask; opening the container is the confirmation.
- Rustup: a nightly without `distributionManifestSha256` (the present one, 2026-07-20, has it). The shell bootstrap's `rustup toolchain install` checks rustup's own hashes, not ours, even when the pin exists.

## To lock at the next lock update

- `@modelcontextprotocol/inspector@2.19.0` (package.json and bun.lock). Until then `dev mcp inspector` names the command a person runs.

## Unchecked

- The `ps1` changes (no PowerShell here).

## Test results after the TypeScript part was applied (22 Dec, through `one-at-a-time.sh`, network blocked)

Green: download gate 11/11, Nx consent 3/3, Nx resolve 1/1, tool setup 28/28, tool setup command 10/10, fleet fetch 8/8, work claim 8/8, fleet setup 13/13, Binaryen redirect 2/2, source change 2/2, Rustup bootstrap 2/2, repair 3/3, adoption 4/4, bootstrap closure 6/6.

Red, with the same counts and messages when the bootstrap, fleet-fetch and Rustup sources are loaded as before the gate (`before-gate.ts`, in memory):

| Test | Result | Message |
| --- | --- | --- |
| bootstrap `🧪️tests/🟦️.ts` | 3 pass, 2 fail | Original parent Script process invocation required |
| install-capacity `🟦️.test.ts` | 2 pass, 1 fail | Live dependency installation capacity required |
| graph input stamps | 21 pass, 1 fail | graph host list shorter than expected |
| Rustup `🧪️tests/🟦️.ts` (not listed before) | 19 pass, 2 fail | Original parent Script process invocation required |

Also red, not compared: Nx activation 3 pass, 2 fail (same invocation message; its sources are not mine).

## Order after "install captured"

1. `python3 -I rest-of-gate.py --check --typescript`, then `--typescript` without `--check` (16 files). Run the gate, consent, tool setup, fleet fetch, rustup, source-change and bootstrap tests. A tool setup case that installs .NET with a fake port will need the confirmation in its environment.
2. Compare the three red tests (bootstrap `🧪️tests/🟦️.ts`, install-capacity, graph input stamps) with scratch copies of the state before the download gate.
3. Turn 12, then `rest-of-gate.py` without `--typescript` (bootstrap scripts, devcontainer, CI actions, provisioning).

`restarts` moved into the `preparation` object in uncommitted work (HEAD still has `requestedScope,left-1)`); by the dated notes and untracked tests it belongs to the parser-preparation work of 20/21 Dec.
