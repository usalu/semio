#!/usr/bin/env python3
"""🧪️ Plants one difference of each kind and holds the expansion and the globs against the case files of the repository: python3 -I compare-graphs.test.py <repository>"""
import copy, hashlib, importlib.util, json, subprocess, sys, tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("graphs", HERE / "compare-graphs.py")
sys.dont_write_bytecode = True
graphs = importlib.util.module_from_spec(spec)
spec.loader.exec_module(graphs)
root = Path(sys.argv[1]).resolve()
build = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
case = json.loads((HERE / "compare-graphs.case.json").read_text("utf-8"))

for row in case["kinds"]:
    assert graphs.kind(row["name"], row["target"]) == row["kind"], row
live = build / "🕸️graph/🕰️generations/📖️documents/🏃️native-runs/🧪️tests/🔣️.json"
schema = json.loads((build / "🕸️graph/🏭️native-producer/🧬️schema/🔣️.json").read_text("utf-8"))["definitions"]
assert "NativeRuns" not in schema or tuple(schema["NativeRuns"]["const"]["verbs"]) == graphs.VERBS, "the schema names other verbs"
assert not live.exists() or json.loads(live.read_text("utf-8"))["kinds"] == case["kinds"], "the reader has other kinds"

globs = json.loads((build / "🕸️graph/🚚️input-inference/compaction.json").read_text("utf-8"))["globs"]
for pattern, path, expected in globs:
    found = graphs.matcher(pattern)
    assert (None if found is None else bool(found.fullmatch(path))) == expected, (pattern, path, expected)

corpus = json.loads((build / "🧮️task-model/📥️declared-inputs/🧪️tests/🔣️.json").read_text("utf-8"))
names = {"file": lambda row: ("exclude" if row["exclude"] else "file", row["pattern"]), "environment": lambda row: ("env", row["name"]), "runtime": lambda row: ("runtime", row["command"]), "dependency-outputs": lambda row: ("dependency-outputs",)}
with tempfile.TemporaryDirectory() as scratch:
    path = Path(scratch).resolve() / "graph.json"
    path.write_text(json.dumps(corpus["graph"]), "utf-8")
    side = graphs.Side(path)
    for task, rows in corpus["projections"].items():
        project, name = task.split(":")[:2]
        inputs = side.target(project, name).get("inputs")
        found = {row[:1] if row[0] == "dependency-outputs" else row for row in side.expand(project, graphs.DEFAULT if inputs is None else inputs) if row[0] not in ("unsupported", "external")}
        assert found == {names[row["kind"]](row) for row in rows if row["kind"] in names}, task

with tempfile.TemporaryDirectory() as scratch:
    path = Path(scratch).resolve() / "graph.json"
    path.write_text(json.dumps({"projects": {name: {} for name in "abcdt"}, "dependencies": [], "nativeClosures": {"a": {"direct": ["b", "c"], "tests": ["b", "c", "t"]}, "b": {"direct": ["d"]}, "c": {"direct": ["d", "a"]}, "d": {"direct": []}}}), "utf-8")
    side = graphs.Side(path)
    for tests, owners in ((False, "bcd"), (True, "bcdt")):
        assert side.steps("a", {"input": "sources", "projects": {"closureOf": "a", "tests": tests}}) == (None, [(owner, "sources", False) for owner in owners]), tests
    assert side.steps("a", {"input": "sources", "projects": {"closureOf": "x", "tests": False}})[0][0] == "unsupported"

digests, text = {}, json.dumps(case["graph"])
for name, document in case["closures"].items():
    digests[name] = hashlib.sha256(json.dumps(document).encode()).hexdigest()


def filled(value):
    text = json.dumps(value)
    for name, digest in digests.items():
        text = text.replace(f"<{name}>", digest)
    return json.loads(text)


def assembled(document, folder):
    """🔏️ The same document as a sealed generation whose closure references are stored file lists."""
    rows, lists, place = [], {}, 0
    for name, digest in digests.items():
        line = json.dumps({"kind": "list", "files": ["{workspaceRoot}/" + path for path in case["closures"][name]["files"]]}, ensure_ascii=False, separators=(",", ":")).encode() + b"\n"
        lists[f"SEMIO_SOURCE_CLOSURE_{digest}"] = {"fileList": hashlib.sha256(line).hexdigest(), "length": len(line), "offset": place}
        rows.append(line)
        place += len(line)
    refer = lambda value: lists.get(value.get("env"), value)
    line = lambda row: json.dumps(json.loads(json.dumps(row), object_hook=refer), ensure_ascii=False, separators=(",", ":")).encode() + b"\n"
    rows += [line({"kind": "member", "name": name, "fragment": "f", "project": project}) for name, project in sorted(document["projects"].items())]
    rows.append(line({"kind": "end", **{key: value for key, value in document.items() if key != "projects"}}))
    body = b"".join(rows)
    digest = hashlib.sha256(body).hexdigest()
    manifest = json.dumps({"assembly": {"sha256": digest}}).encode()
    name = hashlib.sha256(manifest).hexdigest()
    [(folder / part).mkdir(parents=True) for part in ("m", "o")]
    (folder / "o" / f"{digest}.graph").write_bytes(body)
    (folder / "m" / f"{name}.json").write_bytes(manifest)
    (folder / "current.json").write_text(json.dumps({"manifest": name}), "utf-8")


for row in case["cases"]:
    with tempfile.TemporaryDirectory() as scratch:
        scratch = Path(scratch).resolve()
        closures = scratch / "closures"
        closures.mkdir()
        [(closures / f"{digests[name]}.json").write_text(json.dumps(document)) for name, document in case["closures"].items()]
        measure, subject = filled(case["graph"]), filled(case["graph"])
        for *place, value in filled(row["edits"]):
            spot = subject
            for part in place[:-1]:
                spot = spot[part]
            if value is None:
                del spot[place[-1]]
            else:
                spot[place[-1]] = value
        [(scratch / f"{name}.json").write_text(json.dumps(graph), "utf-8") for name, graph in (("typescript", measure), ("native", subject))]
        [assembled(graph, scratch / name) for name, graph in (("typescript", measure), ("native", subject))]
        for results, form in (("documents", ("typescript.json", "native.json")), ("sealed", ("typescript", "native"))):
            done = subprocess.run([sys.executable, "-I", str(HERE / "compare-graphs.py"), str(root), *(str(scratch / name) for name in (*form, results)), f"--closures={closures}"], capture_output=True, text=True)
            assert done.returncode == 0, (row["name"], form, done.stderr)
            kinds = json.loads((scratch / results / "evidence.json").read_text("utf-8"))["kinds"]
            found = [json.loads(line) for line in (scratch / results / "differences.jsonl").read_text("utf-8").splitlines()]
            assert sorted(name for name, counts in kinds.items() if counts["closed"]) == row["closed"], (row["name"], form, kinds, found)
            for field, key in (("moreInputs", "more"), ("lessCached", "less")):
                assert {name: counts[field] for name, counts in kinds.items() if counts[field]} == row.get(key, {}), (row["name"], form, field, kinds)
            assert sorted({(entry["task"], entry["reason"], entry["rule"]) for entry in found}) == sorted(map(tuple, row["differences"])), (row["name"], form, found)
        print("ok", row["name"])
print(f"{len(case['cases'])} planted cases in both forms, {len(case['kinds'])} kinds, {len(globs)} globs, {len(corpus['projections'])} expansions hold")
