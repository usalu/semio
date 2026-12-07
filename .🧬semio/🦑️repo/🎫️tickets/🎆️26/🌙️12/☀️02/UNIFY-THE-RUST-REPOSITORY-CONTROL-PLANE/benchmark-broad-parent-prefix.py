"""🔎 Compare broad native search and query on one deep physical fixture."""
from pathlib import Path
import hashlib
import json
import os
import statistics
import subprocess
import sys
import tempfile
import time

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
routes = generated / "routes"
smoke = "--baseline-smoke" in sys.argv
subjects = [("baseline", "cc960cabb08e79992acd35444590bb39f2d083e671e48bd0f6ad5d93ac680978")]
if not smoke:
    assert len(sys.argv) == 2, "Expected the qualified successor source seal"
    successor = sys.argv[1]
    assert len(successor) == 64 and all(char in "0123456789abcdef" for char in successor), successor
    subjects.append(("candidate", successor))


def published_actor(seal):
    matches = {}
    for path in (generated / "accepted").glob("*/release-source.json"):
        raw = path.read_bytes()
        receipt = json.loads(raw)
        if receipt["source"] != seal or receipt["binary"]["name"] != "repo":
            continue
        binary = path.with_name("repo")
        artifact = receipt["binary"]
        with binary.open("rb") as stream:
            digest = hashlib.file_digest(stream, "sha256").hexdigest()
        assert binary.stat().st_size == artifact["bytes"] and digest == artifact["sha256"], path
        matches[digest] = {"binary": str(binary), "sha256": digest, "sourceSeal": seal,
            "receiptSha256": hashlib.sha256(raw).hexdigest()}
    assert len(matches) == 1, (seal, matches)
    return next(iter(matches.values()))


actors = {name: published_actor(seal) for name, seal in subjects}

with tempfile.TemporaryDirectory(prefix="prefix-", dir=generated) as physical:
    root = Path(physical)
    (root / ".🧬semio/🦑️repo").mkdir(parents=True)
    (root / "📋️project.json").write_text("{}")
    (root / "package.json").write_text('{"workspaces":[]}')
    (root / ".gitignore").write_text("private/\n!private/retained/keeper.ts\n")
    (root / "compose").mkdir()
    (root / "compose/README.md").write_text("---\nname: compose\nkind: user\n---\n\n# Compose\n")
    for group in range(2 if smoke else 32):
        branch = "domains" if group % 2 == 0 else "compose/🖥️app"
        base = root / branch / f"topic{group:02}" / "layers" / "platform" / "sources"
        for index in range(4 if smoke else 64):
            path = base / f"case{index:02}" / "modules" / "core" / "feature"
            path.mkdir(parents=True)
            (path / "project.md").write_text("# Standards evidence\n")
            (path / "index.ts").write_text("export function BrightspanEvidence(): number { return 7; }\n")
            if index % 8 == 3:
                (path / "go.mod").write_text("module fixture.test/broad\n")
    ignored = root / "private/retained"
    ignored.mkdir(parents=True)
    (ignored / "keeper.ts").write_text("export const keeper = 1;\n")
    (ignored / "OutsideIgnored.ts").write_text("export const feature = 0;\n")

    receipts = []
    cases = [
        ("broad-search", ["--lang=en", "--json", "search", "feature"], b"feature/index.ts"),
        ("broad-query", ["--lang=de", "query", "BrightspanEvidnce"], b"brightspanevidence"),
        ("narrow-section", ["--lang=en", "--json", "tree", "monorepo", "--scope", "domains/topic00", "--only-definition", "BrightspanEvidence"], b"BrightspanEvidence"),
    ]
    for name, args, oracle in cases:
        measurements = {actor: [] for actor in actors}
        contents = None
        for index in range(1) if smoke else range(-1, 5):
            for actor in list(actors)[::1 if index % 2 == 0 else -1]:
                start = time.monotonic_ns()
                result = subprocess.run([actors[actor]["binary"], "--repo", root, *args], cwd=root,
                    env={**os.environ, "SEMIO_REPO_PROFILE": "json"}, capture_output=True, timeout=90, check=True)
                elapsed = (time.monotonic_ns() - start) / 1e6
                assert oracle.lower() in result.stdout.lower(), (name, actor, result.stdout[:1000])
                assert b"outsideignored" not in result.stdout.lower(), (name, actor)
                if contents is None:
                    contents = result.stdout
                assert contents == result.stdout, (name, actor, hashlib.sha256(contents).hexdigest(),
                    hashlib.sha256(result.stdout).hexdigest())
                phases = {}
                for line in result.stderr.splitlines():
                    if line.startswith(b"{") and b'"rows"' in line:
                        phases = {row["phase"]: row["duration"] for row in json.loads(line)["rows"]}
                if index >= 0:
                    measurements[actor].append({"elapsedMs": elapsed, "phases": phases})
        receipts.append({"case":name,"stdoutSha256":hashlib.sha256(contents).hexdigest(),"stdoutBytes":len(contents),
            "medians":{actor:statistics.median(m["elapsedMs"] for m in samples) for actor,samples in measurements.items()},
            "samples":measurements})
    doc = {"actors": actors, "receipts": receipts}
    name = "search-broad-parent-prefix-smoke.json" if smoke else "search-broad-parent-prefix-public.json"
    (routes / name).write_text(json.dumps(doc,ensure_ascii=False,indent=2),encoding="utf-8")
    print(json.dumps(doc["receipts"],ensure_ascii=False))
