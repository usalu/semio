#!/usr/bin/env python3
"""🧪️ Plants one fault of each kind in the seal of a small repository and expects exactly its finding: python3.11+ -I check-against-sources.test.py"""
import copy, hashlib, json, subprocess, sys, tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
FILES = {
    "Cargo.toml": '[workspace]\nmembers = ["a", "b"]\n[workspace.dependencies]\nb = { path = "b" }\n', "Cargo.lock": "",
    "a/Cargo.toml": '[package]\nname = "a"\n[lib]\npath = "🦀️.rs"\n[dependencies]\nb = { workspace = true }\n[dev-dependencies]\nc = { path = "../c" }\n',
    "a/🦀️.rs": '// mod ghost;\nmod one;\n#[path = "deep/\\u{74}wo.rs"]\npub mod two;\nmod inner { mod leaf; }\nconst T: &str = include_str!("text.json");\nconst M: &str = "mod phantom;";\n#[cfg(test)]\nmod tests { const C: &str = include_str!("case.json"); mod law; }\n',
    "a/one.rs": "mod below;", "a/one/below.rs": "", "a/deep/two.rs": "mod beside;", "a/deep/beside.rs": "", "a/inner/leaf.rs": "", "a/text.json": "", "a/case.json": "", "a/tests/law.rs": "",
    "a/📋️project.json": json.dumps({"name": "app", "implicitDependencies": ["tool"], "targets": {"check": {"options": {"command": "repo ./📜️script.ts check"}}, "pack": {"options": {"command": "repo ./📜️script.ts pack"}, "outputs": ["{projectRoot}/out"], "dependsOn": ["^check"]}}}),
    "a/📜️script.ts": 'import { x } from "./help.ts";\nimport type { Y } from "./types.ts";\n', "a/help.ts": 'export * from "../tool/run.ts";\n', "a/types.ts": "",
    "b/Cargo.toml": '[package]\nname = "b"\n', "b/src/lib.rs": "", "c/Cargo.toml": '[package]\nname = "c"\n', "c/src/lib.rs": "",
    "tool/📋️project.json": json.dumps({"name": "tool", "targets": {}}), "tool/run.ts": "",
}
A = ["a/Cargo.toml", "a/🦀️.rs", "a/one.rs", "a/one/below.rs", "a/deep/two.rs", "a/deep/beside.rs", "a/inner/leaf.rs", "a/text.json"]
B, C, SCRIPTS = ["b/Cargo.toml", "b/src/lib.rs"], ["c/Cargo.toml", "c/src/lib.rs"], ["a/📜️script.ts", "a/help.ts", "tool/run.ts"]
LISTS = {"check": ["Cargo.lock", *A, *SCRIPTS], "test": ["Cargo.lock", *A, "a/case.json", "a/tests/law.rs", *C], "b": ["Cargo.lock", *B], "c": ["Cargo.lock", *C], "pack": SCRIPTS}
target = lambda name, command=None, **more: {"execution": {"kind": "command", **({"command": command} if command else {})}, "cache": True, "outputs": [], "inputs": [{"list": name}], **more}
near = {"input": "sources", "projects": {"closureOf": "app", "tests": False}}
crate = lambda name: {"root": name, "namedInputs": {"sources": [{"list": name}]}, "targets": {key: target(name) for key in ("build", "check", "test")}}
GRAPH = {"projects": {
    "app": {"root": "a", "namedInputs": {}, "targets": {
        "check": target("check", "repo ./📜️script.ts check", inputs=[{"list": "check"}, near]), "build": target("check", inputs=[{"list": "check"}, near]), "test": target("test", inputs=[{"list": "test"}, near]),
        "pack": target("pack", "repo ./📜️script.ts pack", outputs=["{projectRoot}/out"], dependsOn=["^check"])}},
    "b": crate("b"), "c": crate("c"), "tool": {"root": "tool", "namedInputs": {}, "targets": {}}},
    "dependencies": [{"source": "app", "target": name} for name in ("b", "c", "tool")], "nativeClosures": {"app": {"direct": ["b"], "tests": ["b", "c"]}, "b": {"direct": []}, "c": {"direct": []}}}


