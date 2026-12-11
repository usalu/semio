import argparse
import collections
import json
from pathlib import Path

rows = json.loads((Path(__file__).parent / "metadata-route.json").read_text())
for row in rows:
    args = row["args"]
    parser = argparse.ArgumentParser(add_help=False, exit_on_error=False)
    parser.add_argument("--no-deps", action="store_true")
    parser.add_argument("--frozen", action="store_true")
    parser.add_argument("--locked", action="store_true")
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--manifest-path")
    parser.add_argument("--format-version", choices=["1"])
    names = [word.split("=", 1)[0] for word in args[1:] if word.startswith("--")]
    try:
        value, unknown = parser.parse_known_args(args[1:])
        actual = (args[0] == "metadata" and not unknown and max(collections.Counter(names).values(), default=0) == 1
                  and value.no_deps and (value.frozen or (value.locked and value.offline))
                  and (value.manifest_path is None or bool(value.manifest_path) and not value.manifest_path.startswith("-")))
    except (argparse.ArgumentError, SystemExit):
        actual = False
    assert actual == row["light"], row["name"]
print(f"{len(rows)} independent argparse cases passed")
