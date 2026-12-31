"""🐍️ The independent oracle of the carried source: writes the vectors of rows, pack boundaries and Cargo command lines from the rules of the schema alone. Usage: python3 🐍️.py [--check]"""
import hashlib, json, pathlib, sys

here = pathlib.Path(__file__).resolve().parent
fence = json.loads((here.parent / "🚧️fence" / "🧬️schema" / "🔣️.json").read_text("utf8"))["definitions"]["Policy"]["const"]
runner = ["/fence/bun", "/fence/starter"]
schema = json.loads((here.parent / "🧬️schema" / "🔣️.json").read_text("utf8"))
pack = schema["policy"]["pack"]
sha = lambda data: hashlib.sha256(data).hexdigest()


def rows(files):
    ordered = sorted(files, key=lambda row: row["path"].encode())
    return "".join(f"f\t{row['path']}\t{sha(row['path'].encode())}\t{row['bytes']}\t{'x' if row['executable'] else '-'}\n" for row in ordered), ordered


def packs(ordered, minimum, maximum):
    out, count, size = [], 0, 0
    for row in ordered:
        count, size = count + 1, size + row["bytes"]
        if size >= maximum or size >= minimum and sha(row["path"].encode()).startswith(pack["boundary"]):
            out.append([count, size])
            count = size = 0
    return out + ([[count, size]] if count else [])


def fenced():
    value = json.dumps(runner, ensure_ascii=False, separators=(",", ":"))
    keys = [f"'{target}'" if target.startswith("cfg(") else target for target in fence["targets"]]
    return [word for key in keys for word in ("--config", f"target.{key}.runner={value}")]


def cargo(case, tree):
    words = ["cargo", "--store=shared", f"--configuration={case['configuration']}", "--fresh-lane", *([f"--parallelism={case['parallelism']}"] if "parallelism" in case else []), "--", case["action"], *(fenced() if case["action"] == "test" else []), "--locked", "--no-fail-fast" if case["action"] == "test" else "--keep-going"]
    if "target" in case:
        words += ["--target", case["target"]]
    if case["action"] != "test":
        words.append("--message-format=json-render-diagnostics")
    workspace = "" if case["workspace"] == "." else case["workspace"] + "/"
    words += ["--manifest-path", f"{tree}/{workspace}Cargo.toml"]
    for name in case["packages"].split(","):
        words += ["-p", name]
    words += [flag for name, flag in (("lib", "--lib"), ("tests", "--tests")) if case.get(name)]
    for name in case["suites"].split(",") if "suites" in case else []:
        words += ["--test", name]
    return words + (["--", *case["filter"].split(",")] if "filter" in case else [])


files = [{"path": f"✏️s/{index % 7}/file-{index}.rs", "bytes": index * 37 % 5000, "executable": index % 11 == 0} for index in range(900)] + [{"path": "Cargo.toml", "bytes": 0, "executable": False}, {"path": "big.bin", "bytes": 90000, "executable": False}]
text, ordered = rows(files)
commands = [
    {"action": "check", "configuration": "prototype", "packages": "semio-a", "lib": True, "workspace": "."},
    {"action": "build", "configuration": "prototype", "parallelism": "2", "target": "wasm32-wasip2", "packages": "semio-a-component,semio-b-component", "lib": True, "workspace": "🌎️hub"},
    {"action": "test", "configuration": "release", "packages": "semio-a", "tests": True, "filter": "wire::reads", "workspace": "🌎️hub"},
    {"action": "test", "configuration": "prototype", "packages": "semio-framework-replica-engine", "suites": "scenarios", "filter": "what_lay_unsent_at_the_first_start_stays_and_later_work_leaves,a_file_that_begins_like_a_private_key_holds_back_nothing_else_and_is_never_sent_as_a_deletion", "workspace": "."},
    {"action": "test", "configuration": "prototype", "packages": "semio-a", "lib": True, "suites": "one,two_2", "workspace": "."},
]
document = {
    "files": files, "digest": sha(text.encode()),
    "packs": [{"minimum": low, "maximum": high, "expected": packs(ordered, low, high)} for low, high in ((20000, 80000), (1, 1), (10**9, 10**9))],
    "runner": runner,
    "commands": [{"arguments": {**case, "workspace": [case["workspace"]]}, "expected": cargo(case, "/lane/t")} for case in commands],
}
rendered = json.dumps(document, ensure_ascii=False, separators=(",", ":")) + "\n"
target = here / "🔣️.json"
if "--check" in sys.argv:
    sys.exit(0 if target.read_text("utf8") == rendered else 1)
target.write_text(rendered, "utf8")
