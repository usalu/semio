"""🧭 Independent oracle of the declared workspace check (standard library only, no code shared with the Rust route): reads the vectors file (rows with `name` and `args`, and `expand` when it has been written) and prints the expansion of every row as JSON (`null` for a row that is no check request), derived with argparse from the policy of the schema.
usage: check-route-oracle.py [--write]   without --write prints the expansions, with --write stores them in the vectors file"""
import argparse
import collections
import json
import sys
from pathlib import Path, PureWindowsPath

here = Path(__file__).parent
policy = json.loads((here.parent / "🧬️schema" / "check-route.json").read_text(encoding="utf8"))["const"]
vectors = here / "check-route.json"


def expand(args):
    if not args or args[0] != policy["verb"]:
        return None
    rest = args[1:]
    delimiter = policy["delimiter"]
    if delimiter in rest and len(rest) - rest.index(delimiter) != 2:
        return None
    names = [word.split("=", 1)[0] for word in rest if word.startswith("-")]
    if max(collections.Counter(names).values(), default=0) > 1:
        return None
    parser = argparse.ArgumentParser(add_help=False, allow_abbrev=False, exit_on_error=False)
    parser.add_argument(policy["configurationFlag"], dest="configuration")
    for switch in policy["switches"]:
        parser.add_argument(switch, action="store_true", dest=switch.lstrip("-"))
    parser.add_argument("workspace", nargs="*")
    try:
        value, unknown = parser.parse_known_args(rest)
    except (argparse.ArgumentError, SystemExit):
        return None
    configuration = value.configuration
    if unknown or len(value.workspace) != 1 or configuration == "":
        return None
    for word in rest:
        if word.startswith("-") and "=" in word and word.split("=", 1)[0] in policy["switches"]:
            return None
    workspace = value.workspace[0]
    parts = workspace.rstrip("/").split("/")
    if workspace.startswith(("/", "-")) or PureWindowsPath(workspace).drive or "\\" in workspace or any(ord(char) < 32 or ord(char) == 127 for char in workspace) or any(part in ("", "..") for part in parts):
        return None
    chosen = [switch for switch in policy["switches"] if getattr(value, switch.lstrip("-"))] or list(policy["switches"])
    return [
        "--store=" + policy["store"],
        policy["configurationFlag"] + "=" + (configuration or policy["defaultConfiguration"]),
        policy["delimiter"], *policy["cargo"], *chosen,
        policy["manifestFlag"], workspace.rstrip("/") + "/" + policy["manifest"],
    ]


rows = json.loads(vectors.read_text(encoding="utf8"))
answers = [expand(row["args"]) for row in rows]
if "--write" in sys.argv:
    vectors.write_text(json.dumps([{"name": row["name"], "args": row["args"], "expand": answer} for row, answer in zip(rows, answers)], ensure_ascii=False, indent=1) + "\n", encoding="utf8")
else:
    print(json.dumps(answers, ensure_ascii=False))
