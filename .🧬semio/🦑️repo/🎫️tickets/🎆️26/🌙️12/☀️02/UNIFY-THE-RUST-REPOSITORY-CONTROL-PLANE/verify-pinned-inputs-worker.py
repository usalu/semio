"""📥️ Exercise the real compiled pinned task input worker with independent addressed records."""

import argparse
import gzip
import hashlib
import json
import os
import signal
import subprocess
import tempfile
import time
from pathlib import Path


def json_bytes(value):
    return json.dumps(value, separators=(",", ":"), ensure_ascii=False).encode()


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("fixture", type=Path)
    parser.add_argument("wire", type=Path)
    parser.add_argument("scratch", type=Path)
    args = parser.parse_args()
    fixture = json.loads(args.fixture.read_bytes())
    policy = json.loads(args.wire.read_bytes())["definitions"]["Transport"]["const"]
    records = {row["digest"]: bytes.fromhex(row["hex"]) for row in fixture["records"]}
    manifest = json.loads(fixture["closed"]["json"])
    projects = {
        name: json.loads(gzip.decompress(records[digest]))
        for name, digest in manifest["projects"]
    }
    dependencies = [
        {key: edge[key] for key in ("source", "target")}
        for digest in manifest["dependencies"] for edge in json.loads(gzip.decompress(records[digest]))
    ]
    assert all(sha256(data) == digest for digest, data in records.items())
    assert manifest["graph"]["version"] == 1
    with tempfile.TemporaryDirectory(prefix="ri-", dir=args.scratch) as root:
        root = Path(root).resolve()
        workspace, store = root / "w", root / "store"
        snapshots = store / "snapshots"
        workspace.mkdir()
        snapshots.mkdir(parents=True)
        for digest, data in records.items():
            (snapshots / f"{digest}.gz").write_bytes(data)

        def publish(task):
            project, target = task.split(":")
            selection = {"kind": "tasks", "tasks": [{"project": project, "target": target}], "excludeDependencies": True}
            manifest["graph"]["admission"] = {"selection": selection}
            data = json_bytes(manifest)
            digest = sha256(data)
            path = snapshots / f"{digest}.json"
            path.write_bytes(data)
            return {"version": 1, "workspace": str(workspace), "store": str(store), "digest": digest, "target": task, "selection": selection}, path

        def run(request, argument=None, directory=workspace, language="en"):
            return subprocess.run(
                [args.binary, argument or policy["argument"]], input=json_bytes(request), cwd=directory,
                env={**os.environ, "SEMIO_LANGUAGE": language}, capture_output=True, timeout=5,
            )

        checks = 0
        for language in ("en", "de"):
            for task in ("beta:build", "beta:absent", "gamma:build"):
                request, _ = publish(task)
                projected = run(request, language=language)
                order = list(dict.fromkeys(target for project in projects.values() for target in project["targets"]))
                graph_projects = {
                    name: {key: project[key] for key in ("root", "targets", "tags", "namedInputs") if key in project}
                    for name, project in projects.items()
                }
                oracle = run({
                    "version": 1, "operation": "task-inputs",
                    "graph": {"version": 1, "namedInputs": manifest["graph"]["namedInputs"], "projects": graph_projects, "dependencies": dependencies},
                    "request": {"target": task, "projectOrder": list(projects), "targetOrder": order},
                }, "--project-build-graph-v1", language=language)
                assert projected.returncode == oracle.returncode == 0, (projected.stderr, oracle.stderr)
                assert projected.stdout == oracle.stdout and not projected.stderr, task
                checks += 1

        request, pin = publish("beta:build")
        for altered, directory in [
            ({**request, "workspace": str(root)}, workspace),
            ({**request, "store": str(root)}, workspace),
            ({**request, "digest": "0" * 64}, workspace),
            ({**request, "target": "alpha:build"}, workspace),
            ({**request, "target": "beta:build:other"}, workspace),
            ({**request, "selection": {**request["selection"], "tasks": [{"project": "alpha", "target": "build"}]}}, workspace),
        ]:
            refused = run(altered, directory=directory)
            assert (refused.returncode, refused.stdout, refused.stderr) == (policy["unavailable"], b"", b"")
            checks += 1
        data = pin.read_bytes()
        pin.write_bytes(data + b"\n")
        assert run(request).returncode == policy["unavailable"]
        pin.write_bytes(data)
        alias = pin.with_suffix(".alias")
        os.link(pin, alias)
        assert run(request).returncode == policy["unavailable"]
        alias.unlink()
        record = snapshots / next(iter(records))
        record = record.with_suffix(".gz")
        replacement = record.with_suffix(".replacement")
        record.rename(replacement)
        record.symlink_to(replacement.name)
        assert run(request).returncode == policy["unavailable"]
        checks += 3

        if os.name == "posix":
            with subprocess.Popen(
                [args.binary, policy["argument"]], cwd=workspace,
                stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
            ) as worker:
                worker.stdin.write(json_bytes(request))
                worker.stdin.flush()
                time.sleep(0.10)
                assert worker.poll() is None
                worker.send_signal(signal.SIGINT)
                worker.wait(timeout=2)
                stdout, stderr = worker.communicate(timeout=2)
                assert (worker.returncode, stdout, stderr) == (130, b"", b"")
                checks += 1
    print(json.dumps({"checks": checks, "bilingualWorkerParity": True, "binaryDigest": sha256(args.binary.read_bytes())}))


if __name__ == "__main__":
    main()
