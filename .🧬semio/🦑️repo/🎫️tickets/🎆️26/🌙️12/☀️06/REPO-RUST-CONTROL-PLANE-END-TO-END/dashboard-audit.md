# 🎛️ Dashboard Audit (read-only, 2026-12-06)

Scope `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard`: 108 `.rs` (~28.5k lines), 35 `.ts`, 462 `#[test]`, 4 `#[ignore]` (need live store/fleet).

- Architecture: workspace daemon on a unix socket (`🌀️daemon/✉️ipc`, PROTOCOL 5, JSON control frames + output/input chunks); clients `🖥️terminal` (TUI) and `🧭️cli` (`repo dashboard tasks|logs|restart|stop`).
- Data: `📚️inventory` builds facts for `🎮️registry`; tickets/goals/todos are read in-process via `🏛️repo-domain` crates. Shell-out only to run tasks in a PTY (`repo`, `bun repo run`).
- Views: Overview, Files, Document, Settings, Diagnostics, KeymapEditor, Help, Fleet, Launcher, Output. No dedicated Tickets/Goals/Claims/Sessions views (reached via launcher forms).
- Start task: launcher → `ClientMsg::Spawn` → supervisor `start()` → PTY child with readiness/stop/kill/restart.
- No `todo!`/`unimplemented!`/TODO.
- TUI library: in-house `semio-ui-tui-*` (`🖱️ui/⌨️tui`), no ratatui/crossterm.
- i18n: en/de via `⚙️preferences/🌐️language/🔣️.json` + labels crate with placeholder-parity test.
- Gaps: plugin-registry publishing still spawns `bun repo run`; no Tickets/Goals/Claims/Sessions views; compile status unknown.
