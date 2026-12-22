from pathlib import Path
import json, tomllib
root = Path(__file__).parent
fixture = json.loads((root / "mesh-feature-contract.json").read_text())
metadata = json.loads((root / "🗑️generated/mesh-metadata.json").read_text())
assert fixture["version"] == 1
for case in fixture["cases"]:
    package, = [p for p in metadata["packages"] if p["name"] == case["package"]]
    manifest = tomllib.loads(Path(package["manifest_path"]).read_text())
    edges = ["dep:semio-s-artifact-stdio-dwg-" + name for name in case["dwg"]]
    assert manifest["features"]["default"] == package["features"]["default"] == case["default"]
    assert manifest["features"]["dwg"] == package["features"]["dwg"] == edges
    for edge in edges:
        name = edge[4:]
        dep, = [d for d in package["dependencies"] if d["name"] == name and d["kind"] is None]
        assert manifest["dependencies"][name]["optional"] is dep["optional"] is True
    def closure(features, selected):
        active, pending = set(), list(selected)
        while pending:
            edge = pending.pop()
            if edge in active:
                continue
            active.add(edge)
            pending.extend(features.get(edge, []))
        return active
    for features in (manifest["features"], package["features"]):
        assert set(edges).issubset(closure(features, ["default"]))
        assert not set(edges).intersection(closure(features, []))
    print(case["package"], "default", case["default"], "no-default DWG edges", 0, "ok")
