"""🧪 Exercise two native typecheck workflow channels in the same paired checkout."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

binary, area = map(Path, sys.argv[1:3])
expected = sys.argv[3]
root = Path.cwd().resolve()
tools = json.loads(subprocess.check_output(["repo", "tools", "list", "--json"], cwd=root))
bun = next(row["command"] for row in tools if row["id"] == "bun")
typescript = root / "node_modules/typescript/lib/tsc.js"
area.mkdir(parents=True, exist_ok=True)
cache = area / "c"
physical_cache = cache / hashlib.sha256(str(root).encode()).hexdigest()[:12]
environment = dict(os.environ, SEMIO_TYPECHECK_CACHE=str(cache))
if expected == "collision":
    argument, ready = "--run-local-repo-typecheck-v1", "repo-typecheck-local-v1"
else:
    contract = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🏃️local/🔣️.json"
    port = json.loads(contract.read_text())["definitions"]["Port"]["const"]
    argument, ready = port["argument"], port["ready"]

input_a, input_b = (area / "a.ts", area / "b.ts")
input_a.write_text("export const a: number = 1;\n")
input_b.write_text("export const b: number = false;\n")

def start(path):
    worker = subprocess.Popen([binary, argument], cwd=root, env=environment,
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    assert worker.stdin is not None and worker.stdout is not None
    if worker.stdout.readline().strip() != ready.encode():
        raise RuntimeError(worker.stderr.read())
    def send(value):
        worker.stdin.write((json.dumps(value) + "\n").encode())
        worker.stdin.flush()
    send(dict(version=1, cache=str(physical_cache), language="en", noImporters=True,
              allErrors=False, declarations=False, paths=[str(path)], directory=str(root), live=str(root)))
    for _ in range(10):
        row = json.loads(worker.stdout.readline())
        if row["kind"] == "notice":
            continue
        if row["kind"] == "record":
            send(dict(version=1, error=None))
            continue
        if row["kind"] == "prepare":
            suffix = "-" + row["selection"] if "selection" in row else ""
            name = str(physical_cache / (row["project"] + suffix + ".tsconfig.json"))
            return worker, Path(name)
        raise RuntimeError(row)
    raise RuntimeError("The workflow did not request compilation")

def inspect(config):
    parsed = subprocess.run([bun, typescript, "--showConfig", "-p", config], cwd=root,
                            stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=15, check=True)
    data = json.loads(parsed.stdout)
    files = [(config.parent / path).resolve() for path in data["files"]]
    return files, (config.parent / data["compilerOptions"]["tsBuildInfoFile"]).resolve()

workers = []
try:
    one, first = start(input_a)
    workers.append(one)
    before, initial_info = inspect(first)
    two, second = start(input_b)
    workers.append(two)
    after, rewritten_info = inspect(first)
    other, second_info = inspect(second)
    assert before == [input_a.resolve()] and other == [input_b.resolve()], (before, other)
    collision = first == second and after == other and initial_info == second_info
    isolated = first != second and after == before and initial_info != second_info and rewritten_info == initial_info
    assert (collision if expected == "collision" else isolated), (first, second, before, after, initial_info, second_info)
    print(json.dumps({"collision": collision, "isolated": isolated, "sameProject": True, "before": [path.name for path in before],
                      "firstWhileSecondWaits": [path.name for path in after], "second": [path.name for path in other],
                      "sharedBuildInfo": initial_info == second_info}))
finally:
    for worker in workers:
        if worker.stdin:
            worker.stdin.close()
            worker.stdin = None
        worker.terminate()
        try:
            worker.communicate(timeout=5)
        except subprocess.TimeoutExpired:
            worker.kill()
            worker.communicate(timeout=5)
