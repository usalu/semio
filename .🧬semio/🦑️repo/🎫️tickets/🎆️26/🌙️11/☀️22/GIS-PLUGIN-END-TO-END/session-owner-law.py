from pathlib import Path
import re
import tomllib

root = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🪪️session")
manifest = tomllib.loads((root / "📦️packages/🦀️rust/Cargo.toml").read_text())
source = (root / "🦀️.rs").read_text()
assert (root / "📦️packages/🦀️rust" / manifest["lib"]["path"]).resolve() == (root / "🦀️.rs").resolve()
for owner in ("semio-framework-repo-run-record", "semio-framework-agent-sessions", "semio-framework-repo-cli-launcher-context"):
    assert owner in manifest["dependencies"]
    assert re.search(r"(?m)^use " + owner.replace("-", "_") + r"(?:::| as |;)", source)
assert not re.search(r"(?m)^use\s+super::", source)
print("session package direct ownership: ok")
