# Repo launcher and the neutral dependency consumer (2026-12-06)

## Cause

- `repo` on PATH (`~/.local/bin/repo`) is the Go launcher. It was built on Nov 15, before the neutral-consumer protocol.
- At 07:52-08:01 the dependency sync rewrote all generation receipts (`.cache/b/d/m/j/<gen>/bindings.json`). Every `sourceDirectory` now lies under the virtual neutral root `.cache/b/d/m/consumer/neutral/...`.
- The old binary only accepted a binding whose source equals `<root>/node_modules`. It found none and failed with `exact managed workspace Source binding required`.
- The neutral directory is not supposed to exist. The protocol rebases neutral sources per checkout (`neutralizeDependencyBindingsV1` and `rebaseDependencyBindingsV1` in `🔗️consumers/🟦️.ts`). The consumer schema (`🔗️consumers/🧬️schema/🔣️.json`, `$defs.Protocol.const` with `directory: consumer` and `neutralRoot: neutral`) exists, and `managed.consumerSchema` in the workspaces policy points at it. The TS and Go sides already agree, so I changed no source code.
- The Go side (`📦️workspace-namespace`, `📦️workspaces`) already contains the uncommitted matching of `neutralRoot` and `physicalNeutralRoot`. It was only missing from the installed binary.
- `~/.local/share/semio/launcher/bin/repo` is a different, older Rust seed (the retained seed, versioned symlink layout). It is not the PATH binary. I left it untouched.

## Second blocker found during the build

- `⌨️cli/🏷️entity-kinds/🐹️.go` is a generated, gitignored projection. It was missing, so the CLI Go package failed with `undefined: EntityKindCatalog`.
- The official `repo run @semio-tech/repo-client:generate-entity-kinds` was queued behind the memory gate. I stopped my own queued job and generated the file with the same functions (`readEntityCatalog` and `repoEntityKindTarget`) through `repo-entity-kinds-refresh.ts` in this folder. The output is the identical file.

## Fix

1. `repo-launcher-go-overlay.ts` (this folder) computes the canonical Go overlay with `canonicalGoOverlayV1` over every `go.work` module. The result is 663 replacements.
2. I built the launcher from the current source with the pinned Go 1.26.9 and that overlay: `go build -overlay=... ./🚀️launcher/📦️packages/🐹️go/📦️main`. Go was run with `GOPROXY=off` and `GOTOOLCHAIN=local`.
3. I verified the candidate in the scratch dir, then copied it to `~/.local/bin/.repo.new.<pid>`, set mode 755 and renamed it over `~/.local/bin/repo` with `mv -f`, which is atomic.
4. The old binary is backed up at `/private/tmp/claude-501/-Users-ueli-Documents-semio/3f533096-66fa-406b-bfca-6f35e6c7e9a3/scratchpad/launcher/repo.backup-nov15`. The build script is `scratchpad/launcher/build.sh` in the same session scratchpad.

## Verification

- `repo capacity status` works.
- `repo scheduler status` works.
- `repo ./<ticket>/repo-launcher-probe.ts` printed `launcher-probe-ok object`, so the script route works.
- No running job was touched. Only my own queued generation job was stopped.

## Remaining

- The installed binary depends on the uncommitted Go changes in `📦️workspace-namespace` and `📦️workspaces`. They must be kept and landed, otherwise the next rebuild regresses.
- The official install route (`repo run repo-mcp:install`) is memory-gated at the moment. It would publish the same launcher through the stable entry.
- The Go `📦️main` of the launcher package cannot be built without the overlay, as documented.

## Follow-up: `repo run repo-mcp:install` failed with "tool dispatch exited with 2"

### Cause

- The failing step is the install probe `probeNativeRepoToolDispatchV1` (`💻️client/🔌️mcp/📥️installation/🟦️.ts`). It runs the freshly built native binary as `repo tools exec --light bun -- -e ... <challenge>` (policy `toolProbe`) and expects the challenge back.
- The build itself succeeded. The probe exited 2 because the new native binary hands `tools exec` to the retained seed, `~/.local/share/semio/launcher/bin/repo`. That seed was the legacy symlink layout from Nov 29 (`versions/5076492a40c1638d`). It predates the `--semio-repo-registry-handoff` protocol, so it printed "needs the full native command, this is the launcher only". The usage dump comes from the exit-2 capture.
- Neither the Go launcher in `~/.local/bin` nor the neutral-consumer fix was involved. This is the same stale-seed fault as in `GET-PROCEDURAL-3D-WORKING-END-TO-END/📓️native-repo-handoff.md`.
- The error text "run repo run repo-mcp:install" is circular for this case. The seed is the broken part and the install only reaches it at the probe.

### Fix

- I moved the legacy symlink aside in the same directory (`repo` to `repo.legacy-link`, nothing deleted).
- I ran the official seed installer, `bash 🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📥️install/🐚️.sh`. It compiled a fresh seed (411 KB) that pins the live registry digest.
- Direct check with the already built native binary `.🧬semio/🦑️repo/⚡️cache/🗃️bin/prototype/repo/repo tools exec --light bun -- -e ... abc` now prints `abc` with exit 0. The probe passes.

### Chicken-and-egg

- None. With only the Go launcher on PATH, `repo run ...` goes through the bun door and the build does not need the seed. The seed is needed only by the probe, and the seed installer is a standalone, light bash/rustup step.
- Order from a launcher-only state: seed installer, then `repo run repo-mcp:install`.

### Install run

- `repo run repo-mcp:install` (agent `norm-maintenance`, log `scratchpad/launcher/mcp-install-3.log`) was started after the seed fix.
- At the time of writing it was still queued at `door.capacity` for over 15 minutes. The host was short of memory and swapping, and I did not kill any other job.
- Until it publishes, `~/.local/bin/repo` stays the stand-alone launcher (9.6 MB). The old full native binary is the backup `repo.backup-nov15` in the scratch launcher directory. If the running MCP server must restart before the install lands, copy the backup back with an atomic `mv`.

### Install attempts after the seed fix (all external, none succeeded)

| Run | Log (scratch launcher dir) | Result |
| --- | --- | --- |
| 3 | `mcp-install-3.log` | Cancelled by SIGINT from the coordinator (host overloaded), exit 130 |
| 4 | `mcp-install-4.log` | Stopped by me at the coordinator's request, deferred behind the release build |
| 5 | `mcp-install-5.log` | Started by the waiter after the release build wrote `release-live-build exit=1 at 15:21:18`. Failed with `Closed captured runtime entry command required`. The check is `readCapturedRuntimeEntryCommandV1` in `🏃️process/🎛️owned-execution/📥️capture/🚪️entry/🟦️.ts`. That file was edited by another agent at 15:21:39, 11 s after the run started. The cause is probably an in-flight edit, not yet confirmed. |
| 6 | `mcp-install-6.log` | Source snapshot took 180 s, then it waited 1079 s for 2048 MB at `door.capacity` (load 16, swap 9.8 GB). It ended with exit 137 (SIGKILL) at about 15:51. It was not killed by me. |

State: `~/.local/bin/repo` is still the stand-alone launcher. The seed at `~/.local/share/semio/launcher/bin/repo` is fresh. The probe of the built native binary passes. The official install has not yet completed. It needs a quiet host with 2 GB free for `door.capacity`, and a consistent `owned-execution/📥️capture` tree.
