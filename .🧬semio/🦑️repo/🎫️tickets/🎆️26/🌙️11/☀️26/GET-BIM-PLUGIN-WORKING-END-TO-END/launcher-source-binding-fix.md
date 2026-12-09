# Launcher "exact managed workspace Source binding required" Fix

## Symptom
Every `repo` command (even `repo capacity status`) failed at startup with `Unexpected error: exact managed workspace Source binding required`.

## Root cause
- `~/.local/bin/repo` was a stale Go launcher (18.6 MB, built 2026-11-25), from commit `0454b0b6be9` era.
- Its workspace-namespace classifier requires exactly one `bindings[].sourceDirectory` equal to the physical `node_modules` endpoint.
- The current dependency publisher writes generation receipts (`.cache/b/d/m/j/<gen>/bindings.json`) whose sources are neutral-root paths (`.cache/b/d/m/consumer/neutral/.../node_modules`). The current launcher source accepts neutral roots; the stale binary did not.
- `repo dependencies sync --all` could not repair it, since it goes through the same launcher.

## Fix
Reinstalled the launcher from the checkout (now a native Rust seed, 411 KB):

```bash
bash 🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📥️install/🐚️.sh "$HOME/.local/bin"
```

Verified with `repo capacity status`.

## Follow-up
Launcher freshness should be checked by the sealed tool on startup (stale launcher vs receipt protocol) so this surfaces as a remedy instead of a bare error.

## Second Install Location (13:17)
The graph service kept failing at start with the same error: `/usr/local/bin/repo` links to `~/.local/share/semio/launcher/bin/repo` (default `LAUNCHER_BIN`), which still held the Nov 25 Go launcher. Processes with `/usr/local/bin` first in `PATH` used it. Reinstalled the default location (`🐚️.sh` without argument) and refreshed `~/.local/bin/repo`; both now run the same native seed.
