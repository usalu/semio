"""🧫️ Writes the curated cases without their prose into the engine crate, one case per line."""
import json
import pathlib
import sys

DROPPED = {"hand", "ambiguities", "conditionText"}


def stripped(value, key=""):
    if isinstance(value, dict):
        prose = DROPPED | ({"text"} if key == "assignments" else set())
        return {name: member if name in {"properties", "bindings"} else stripped(member, name) for name, member in value.items() if name not in prose}
    if isinstance(value, list):
        return [stripped(item, key) for item in value]
    return value


cases = [stripped(json.loads(path.read_text("utf-8"))) for path in sorted((pathlib.Path(__file__).parent / "cases").glob("*.json"))]
lines = ",\n".join("    " + json.dumps(case, ensure_ascii=False, separators=(",", ":")) for case in cases)
pathlib.Path(sys.argv[1]).write_text('{\n  "cases": [\n' + lines + "\n  ]\n}\n", "utf-8")
