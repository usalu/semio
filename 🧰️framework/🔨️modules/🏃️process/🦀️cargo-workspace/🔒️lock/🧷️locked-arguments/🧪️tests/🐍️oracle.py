"""🧷 Independent oracle of the Cargo lockfile argument policy (standard library only, no code shared with the TypeScript or Rust module): reads the vectors and prints the answer of every row as JSON, derived from the policy of the schema with a regular expression over the words before the delimiter instead of the scanner of the implementations."""
import json
import re
from pathlib import Path

here = Path(__file__).parent
policy = json.loads((here.parent / "🧬️schema" / "🔣️.json").read_text(encoding="utf8"))["definitions"]["Policy"]["const"]
vectors = json.loads((here / "vectors.json").read_text(encoding="utf8"))


def split(args):
    cut = args.index(policy["delimiter"]) if policy["delimiter"] in args else len(args)
    return args[:cut], args[cut:]


def subcommand(args):
    own, _ = split(args)
    skipped = False
    for word in own:
        if skipped:
            skipped = False
        elif word in policy["valueFlags"]:
            skipped = True
        elif not re.match(r"^[-+]", word):
            return word
    return None


def locked(args):
    name = subcommand(args)
    own, rest = split(args)
    if name not in policy["reading"] or any(word in policy["satisfiedBy"] for word in own):
        return list(args)
    return own + [policy["flag"]] + rest


def main():
    print(json.dumps([{"locked": locked(row["args"]), "operation": subcommand(row["args"]) in policy["lockOperations"]} for row in vectors], ensure_ascii=False))


def registry_entries(text):
    import tomllib
    rows = []
    for row in tomllib.loads(text).get("package", []) if text.strip() else []:
        if row.get("source", "").startswith(tuple(policy["pathOnly"]["sourcePrefixes"])):
            rows.append(tuple(row.get(key, "") for key in policy["pathOnly"]["key"]))
    return sorted(rows)


def path_only(before, after):
    pinned = set(registry_entries(before))
    return all(row in pinned for row in registry_entries(after))


def path_only_answers():
    return [path_only(row["before"], row["after"]) for row in json.loads((here / "path-only.json").read_text(encoding="utf8"))]


if __name__ == "__main__":
    import sys
    if sys.argv[1:] == ["path-only"]:
        print(json.dumps(path_only_answers()))
    else:
        main()
