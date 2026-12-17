"""🧪 Verify DIN 4108 catalogue test registration and vector discovery."""
import pathlib
import re
import sys
import tomllib

manifest = pathlib.Path(sys.argv[1])
data = tomllib.loads(manifest.read_text(encoding="utf-8"))
expected = {"uv-protection-tests": "documented_uv_protection_matches_neutral_cases", "overlap-catalogue-tests": "overlap_catalogue_matches_neutral_cases"}
for name, function in expected.items():
    targets = [row for row in data.get("test", []) if row["name"] == name]
    assert len(targets) == 1, (name, targets)
    path = (manifest.parent / targets[0]["path"]).resolve(strict=True)
    text = path.read_text(encoding="utf-8")
    assert re.search(r"#\[test\]\s*fn\s+" + function + r"\s*\(", text), (path, function)
    assert 'include_str!("cases.tsv")' in text
    assert (path.parent / "cases.tsv").is_file()
    print(name, function, "registered")
