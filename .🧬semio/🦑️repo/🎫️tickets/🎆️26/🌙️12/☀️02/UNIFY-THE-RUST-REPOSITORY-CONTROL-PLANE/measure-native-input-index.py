"""📥 Measure ordinary worker startup, validation, selection and expansion with identical graph bytes."""
import argparse
import json
import statistics
import subprocess
import time
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument("programs", nargs="+", type=Path)
parser.add_argument("--sizes", nargs="+", type=int, default=[32,4096])
parser.add_argument("--sort-keys", action="store_true")
parser.add_argument("--runs", type=int, default=9)
options = parser.parse_args()
programs = [path.resolve() for path in options.programs]
for count in options.sizes:
    projects = {"app": {"root":".","targets":{"build":{"inputs":["{projectRoot}/file"]}}}}
    for i in range(count):
        projects[f"lib{i}"] = {"root":f"lib/{i}","targets":{}}
    edges = [{"source":"app","target":f"lib{i}"} for i in range(count)]
    payload = json.dumps({"version":1,"operation":"task-inputs","graph":{"version":1,"projects":projects,"dependencies":edges},
                          "request":{"target":"app:build","projectOrder":list(projects),"targetOrder":["build"]}}, separators=(",",":"),sort_keys=options.sort_keys).encode()
    timings = {path:[] for path in programs}
    for iteration in range(options.runs+1):
        for path in programs[::1 if iteration%2 == 0 else -1]:
            start = time.monotonic()
            result = subprocess.run([path,"--project-build-graph-v1"],input=payload,capture_output=True,timeout=30,check=True)
            elapsed = time.monotonic()-start
            document = json.loads(json.loads(result.stdout)["document"])
            assert document == [{"kind":"file","exclude":False,"pattern":"file"}]
            if iteration: timings[path].append(elapsed*1000)
    print(count,len(payload),[(path.parent.name,round(statistics.median(rows),2)) for path,rows in timings.items()],flush=True)
