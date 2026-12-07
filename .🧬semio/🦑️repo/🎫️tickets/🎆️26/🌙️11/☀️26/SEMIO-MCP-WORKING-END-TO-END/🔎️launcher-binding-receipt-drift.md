# 🔎️ Installed Launcher Rejects the New Dependency Receipts (2026-12-06 12:30)

## Symptom

From about 12:30, every `repo` command on this machine stopped with:

```text
Unexpected error: exact managed workspace Source binding required
```

The failing commands included `repo service host status` and `repo dependencies sync --all`. MCP rebuild 12 died the same way: its Nx step asked for a restart onto the current implementation (exit 76), and the graph service then failed three times to start under launchd.

## Cause

- Between 12:28 and 12:31 a dependency sync wrote new dependency generations (`.cache/b/d/m/j/*`) and relinked the root `node_modules` to `2c23afc92a68…`.
- The new ready receipts (`bindings.json`) use the new consumer layout: `sourceDirectory` / `targetDirectory`, with the sources under `.cache/b/d/m/consumer/neutral/…`.
- Both installed launchers are older than that change:
  - `~/.local/bin/repo`, built 2025-11-25;
  - `~/.local/share/semio/launcher/bin/repo`, built 2025-11-29.
- Both still contain the old check in `ClassifyWorkspaceNamespace`, which requires exactly one binding whose source is the root endpoint. On the new receipts it finds none and refuses.
- The current source (`🚀️launcher/📦️packages/🐹️go/📦️workspace-namespace/🐹️.go`) no longer has this check. It classifies such a link as `drifted` and leaves it alone. The error string is absent from the live tree; `git log -S` places it in commit `0454b0b6be91`.

## Fix Here

- The launcher was rebuilt from the checkout with its own installer, into the scratchpad:

  ```bash
  bash "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📥️install/🐚️.sh" <scratchpad>/launcher
  ```

  It took seconds. With it, `repo service host status` answers again.
- My later builds put that directory first on `PATH`.
- The installed full `repo` (which also serves `repo mcp`) is untouched. Its documented update path is `repo run repo-mcp:install`, and another session's `run-many` is already building `repo-mcp`.

## Follow-Up (12:45)

The scratchpad launcher was not enough, for two reasons:

- **The launchd graph service** runs `/usr/local/bin/repo`, which links to `~/.local/share/semio/launcher/bin/repo`. It still used the old binary, so every build failed when it connected to the service. Fix: the installer, run with its default destination, now places the current launcher there. Verified: `/usr/local/bin/repo service host status` answers.
- **`~/.local/bin/repo`** (the old full native command) comes first on `PATH` in every shell. My builds therefore put `~/.local/share/semio/launcher/bin` first. The full command is replaced by `repo run repo-mcp:install`, and another session's `run-many` is building `repo-mcp`.

Three of my builds and two test runs were lost to this before the second step.

**Third step (12:55).** Even with the fixed launcher first on `PATH`, `repo test-rust` failed ("Cargo could not describe the workspace test targets"). The cause is the workspace `.cargo/config.toml` setting `rustc-wrapper = "repo"`: the Cargo children still resolved the stale `~/.local/bin/repo`. Fix:

- I moved the stale binary aside, to `~/.local/bin/repo.stale-20251125`. Lookups now fall through to `/usr/local/bin/repo`, the fixed launcher, as on a fresh machine. Verified: `repo test-rust` resolves crates again.
- The full command is being reinstalled with `repo run repo-mcp:install`, which is the bootstrap's own step.
- The already running repo MCP server keeps its loaded binary.

## Long-Term Fix

A change to a format that installed launchers read (the dependency ready receipt) must land together with a launcher update on every machine, or the launcher must check the receipt's `version` and say "launcher too old: run the installer" instead of a binding error. Here the receipt carries `"version":4`. An old launcher should compare that number with the version it was built for and name the exact install command. That turns a machine-wide stop into a one-line fix.
