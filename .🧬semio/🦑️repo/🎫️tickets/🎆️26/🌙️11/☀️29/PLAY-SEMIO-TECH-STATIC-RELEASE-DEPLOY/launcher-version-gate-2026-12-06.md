# Launcher version gate and the installer seed (2026-12-06)

## Cause
`bash …/🚀️launcher/📥️install/🐚️.sh` installs the Rust seed (`📥️install/🦀️.rs`). Its `--version` printed `repo launcher seed (contract 1), …`, which names no version, so the gate (`🔖️current`, `minimumLauncher` 1.1.0) counted every seed as older than every versioned launcher: the documented installer could never satisfy the gate. The 1.0.0 Go build had only been a workaround.

Design: the installed `repo` is the seed (execs the pinned Bun front door) until `repo run repo-mcp:install` replaces it with the full Rust CLI (which prints `repo launcher <VERSION> (contract 1)`). All three front ends must report the version declared by the Go launcher (`const Version`).

## Changes (under `🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/`)
- `🔖️current/🟦️.ts`, `🔖️current/🔣️.json`: `declaredLauncherVersionV1`, `checkoutLauncherVersionV1`, `versionSource` (the Go core file) as the one reader of the declared version.
- `📥️install/🟨️.mjs`: reads the declared version, passes `SEMIO_SEED_LAUNCHER_VERSION` to rustc, and refuses to publish a seed whose `--version` fails `launcherVerdictV1` or differs from the declared version.
- `📥️install/🦀️.rs`: `--version` prints `repo launcher <v> (contract 1), seed, runtime …, root …` plus the German line.
- `📥️install/🧊️runtime.mjs`: runtime lookup now uses `machinePathV1` (honours `SEMIO_MACHINE_STATE_DIRECTORY`, also the protected-folder default) and tools partition first, user cache second (win32 reversed), like the Go launcher. Before, the tools partition ignored the declared state and the user cache won.
- Tests: `📥️install/🧪️tests/🟦️.ts` + `🔣️.json` (seed version lines checked against a SQLite printf oracle and the gate verdict, Go source parse, machine-state-before-cache lookup), `🧪️tests/🔖️current-launcher/🟦️.ts` (Rust CLI `VERSION` equals the Go `Version`).
- `README.md`: install section.

## Results
`bun test` of the two files: 10 pass, 0 fail. Installed with the official installer into `~/.local/bin`; `cd /tmp && repo --version` first line: `repo launcher 1.1.0 (contract 1), seed, runtime …/.cache/b/t/m/bun/<sha>/bun, root /Users/ueli/Documents/semio`. `🗑️generated/gate-probe.ts` (launcherVerdictV1 + requireCurrentLauncherV1) from /tmp: `{"current":true,"installed":"1.1.0"}`, gate passed.
`repo test-file --dry-run` starts the TS front door but stops at an unrelated, pre-existing Vitest config capture refusal (`dom-components` config, vite/misc/false.js), identical before the change.
