# Node and Bazel pins on g1-server

## Findings

1. node 24.15.0 (`~/.local/bin/node` -> Homebrew) vs pin 24.22.3: `repo tools setup` refused on macOS/Linux ("installed by the bootstrap script, not by this command") because `setupToolsV1` treated `bootstrap-node` like `bootstrap` off Windows. A moved pin was therefore never upgraded by setup; only the bootstrap `node` command (relinks `~/.local/bin/node` to the pinned copy under `~/.local/share/semio/node/v<pin>`) did it.
2. bazel 8.4.2 missing: nothing was wrong in the installer; `tools setup bazel` simply had not run on this host. It installs into `.cache/b/t/m/bazel/bin/<id>/bazel` and verifies.
3. tectonic 0.16.9 (a third red row) turned ok after the same run (verification hook).

## Fix

- `🧰️tool-setup/🟦️.ts`: only `bootstrap` rows are refused; `bootstrap-node` is provisioned.
- `🧰️tool-setup/⌨️command/🟦️.ts`: provisioning `bootstrap-node` on non-Windows runs `bash <bootstrap 🐚️.sh> node` (Windows keeps the PowerShell script).
- Test "skips what matches, reports the bootstrap tools..." now uses `rustup` as the bootstrap tool.

## Result

`repo tools verify` exited 0 with node 24.22.3, bazel 8.4.2, tectonic 0.16.9 all ok. Node was provisioned with `bash .../🐚️.sh node` (the repo path was busy with sealed promotion), bazel with `repo tools setup bazel`.

## Workers

`repo blocker list` has no node/bazel pin blockers. Worker readiness maps `bootstrap-node` to `bootstrap` (sidecar ready), so workers keep getting node from the bootstrap run; the setup change reaches them only through manual `repo tools setup`.
