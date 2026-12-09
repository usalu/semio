from pathlib import Path
p = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/⌨️controls/📡️daemon/🦀️.rs")
s = p.read_text()
assert "use dashboard_preferences::Change;" in s
assert s.count("change: &Change") == 2
print("daemon preference change type is imported at both signatures")
controls = p.parent.parent / "🦀️.rs"
s = controls.read_text()
assert "use dashboard_terminal_core::panes::RowAction;" in s
print("control plane names resolve from their owning core modules")
assert s.count("impl Controls for Dashboard {") == 1
assert "fn plane_input(" not in s
plane = controls.parent.parent / "🗂️plane/🦀️.rs"
assert "pub fn plane_input(" in plane.read_text()
print("controls has one implementation and core owns plane input")
