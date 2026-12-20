"""🏗 Independent oracle of the declared workspace build (standard library only, no code shared with the Rust route): reads the vectors file (rows with `name` and `args`, and `expand` when it has been written) and prints the expansion of every row as JSON (`null` for a row that is no build request), derived with argparse and regular expressions from the policy of the schema.
usage: build-route-oracle.py [--write]   without --write prints the expansions, with --write stores them in the vectors file"""
import argparse
import json
import re
import sys
from pathlib import Path, PureWindowsPath

here = Path(__file__).parent
policy = json.loads((here.parent / "🧬️schema" / "build-route.json").read_text(encoding="utf8"))["const"]
vectors = here / "build-route.json"


def expand(args):
    if not args or args[0] != policy["verb"]:
        return None
    rest = args[1:]
    delimiter = policy["delimiter"]
    if delimiter in rest and len(rest) - rest.index(delimiter) != 2:
        return None
    flags = [word.split("=", 1)[0] for word in rest if word.startswith("-") and word != delimiter]
    if len(flags) != len(set(flags)) or any("=" not in word for word in rest if word.startswith("-") and word != delimiter):
        return None
    parser = argparse.ArgumentParser(add_help=False, allow_abbrev=False, exit_on_error=False)
    parser.add_argument(policy["configurationFlag"], dest="configuration")
    parser.add_argument(policy["targetFlag"], dest="target")
    parser.add_argument(policy["packagesFlag"], dest="packages")
    parser.add_argument("workspace", nargs="*")
    try:
        value, unknown = parser.parse_known_args(rest)
    except (argparse.ArgumentError, SystemExit):
        return None
    if unknown or len(value.workspace) != 1 or None in (value.configuration, value.target, value.packages):
        return None
    if value.configuration not in policy["configurations"] or value.target not in policy["targets"]:
        return None
    names = value.packages.split(policy["packageSeparator"])
    if len(names) > policy["maximumPackages"] or len(set(names)) != len(names) or not all(re.fullmatch(policy["packagePattern"], name) for name in names):
        return None
    workspace = value.workspace[0]
    parts = workspace.rstrip("/").split("/")
    if workspace.startswith(("/", "-")) or PureWindowsPath(workspace).drive or "\\" in workspace or any(ord(char) < 32 or ord(char) == 127 for char in workspace) or any(part in ("", "..") for part in parts):
        return None
    return [
        "--store=" + policy["store"],
        policy["configurationFlag"] + "=" + value.configuration,
        policy["delimiter"], *policy["cargo"],
        policy["targetFlag"], value.target, policy["report"],
        policy["manifestFlag"], workspace.rstrip("/") + "/" + policy["manifest"],
        *[word for name in names for word in (policy["packageFlag"], name)],
    ]


rows = json.loads(vectors.read_text(encoding="utf8"))
answers = [expand(row["args"]) for row in rows]
if "--write" in sys.argv:
    vectors.write_text(json.dumps([{"name": row["name"], "args": row["args"], "expand": answer} for row, answer in zip(rows, answers)], ensure_ascii=False, indent=1) + "\n", encoding="utf8")
else:
    print(json.dumps(answers, ensure_ascii=False))
