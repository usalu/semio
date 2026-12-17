# Registry handoff refusal on g1-m17 (native stage)

## What `handoff::verify` checks
The launcher seed (`🚀️launcher/📥️install/🤝️handoff/🦀️.rs`) accepts a handoff only if the frontend's sha256 equals the physical registry bytes (same checkout, same file) and those bytes project to the authority digest baked in at build time (`contract`, `selected`, `runtimes`, `implementation.entries`). Texts and policy edits never invalidate it; a changed runtime pin or entry does.

## Root cause
Two binaries exist: the installed native frontend (`~/.local/bin/repo`, generation store) and the published launcher (`$XDG_DATA_HOME/semio/launcher/bin/repo`), to which the frontend hands every build verb. The bootstrap `ensure_launcher` reused the frontend and probed staleness with `repo <handoff-flag> --help`. The frontend answers that itself ("unknown flag"), never reaching the launcher, so the stale-launcher probe was blind. The published launcher is only replaced by `bootstrap launcher` (provisioning), never by the generation install, so after today's runtime registry change it kept refusing: `dependencies ensure` / `run repo-mcp:install` died with exit 2, on every retry (deadlock).

## Fix
- Launcher `main`: verify the handoff right after binding (before routing, runtime lookup or announce), and answer `--semio-seed-verify` with exit 0 once verified. Does not touch `runtime()`.
- `✅️verification/🟨️.mjs`: `launcherHandoffRefusedV1` probes the published launcher directly; CLI `node 🟨️.mjs --launcher <path>` prints `stale|current`. `registryHandoffRefusedV1` takes a probe argument.
- `🐚️.sh` `refresh_launcher` and `🔵️.ps1`: rebuild the published launcher into the launcher directory when stale, before reusing the frontend.
- Old (already installed) launchers refuse after their runtime lookup, so the `--semio-seed-verify` probe still detects them.
- Test: `🤝️handoff/🧪️tests/🟦️.ts` asserts verify exit 0 with no entry run, refusal on a changed pin, and `launcherHandoffRefusedV1` true/false/absent. Passes (3 tests, run directly with bun: the repo test-file runner fails here on a missing `vite` package, unrelated). Rust verified by the test's rustc seed build; `cargo check` not run.

## Follow-up: "Owned bootstrap executable required" during refresh
Raised in `🚀️launcher/📥️install/🟨️.mjs` (`install`, twice) when `replaceableBootstrapExecutableV1` is false: an existing file at the destination is replaced only if it is a launcher seed, recognized by the marker `, seed, runtime ` in its bytes. The stale published launcher on g1-m17 is old enough to refuse the handoff (so it is a launcher) but lacks that marker, so the installer refused to overwrite it and the refresh could never succeed (reproduced: a non-seed file gives `false`, an absent file `true`).
Fix: the refusal itself proves the file is a launcher, so `refresh_launcher` (sh) and the ps1 block park it as `.repo-stale`, install the new seed into the free slot, delete the parked file on success and put it back on failure. The ownership check stays strict for every other caller. `bash -n` passes; the handoff test is unchanged and still passes.
