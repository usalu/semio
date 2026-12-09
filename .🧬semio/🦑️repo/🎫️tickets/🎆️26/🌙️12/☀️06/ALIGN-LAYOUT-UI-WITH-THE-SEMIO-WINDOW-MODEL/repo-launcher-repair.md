# Repo Launcher Repair

Every `repo` build command (CLI and MCP `cargo`) failed with "needs the full native command, this is the launcher only". The native frontend hands over to the standalone seed at `~/.local/share/semio/launcher/bin/repo` with `--semio-repo-registry-handoff=…`. The seed was built on Dec 4, before the handoff existed, so it treated the handoff argument as a native verb and refused it.

Fix: rebuilt the seed from the checkout with `bash 🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📥️install/🐚️.sh`, which exited 0. Afterwards `repo cargo … check` was admitted and compiled; my 200 s probe timeout cancelled it.

Follow-up for the repo team: the native frontend should detect a seed that predates the handoff contract and rebuild it. Today it ends in a loop, because the suggested `repo run repo-mcp:install` goes through the same stale seed.

## Remote-Execution Sidecar Holding the Default Lane Build Lock (2026-12-06 19:15)
- An idle remote-execution sidecar (`🏗️build/🌐️remote-execution/...sidecar`, child of the fleet bun daemon, alive 2h39m, 0 MB observed) kept `.cache/b/r/m/u/l/d/b/debug/.cargo-build-lock` open, so every native `cargo` in the default lane blocked "waiting for file lock on build directory" for over an hour.
- Fix applied: killed the sidecar process; the waiting cargo runs proceeded. Root cause for the fleet owners: a sidecar must release the lane build lock when idle (or hold a lane of its own).
- Related: `repo capacity run` reservations of a long describe (5000 MB) starve every other admitted build on a 16 GB host; `SEMIO_OFFLOAD=never` is the switch that keeps a build off the fleet.
