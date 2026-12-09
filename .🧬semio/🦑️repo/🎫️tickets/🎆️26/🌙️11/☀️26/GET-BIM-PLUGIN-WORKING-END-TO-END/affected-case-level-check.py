from pathlib import Path

base = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file")
command = (base / "⌨️command/🦀️.rs").read_text()
affected = (base / "🎯️affected/🦀️.rs").read_text()
assert "let level = cases::resolve_level(options.level, std::env::var(\"SEMIO_TEST_LEVEL\").ok().as_deref());" in command
assert "affected::select(root, &workspace, files, tests, level," in command
assert "cases::plan(root, &workspace, &files, tests, level, budget, cancelled)" in command
assert "changed: Vec<String>, tests: &str, level: &str," in affected
assert "cases::plan(root, workspace, &all, tests, level, budget, cancelled)" in affected
print("affected and direct cases share the resolved level")
