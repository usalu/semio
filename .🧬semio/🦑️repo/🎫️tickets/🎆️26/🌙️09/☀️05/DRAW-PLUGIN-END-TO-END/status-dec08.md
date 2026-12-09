# Status Dec 8 (continuation of status-dec07.md)

## 08:06 — Activation 07:45 died: `typescript-compiler-absent`
- **Root cause:** a worktree-wide loss on this machine (g1-m10). About 76,900 tracked files were missing, including every root file (`bun.lock`, `package.json`, `Cargo.toml`, `nx.json`, `CLAUDE.md`, …), 74k under `✏️s/🔌️plugins`, plus `♻️mit-bestand` and some of `🧰️framework` and `🌎️hub`.
  - The TypeScript loader anchors its root on `bun.lock`, so it fell back to its own folder.
- **Replica:** the log (`~/Library/Logs/semio-fleet-replica.log`) shows a code-reload restart (`scan count 812329`, `restarting`, `started originId g1-m10`) followed by mass `applied` waves.
  - From 08:13 the replica restored files at about 750 per minute. The root files were back by 08:16.
- **Action:** no manual restore (to avoid racing the replica's convergence); waiting for the restore to settle, then rerunning the activation.

## 11:15 – 13:40 — Attempts 5 and 6
- **11:16 attempt:** graph planned, then `Unsupported build option: --lang=en`. Fixed `📜️activate-draw-react.sh` to use `SEMIO_LANGUAGE=en` (the CLI flag is `--language`).
- **11:51 attempt:** graph planned (about 1 hour), then the 30 tasks ran. Several passed: assets, ui-rs, framework-actor-rs typegen, framework-rs, os-shell typegen, framework-schema, draw-drawing-rs graph-generate, styling tokens, dsl-derive. Three failed:
  - `ui-contract-rs:generate`: the native `repo` reports that the capacity policy no longer matches its ledger contract (`x-contract`), so the binary is stale. Rebuilding via `🥾️bootstrap/🐚️.sh setup` (`bootstrap-setup-dec08a.log`).
  - `os-plugin-native-transpile-rs:build`: `Retained Cargo source checkout required`.
  - `canvas-font-assets:build`: `Cargo workspace path escapes repository: ~/.lv/o/3f08/s/repo-2/...`.
- **Finding:** `--source=snapshot` run roots (`~/.lv/o/<id>/s/repo-N`) are neither the checkout nor a retained checkout snapshot (`<base>/c/<id>`), so every native Cargo owner command refuses them. Snapshot mode cannot build native targets.
  - Next attempt uses `--source=live`.
  - Long-term fix: make the run-source snapshot a first-class Cargo source, recognised by `repositoryCargoSourceEnvironmentV1` and the workspace-path guard, or have `--source=snapshot` reject plans with native Cargo owners up front.

## 13:40 – 20:20 — CLI rebuilt, live runs
- **Native CLI rebuild** (`bootstrap-setup-dec08{a,b,c}.log`). Two peer half-edits blocked it:
  - `🎛️commands/📚️examples/🦀️.rs:96` was missing a `)`. Completed like its sibling lines (`?.into_iter().filter(|breach| in_scope(&breach.scope)))`).
  - `⚙️runtime/🗃️sqlite/🔒️writer` didn't exist yet; the peer created it at 13:35.
  - Installed generation `dfa766c7…`, which has `repo replica`.
- **Live activation, 13:58:** graph took about 3 h, slowed by two graph-service implementation swaps from peer edits and by slice-worker memory re-reservations.
  - 26 of 30 tasks passed, including `ui-contract-rs:generate`, `os-plugin-native-transpile-rs:build` and `canvas-font-assets:build`. That confirms the snapshot-mode diagnosis.
  - `semio-hub-draw-component:component` failed: `Original Cargo workspace Source length changed: 🌎️hub/Cargo.toml` (a peer edited it mid-build). The automatic single retry re-planned and failed fast. Manual rerun at 20:19.
- **Direct wasm32-wasip2 compile** of `semio-hub-draw-component` via `repo cargo` (`draw-component-wasm.txt`):
  - No compile errors (only warnings: 5,458 unnecessary qualifications, many unused imports).
  - `semio_plugin_reactor_core` was refused for capacity: estimated 2,101 MiB against a parent grant capped at 2,048 MiB. A unit whose estimate exceeds the fixed parent cap can never be admitted.
  - Long-term fix: size the parent grant from the largest unit estimate, or let the broker grow the parent grant up to host capacity.
