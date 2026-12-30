from pathlib import Path
import json
import subprocess

root = Path(__file__).parent
binary = root / "🗑️generated" / "interaction-codec-2d"
binary.parent.mkdir(exist_ok=True)
try:
    subprocess.run(["rustup", "run", "stable", "rustc", "--edition=2021", str(root / "interaction-codec-2d.rs"), "-o", str(binary)], check=True)
    rows = json.loads((root / "interaction-ids-2d.json").read_text())
    assert len({row["key"] for row in rows}) == len(rows)
    for row in rows:
        fields = [row["kind"]]
        if "id" in row: fields.append(row["id"])
        if "copy" in row: fields.append(str(row["copy"]))
        if "index" in row: fields.append(str(row["index"]))
        actual = subprocess.check_output([str(binary), row["key"]], text=True).strip()
        assert actual == "|".join(fields), (row, actual)
    for invalid in ["copy:a#00", "copy:#1", "linear:vertex:01", "linear:vertex:0#0"]:
        assert subprocess.check_output([str(binary), invalid], text=True).strip() == "invalid"
    print("2D interaction codec: namespace, Unicode and canonical number fixtures passed")
finally:
    binary.unlink(missing_ok=True)
