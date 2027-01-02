"""🐍️ The independent model of the artifact tools: from the table of the schema alone it says which arguments are refused, how far a job with a tool gets, which components come back from it and which words a tool is started with. Usage: python3 🐍️.py [--check]"""
import json, pathlib, sys

here = pathlib.Path(__file__).resolve().parent
schema = json.loads((here.parent / "🧬️schema" / "🔣️.json").read_text("utf8"))
tools = {row["id"]: row for row in schema["tools"]}
tool = tools["plugin-describe"]
pack, mirror = tool["files"]


def refusal(values):
    if "artifactTool" not in values:
        return None
    row = tools.get(values["artifactTool"])
    if row is None:
        return "unknown"
    if values.get("action") != "build":
        return "action"
    if values.get("target") not in row["targets"]:
        return "target"
    packages = values.get("packages")
    names = packages.split(",") if isinstance(packages, str) else []
    limits = json.loads((here.parents[2] / "🧬️schema" / "🔣️.json").read_text("utf8"))["policy"]["limits"]
    return None if names and len(set(names)) == len(names) and len(names) * len(row["files"]) < limits["maximumArtifactFiles"] else "packages"


def folder(entries):
    present = {entry["name"]: entry for entry in entries}
    named = {file["name"] for file in tool["files"]}
    for name in sorted(present):
        if name not in named:
            return ["extra", name]
    for file in tool["files"]:
        entry = present.get(file["name"])
        if entry is None:
            return ["missing", file["name"]]
        if entry.get("kind", "file") != "file":
            return ["link", file["name"]]
        if entry["bytes"] > file["bytes"]:
            return ["large", file["name"]]
    return None


def outcome(case, part):
    """How one component ends: the step, the message with its name and the exit status, or None when it is finished."""
    wasm = part.get("wasm", 1)
    if wasm == 0 and case.get("build", 0):
        return ["component-build", "exit", None, case["build"]]
    if wasm != 1:
        return ["component-artifact", "artifacts", None, 1]
    if case.get("toolBuild", 0) or case.get("cancel") == part["package"]:
        return None
    if part.get("tool", 0):
        return ["tool-run", "exit", None, part["tool"]]
    problem = folder(part["files"])
    return ["tool-files", *problem, 1] if problem else None


def order(case):
    parts = case["components"]
    said = {"steps": [], "exitCode": 0, "failed": None, "key": None, "components": [{"package": part["package"], "failed": None, "key": None, "name": None, "returned": []} for part in parts]}
    if not case.get("manifest", True):
        return {**said, "exitCode": 1, "failed": "source", "key": "manifest"}
    said["steps"].append("component-build")
    ends = [outcome(case, part) for part in parts]
    ready = [index for index, part in enumerate(parts) if part.get("wasm", 1) == 1]
    reached = [index for index in range(len(parts)) if index not in ready]
    if ready:
        said["steps"].append("tool-build")
        if case.get("toolBuild", 0):
            said.update({"exitCode": case["toolBuild"], "failed": "tool-build", "key": "exit"})
        else:
            for index in ready:
                said["steps"].append("tool-run")
                if case.get("cancel") == parts[index]["package"]:
                    said["exitCode"] = 130
                    break
                reached.append(index)
                if ends[index] is None:
                    said["components"][index]["returned"] = [file["as"] for file in tool["files"]]
    for index in reached:
        if ends[index]:
            said["components"][index].update(dict(zip(("failed", "key", "name"), ends[index])))
    if not said["exitCode"]:
        said["exitCode"] = next((ends[index][3] for index in range(len(parts)) if ends[index]), case.get("build", 0))
    return said


def words(row, filled):
    """The words a tool is started with, filled from the right so that a value never gets filled itself."""
    said = []
    for word in row["arguments"]:
        head, tail = word, ""
        while "{" in head:
            head, rest = head.rsplit("{", 1)
            name, after = rest.split("}", 1)
            tail = filled[name] + after + tail
        said.append(head + tail)
    return said


def file(row, bytes=7, kind="file"):
    return {"name": row["name"], "bytes": bytes, "kind": kind}


