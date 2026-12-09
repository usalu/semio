from pathlib import Path
import tomllib

root = Path.cwd()
base = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🚦️verbs/📣️replica-conflict-verbs"
manifest = tomllib.loads((base / "📦️packages/🦀️rust/Cargo.toml").read_text())
workspace = tomllib.loads((root / "Cargo.toml").read_text())
lock = tomllib.loads((root / "Cargo.lock").read_text())
name = "semio-framework-schema-validator"
assert manifest["dependencies"][name] == {"workspace": True}
assert name in workspace["workspace"]["dependencies"]
package = next(row for row in lock["package"] if row["name"] == "semio-framework-replica-conflict-verbs")
assert name in package["dependencies"]
relocate = (base / "📍️relocate/🦀️.rs").read_text()
assert "use semio_framework_replica_verify_verbs::verify::check;" in relocate
assert "check(&identity, context)?" in relocate and "verify::check(&identity, context)?" not in relocate
print("replica conflict dependency and import checks passed")
