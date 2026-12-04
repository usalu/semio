"""⏱️ Measure warm installed process startup and the compiled route report."""
import json
import statistics
import subprocess
import sys
import time
from pathlib import Path
binary,root=map(Path,sys.argv[1:])
samples={name:[] for name in ("help","version","routes")}
commands={"help":["--help"],"version":["--version"],"routes":["doctor","--build-routes","--json"]}
for _ in range(25):
    for name,args in commands.items():
        started=time.perf_counter()
        result=subprocess.run([binary,"--repo",root,*args],capture_output=True,check=True)
        samples[name].append((time.perf_counter()-started)*1000)
        if name=="routes": data=json.loads(result.stdout);size=len(result.stdout)
print(json.dumps({key:{"medianMs":statistics.median(values),"p95Ms":sorted(values)[23]} for key,values in samples.items()}))
print(json.dumps({"bytes":size,"operations":len(data["operations"]),"subcommands":sum(len(r["subcommands"]) for r in data["operations"]),"globalFlags":len(data["globalFlags"]),"dispatchExamples":len(data["examples"])}))
