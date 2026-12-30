# 🧱️ Turn 15: four patches, the guarded cargo test, tool stand-ins (ab80760a, 23 Dec)

## Patches, apply in this order with `patch -p1` (from the checkout root, under the applying lock)

Recut on the live tree with turn 7. `git apply --check` passes for each; applied one after the other on a copy of the live files they give the same bytes as the rebase. Uncompiled.

| Patch in `ports/` | Files | Crates to check |
| --- | --- | --- |
| `cache-gc/native-removal-door.turn15.patch` | 41 | agent-sessions, compaction, replica-native, replica-supervisor, repo-cache-custody, repo-cargo-broker, repo-cargo-image-shards, repo-cargo-lanes, repo-cargo-seeded-lane, repo-cargo-unit-hashes, repo-cli, repo-installation, repo-workspace-cleanup, new repo-removal-door |
| `windows-short-root/windows-short-root.turn15.patch` | 40 | process-machine-state, repo-cli, checkout-snapshot-lease, repo-cache-gc-reader, repo-cache-status, repo-stage-lock, repo-doctor; data only: process-checkout-stamps, repo-dependency-facts, repo-native-tools, repo-tool-report, tool-registry, semio-plugin-describe-emitter |
| `cache-gc/adopted-booking.turn15.patch` | 6 | capacity-decision; data only: capacity-decision-protocol, capacity-ledger, capacity-run-admission, capacity-run-request, capacity-schema, repo-capacity-command, repo-cli, repo-cli-session-command, repo-fleet-status-reader-fleet, repo-mcp, repo-remote-cache-client, repo-remote-cache-status, repo-remote-execution-status, repo-scheduler-command, repo-scheduler-ticket |
| `cache-gc/warden-says-refused.turn15.patch` | 8 | repo-capacity-command, repo-disk-admission |

- `native-removal-door` adds a workspace member: update `Cargo.lock` offline before the first check.
- `warden-says-refused`: two hunks no longer matched because `reserveBytes` now follows `usefulBytes`; `refusedPasses` was inserted by hand in the policy and its schema.

## Guarded cargo build test (not run since the download repair; run in the build slot)

```sh
cd /Users/ueli/Documents/semio
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST"
bun="$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
sh "$T/one-at-a-time.sh" env -i PATH="$PATH" HOME="$HOME" SEMIO_LANGUAGE=en \
  RUSTUP_HOME="$HOME/.rustup" CARGO_HOME="$HOME/.cargo" RUSTUP_AUTO_INSTALL=0 \
  RUSTUP_DIST_SERVER=http://127.0.0.1:9 RUSTUP_UPDATE_ROOT=http://127.0.0.1:9 CARGO_NET_OFFLINE=true \
  HTTP_PROXY=http://127.0.0.1:9 HTTPS_PROXY=http://127.0.0.1:9 \
  "$bun" test --timeout 600000 "$PWD/🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/🟦️.ts" \
  -t "a build inside the snapshot compiles the captured bytes"
```

No network is reachable: rustup may not install (`RUSTUP_AUTO_INSTALL=0`) and its server is a closed local port; cargo is offline (variable, and `--offline` in the test); both proxies are a closed local port. The test refuses first, in both languages, when the pinned toolchain is missing. Probed earlier with an empty `RUSTUP_HOME`: with `0` "toolchain … is not installed" and no request, with `1` a refused connection to the closed port. The test "rustup asked for a toolchain that is not there refuses without asking the network" keeps that.

## npx, Playwright, Gradle (`🏠️home/🧪️tests/🟦️.ts`, 14 pass, 0 fail)

- npx: against a local stand-in registry it is asked without the seal; sealed it asks nothing and fails.
- Playwright: an explicit `install` asks a stand-in host without the seal; sealed it asks nothing, fails on the closed port and writes no browser. `PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD` alone does not stop an explicit install; `PLAYWRIGHT_DOWNLOAD_HOST` does.
- Gradle: the checkout has no wrapper, and the repo starts Gradle directly through `java`, which ignores `GRADLE_OPTS`. Added `JAVA_TOOL_OPTIONS` (same closed proxy) to the sealed test variables. Stubs prove both variables are handed on; no real JVM ran (this machine has none installed system-wide). Outside tests, downloads off sets `CARGO_NET_OFFLINE`, which makes the mobile build pass `--offline` and makes the JDK and Gradle provisioning refuse to download (read in the code, not run).
