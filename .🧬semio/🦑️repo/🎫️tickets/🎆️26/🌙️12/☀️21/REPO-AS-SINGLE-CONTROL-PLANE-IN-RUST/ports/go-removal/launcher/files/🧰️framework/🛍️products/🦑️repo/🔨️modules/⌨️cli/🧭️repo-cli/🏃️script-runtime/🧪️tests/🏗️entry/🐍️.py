"""🐍️ Independent oracle of the version route, the build service switch and the PATH of the child, over the case data the Rust tests read."""
import json
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
MODULES = HERE.parents[4]
CASES = json.loads((HERE / "🔣️.json").read_text(encoding="utf-8"))
PATHS = json.loads((MODULES / "🚀️launcher/🧪️tests/🧫️fixtures/🏗️entry-contract/🔣️.json").read_text(encoding="utf-8"))["path"]


def answered(row):
    """🔖️ Only the build entry with its prefix and a version flag is answered without a start."""
    return row["script"] == "build" and row["tail"][0] == "repo" and row["tail"][1] in ("--version", "-V")


def refused(args):
    """📡️ The service switch counts only before the child argument fence."""
    head = args[: args.index("--")] if "--" in args else args
    return any(word == "--service" or word.startswith("--service=") for word in head)


def child(row):
    """🌱️ The environment with the directories ahead of PATH and the fixed variables in place."""
    environment = dict(entry.split("=", 1) for entry in row["environ"])
    environment["PATH"] = ":".join(row["directories"] + ([environment["PATH"]] if environment.get("PATH") else []))
    environment.update(row["fixed"])
    return environment


failed = [row for row in CASES["versionRoute"] if answered(row) != row["answered"]]
failed += [row for row in CASES["buildService"] if refused(row["args"]) != row["refused"]]
failed += [row for row in PATHS if child(row) != dict(entry.split("=", 1) for entry in row["expected"])]
print(json.dumps(failed, ensure_ascii=False))
sys.exit(1 if failed else 0)
