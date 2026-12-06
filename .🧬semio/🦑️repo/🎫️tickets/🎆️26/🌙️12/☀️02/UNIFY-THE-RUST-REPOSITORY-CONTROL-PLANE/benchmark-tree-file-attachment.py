"""🌳 Benchmark real file nodes in a sibling-heavy public tree."""
from pathlib import Path
import hashlib, json, os, statistics, subprocess, sys, tempfile, time
ticket = Path(__file__).parent
routes = ticket / "🗑️generated/routes"
actors = {key: json.loads((routes / filename).read_bytes())["binary"] for key, filename in [
    ("before","tree-projection-subject.json"), ("after","tree-assembly-subject.json")
]}
with tempfile.TemporaryDirectory(prefix="attach-", dir=os.environ["SEMIO_TEST_ARTIFACT_DIR"]) as tmp:
    root = Path(tmp)
    (root / ".🧬semio/🦑️repo").mkdir(parents=True)
    (root / "📋️project.json").write_text("{}")
    (root / "package.json").write_text('{"workspaces":[]}')
    expected = set()
    for i in range(64):
        group = root / f"group{i:02}"
        group.mkdir()
        for j in range(12):
            name = f"entry{j:02}.ts"
            (group/name).write_text("export const item = 1;\n")
            expected.add(f"group{i:02}/{name}")
    samples = {"before":[],"after":[]}
    def files(node):
        if node["Kind"] == "file": yield node["Data"]["path"]
        for child in node["Children"] or []: yield from files(child)
    content = None
    for run in range(4):
        for role in (["before","after"] if run%2 == 0 else ["after","before"]):
            started = time.monotonic()
            result = subprocess.run([actors[role], "--repo", root, "--lang=en", "--json", "tree","monorepo","--only-file"], cwd=root, capture_output=True, check=True, timeout=60)
            samples[role].append(round(1000*(time.monotonic()-started),2))
            paths = list(files(json.loads(result.stdout)))
            assert len(paths) == len(expected) and set(paths) == expected
            if content is None: content = result.stdout
            assert content == result.stdout
    report = {"files":len(expected),"actors":actors,"outputSha256":hashlib.sha256(content).hexdigest(),"samplesMs":samples,"medianMs":{k:statistics.median(v) for k,v in samples.items()}}
    (routes/"tree-file-attachment-benchmark.json").write_text(json.dumps(report,indent=2))
    print(report["medianMs"])
