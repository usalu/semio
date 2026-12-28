"""🧪️ Compares Block's Rust selector with the published selection cases."""
from pathlib import Path
import json
import subprocess
import sys


def reference(active, selected, rows):
    """🎯️ Resolve a representation from the surface pick, inspector or unique source."""
    surfaces = [identifier.split(":", 1)[1] for identifier in selected if identifier.startswith("surface:")]
    if len(surfaces) > 1:
        return "choose"
    target = surfaces[0] if surfaces else active
    if target:
        kind = dict(rows).get(target)
        return {"available": target, "damaged": "damaged", "absent": "no-source"}.get(kind, "missing-target")
    valid = [identifier for identifier, kind in rows if kind == "available"]
    if len(valid) > 1:
        return "choose"
    if valid:
        return valid[0]
    return "damaged" if any(kind == "damaged" for _, kind in rows) else "no-source"


def main():
    """📦️ Build the actual selector in isolation and exercise every shared case."""
    fixture = json.loads(Path(sys.argv[1]).read_bytes())
    ticket = Path(__file__).parent
    output = ticket / "🗑️generated"
    output.mkdir(exist_ok=True)
    executable = output / ("brep-export-target.exe" if sys.platform == "win32" else "brep-export-target")
    harness = ticket / "🧪️brep-export-target.rs"
    subprocess.run(["rustc", "--crate-name", "brep_export_target", "--edition=2024", str(harness), "-o", str(executable)], check=True)
    for law in fixture["cases"]:
        expected = reference(law["active"], law["selected"], law["rows"])
        assert expected == law["result"], law["name"]
        arguments = [law["active"] or "-", str(len(law["selected"])), *law["selected"], *(part for row in law["rows"] for part in row)]
        actual = subprocess.check_output([str(executable.resolve()), *arguments], text=True).strip()
        assert actual == expected, (law["name"], expected, actual)
        print(law["name"], actual)


if __name__ == "__main__":
    main()
