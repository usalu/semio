import json
import pathlib

def accepts(args):
    if not args or args[0] != "metadata":
        return False
    found = set()
    values = iter(args[1:])
    for arg in values:
        if arg in ("--no-deps", "--locked", "--offline", "--frozen"):
            if arg in found:
                return False
            found.add(arg)
        elif arg in ("--format-version", "--manifest-path") or arg.startswith(("--format-version=", "--manifest-path=")):
            key, equal, value = arg.partition("=")
            if key in found:
                return False
            found.add(key)
            if not equal:
                value = next(values, "")
            if not value or value.startswith("-") or key == "--format-version" and value != "1":
                return False
        else:
            return False
    return "--no-deps" in found and "--format-version" in found and ("--frozen" in found or {"--locked", "--offline"} <= found)

rows=json.loads(pathlib.Path(__file__).with_name("cargo-manifest-only.json").read_text())
for row in rows:
    assert accepts(row["args"]) == row["light"], row["name"]
print(f"Python manifest-only oracle: {len(rows)} cases passed")
