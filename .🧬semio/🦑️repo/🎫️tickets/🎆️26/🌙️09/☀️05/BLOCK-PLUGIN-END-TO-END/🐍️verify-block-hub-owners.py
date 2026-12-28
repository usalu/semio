"""📚️ Check the first-party Block route owners using a neutral manifest fixture."""

import json
from pathlib import Path
import sys
import tomllib


def main():
    """🧪️ Match direct and inherited edges to canonical packages and real library files."""
    fixture = json.loads(Path(__file__).with_name("🔣️block-hub-owners.json").read_text())
    root = Path(sys.argv[1]).resolve()
    for name, edges in fixture["owners"].items():
        manifest = root / name
        doc = tomllib.loads(manifest.read_text())
        for edge in edges:
            dep = doc["dependencies"][edge]
            base = manifest.parent
            if dep.get("workspace"):
                base = (base / doc["package"]["workspace"]).resolve()
                workspace = tomllib.loads((base / "Cargo.toml").read_text())
                dep = workspace["workspace"]["dependencies"][edge]
            owner = (base / dep["path"] / "Cargo.toml").resolve()
            declaration = tomllib.loads(owner.read_text())
            assert declaration["package"]["name"] == edge, (name, edge)
            if edge in fixture["libraryNames"]:
                assert declaration["lib"]["name"] == fixture["libraryNames"][edge], (name, edge)
            assert (owner.parent / declaration["lib"]["path"]).is_file(), (name, edge)
            print(doc["package"]["name"], "→", edge)
    for name, member in fixture["uses"].items():
        assert (root / name).read_text().count(member) == 1, (name, member)
        print(member)


if __name__ == "__main__":
    main()
