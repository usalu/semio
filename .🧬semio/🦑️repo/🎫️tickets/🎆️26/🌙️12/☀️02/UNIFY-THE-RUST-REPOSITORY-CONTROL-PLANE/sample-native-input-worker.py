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
parser.add_argument("--runs", type=int, default=9)
options = parser.parse_args()
programs = [path.resolve() for path in options.programs]
for count in options.sizes:
    projects = {"app": {"root":".","targets":{"build":{"inputs":["{projectRoot}/file"]}}}}
    for i in range(count):
        projects[f"lib{i}"] = {"root":f"lib/{i}","targets":{}}
    edges = [{"source":"app","target":f"lib{i}"} for i in range(count)]
    payload = json.dumps({"version":1,"operation":"task-inputs","graph":{"version":1,"projects":projects,"dependencies":edges},
                          "request":{"target":"app:build","projectOrder":list(projects),"targetOrder":["build"]}}, separators=(",",":")).encode()
    import os
    import signal
    with subprocess.Popen([programs[0],"--project-build-graph-v1"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE) as child:
        try:
            child.stdin.write(payload)
            child.stdin.close()
            time.sleep(3)
            print("status before sampling",child.poll(),flush=True)
            if child.poll() is None:
                result=subprocess.run(["/usr/bin/sample",str(child.pid),"1","2","-file",str(Path(__file__).parent/"🗑️generated/native-input-installed.sample")],capture_output=True,timeout=10)
                print(result.stderr.decode()[-320:])
        finally:
            if child.poll() is None: child.terminate()