def drop(place, key):
    def change(graph, lists):
        spot = {"graph": graph, "lists": lists}
        for part in place:
            spot = spot[part]
        spot.remove(key) if isinstance(spot, list) else spot.pop(key)
    return change


APP = ["graph", "projects", "app"]
CASES = [("the seal as it should be", lambda graph, lists: None, []),
    ("a project is missing", drop(["graph", "projects"], "c"), [("edge missing", "app"), ("project missing in the seal", "c")]),
    ("a target is missing", drop([*APP, "targets"], "pack"), [("target missing", "app:pack")]),
    ("an edge is missing", drop(["graph", "dependencies"], {"source": "app", "target": "b"}), [("edge missing", "app")]),
    ("a module below a module is missing", drop(["lists", "check"], "a/one/below.rs"), [("input missing", "app:build"), ("input missing", "app:check")]),
    ("a test file is missing", drop(["lists", "test"], "a/case.json"), [("input missing", "app:test")]),
    ("the sources of a dependency are missing", drop(["graph", "nativeClosures", "app", "direct"], "b"), [("input missing", "app:build"), ("input missing", "app:check"), ("input missing", "app:test")]),
    ("an imported script is missing", drop(["lists", "pack"], "tool/run.ts"), [("input missing", "app:pack")]),
    ("an output is missing", drop([*APP, "targets", "pack", "outputs"], "{projectRoot}/out"), [("outputs missing", "app:pack")]),
    ("a target dependency is missing", drop([*APP, "targets", "pack", "dependsOn"], "^check"), [("dependsOn missing", "app:pack")]),
    ("another command", lambda graph, lists: graph["projects"]["app"]["targets"]["pack"]["execution"].update(command="repo x"), [("command", "app:pack")]),
    ("another folder", lambda graph, lists: graph["projects"]["tool"].update(root="tools"), [("project at another place", "tool")]),
]

for name, change, expected in CASES:
    with tempfile.TemporaryDirectory() as scratch:
        scratch = Path(scratch).resolve()
        for path, text in FILES.items():
            (scratch / "tree" / path).parent.mkdir(parents=True, exist_ok=True)
            (scratch / "tree" / path).write_text(text, "utf-8")
        graph, lists = copy.deepcopy(GRAPH), copy.deepcopy(LISTS)
        change(graph, lists)
        rows, held = [], {}
        spell = lambda value: json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode() + b"\n"
        for key, files in lists.items():
            rows.append(spell({"kind": "list", "files": ["{workspaceRoot}/" + path for path in files]}))
            held[key] = {"fileList": hashlib.sha256(rows[-1]).hexdigest()}
        graph = json.loads(json.dumps(graph), object_hook=lambda value: held[value["list"]] if "list" in value else value)
        rows += [spell({"kind": "member", "name": key, "fragment": "f", "project": row}) for key, row in graph["projects"].items()]
        rows.append(spell({"kind": "end", "dependencies": graph["dependencies"], "nativeClosures": graph["nativeClosures"], "namedInputs": {}, "unavailable": []}))
        body = b"".join(rows)
        seal, result = scratch / f"{hashlib.sha256(body).hexdigest()}.graph", scratch / "result.json"
        seal.write_bytes(body)
        record = scratch / "deps"
        record.mkdir()
        (record / "a-1f.d").write_text(f"x/liba-1f.rmeta: {scratch}/tree/a/🦀️.rs {scratch}/tree/a/one/below.rs\n", "utf-8")
        done = subprocess.run([sys.executable, "-I", str(HERE / "check-against-sources.py"), str(scratch / "tree"), str(seal), str(result), f"--compiled={record}"], capture_output=True, text=True)
        assert result.exists(), (name, done.stderr)
        document = json.loads(result.read_text("utf-8"))
        found = sorted((row["kind"], row["task"]) for row in document["findings"] if row["kind"] != "compiled input missing" and not row["kind"].endswith("to read)"))
        assert found == sorted(expected) and done.returncode == int(bool(expected)), (name, document)
        compiled = [row["detail"]["first"] for row in document["findings"] if row["kind"] == "compiled input missing"]
        assert compiled == ([["a/one/below.rs"]] if name.startswith("a module") else []) and document["counts"]["compiled crates"] == 1, (name, document)
        print("ok", name)
print(f"{len(CASES)} cases hold")