good = {"artifactTool": "plugin-describe", "action": "build", "target": "wasm32-wasip2", "packages": "semio-a"}
whole = [file(pack), file(mirror)]
refusals = [
    good,
    {"action": "check", "packages": "a,b"},
    {**good, "artifactTool": "sh"},
    {**good, "artifactTool": "plugin-describe; true"},
    {**good, "action": "check"},
    {**good, "action": "test"},
    {key: value for key, value in good.items() if key != "target"},
    {**good, "target": "wasm32-unknown-unknown"},
    {**good, "packages": "semio-a,semio-b"},
    {key: value for key, value in good.items() if key != "packages"},
]
refusals += [{**good, "artifactTool": "component-pack"}, {**good, "artifactTool": "component-pack", "target": "wasm32-unknown-unknown"}, {**good, "artifactTool": "engine-bind", "target": "wasm32-unknown-unknown"}, {**good, "artifactTool": "engine-bind"}]
most = (json.loads((here.parents[2] / "🧬️schema" / "🔣️.json").read_text("utf8"))["policy"]["limits"]["maximumArtifactFiles"] - 1) // len(tool["files"])
refusals += [{**good, "packages": ",".join(f"semio-{index}" for index in range(count))} for count in (most, most + 1)] + [{**good, "packages": "semio-a,semio-b,semio-a"}]


def one(files, **more):
    return [{"package": "semio-a", "files": files, **more}]


def many(**changed):
    return [{"package": f"semio-{letter}", "files": whole, **changed.get(letter, {})} for letter in "abc"]


jobs = [
    {"name": "both files come back under their plain names", "components": one(whole)},
    {"name": "a file may be as large as its limit", "components": one([file(pack, pack["bytes"]), file(mirror)])},
    {"name": "a source without the workspace of the tool builds nothing", "manifest": False, "components": one(whole)},
    {"name": "the component does not build", "build": 101, "components": one(whole, wasm=0)},
    {"name": "the build yields no component", "components": one(whole, wasm=0)},
    {"name": "the build yields two components", "components": one(whole, wasm=2)},
    {"name": "the tool does not build", "toolBuild": 101, "components": one(whole)},
    {"name": "the tool refuses the component", "components": one(whole, tool=1)},
    {"name": "the tool refuses its arguments", "components": one([], tool=2)},
    {"name": "a file is missing", "components": one([file(pack)])},
    {"name": "a temporary file stays behind", "components": one([*whole, {"name": ".descriptor.pack-new.7", "bytes": 1, "kind": "file"}])},
    {"name": "a file the table does not name", "components": one([*whole, {"name": "actor.semio", "bytes": 1, "kind": "file"}])},
    {"name": "a link stands for a file", "components": one([file(pack, kind="link"), file(mirror)])},
    {"name": "a folder stands for a file", "components": one([file(pack), file(mirror, kind="folder")])},
    {"name": "a file is over its limit", "components": one([file(pack, pack["bytes"] + 1), file(mirror)])},
    {"name": "cancelled while the tool runs", "cancel": "semio-a", "components": one(whole)},
    {"name": "three components come back from one build", "components": many()},
    {"name": "one of three does not build, the others come back", "build": 101, "components": many(b={"wasm": 0})},
    {"name": "none of three builds", "build": 101, "components": many(a={"wasm": 0}, b={"wasm": 0}, c={"wasm": 0})},
    {"name": "every component is there, yet the build ended badly", "build": 101, "components": many()},
    {"name": "the tool refuses the first of three, the others come back", "components": many(a={"tool": 1})},
    {"name": "a file of the second is missing, the third comes back", "components": many(b={"files": [file(pack)]})},
    {"name": "cancelled at the second, the first is kept", "cancel": "semio-b", "components": many()},
    {"name": "the tool does not build for three", "toolBuild": 101, "components": many()},
]
filled = {"artifact": "/w/{output}.wasm", "output": "/w/output", "program": "/l/transpile", "wasm-opt": "/t/wasm-opt", "wasm-bindgen": "/t/wasm-bindgen", "work": "/w/scratch"}
document = {
    "refusals": [{"values": values, "expected": refusal(values)} for values in refusals],
    "jobs": [{**case, "expected": order(case)} for case in jobs],
    "words": {"filled": filled, "expected": {name: words(row, filled) for name, row in tools.items()}},
}
rendered = json.dumps(document, ensure_ascii=False, separators=(",", ":")) + "\n"
target = here / "🔣️.json"
if "--check" in sys.argv:
    sys.exit(0 if target.read_text("utf8") == rendered else 1)
target.write_text(rendered, "utf8")
