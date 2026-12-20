from pathlib import Path
import re, tomllib
b = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli")
f = (b / "🧭️repo-cli/🦀️.rs").read_text()
e = (b / "🚪️entrypoint/🦀️.rs").read_text()
m = b / "📦️packages/🦀️rust/Cargo.toml"
d = tomllib.loads(m.read_text())["dependencies"]
for alias, package in (("fleet", "semio-framework-repo-cli-fleet-command"), ("serve_status", "semio-framework-repo-cli-serve-command"), ("mesh_ensure", "semio-framework-repo-cli-mesh-ensure"), ("green_contract_observation", "semio-framework-repo-green-contract-observation")):
    assert f"repo_cli::{alias}::" in e
    assert re.search(r"(?m)^pub use " + package.replace("-", "_") + r" as " + alias + r";", f), alias
    manifest = (m.parent / d[package]["path"] / "Cargo.toml").resolve()
    assert tomllib.loads(manifest.read_text())["package"]["name"] == package
print("binary command owner exports: ok")
