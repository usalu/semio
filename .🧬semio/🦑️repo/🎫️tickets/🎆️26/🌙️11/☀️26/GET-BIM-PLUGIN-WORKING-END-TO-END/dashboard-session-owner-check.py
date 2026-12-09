from pathlib import Path
b = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal")
sessions = (b / "📡️sessions/🦀️.rs").read_text()
shell = (b / "🦀️.rs").read_text()
controls = (b / "⌨️controls/🦀️.rs").read_text()
windows = (b / "🪟️windows/🦀️.rs").read_text()
assert "pub fn poll_daemon(" in sessions and "spawn(&root, &executable)" in sessions
assert "dashboard_daemon::lifecycle::spawn_daemon" not in sessions
assert "dashboard_daemon::lifecycle::spawn_daemon" in shell
assert "pub fn apply(" in sessions and "pub fn control_session(" in sessions
assert "daemon::Daemon" not in shell and "daemon::Daemon" not in controls
assert "self.click_launcher(tui, index, row)" in controls and "pub fn click_launcher(" in windows
assert "self.with_launcher(tui, index" not in controls and "self.carry_out(tui, index" not in controls
print("session transitions stay with Link and lifecycle spawning stays in shell")
