"""📏 Compare the member index on identical ordered, numeric and late-disorder requests."""
from hashlib import file_digest,sha256
import json
from pathlib import Path
from statistics import median
import subprocess
import sys
from time import perf_counter

try:
    from resource import getrusage,RUSAGE_CHILDREN
except ImportError:
    getrusage = None


def child_cpu():
    if getrusage is None:
        return None
    usage = getrusage(RUSAGE_CHILDREN)
    return usage.ru_utime + usage.ru_stime


def digest(path):
    with path.open("rb") as stream:
        return file_digest(stream,"sha256").hexdigest()


def request(order, count):
    names = [f"lib{i}" if order == "numeric" else f"lib{i:05}" for i in range(count)]
    if order == "late-disorder":
        names[-2:] = reversed(names[-2:])
    projects = {"app":{"root":".","targets":{"build":{"inputs":["{projectRoot}/file"]}}}}
    projects.update((name,{"root":f"lib/{name}","targets":{}}) for name in names)
    graph = {"version":1,"projects":projects,"dependencies":[{"source":"app","target":name} for name in names]}
    target = {"target":"app:build","projectOrder":list(projects),"targetOrder":["build"]}
    return json.dumps({"version":1,"operation":"task-inputs","graph":graph,"request":target},separators=(",",":")).encode()


def main():
    bins = {name:Path(path).resolve(strict=True) for name,path in zip(("eager","lazy"),sys.argv[1:3],strict=True)}
    runs = int(sys.argv[3])
    assert 3 <= runs <= 25
    initial = {name:digest(path) for name,path in bins.items()}
    assert len(set(initial.values())) == 2
    report = {"subjects":initial,"rows":[]}
    for order,count in (("ordered",32),("ordered",4096),("numeric",4096),("late-disorder",4096)):
        payload = request(order,count)
        samples = {name:[] for name in bins}
        response = None
        for trial in range(runs+1):
            ordered = list(bins) if trial % 2 == 0 else list(reversed(bins))
            for name in ordered:
                before = child_cpu()
                started = perf_counter()
                child = subprocess.run([bins[name],"--project-build-graph-v1"],input=payload,capture_output=True,timeout=30,check=True)
                elapsed = (perf_counter()-started)*1000
                after = child_cpu()
                document = json.loads(json.loads(child.stdout)["document"])
                assert document == [{"kind":"file","exclude":False,"pattern":"file"}]
                response = response or child.stdout
                assert response == child.stdout
                if trial:
                    samples[name].append({"elapsedMs":elapsed,"cpuMs":None if before is None else (after-before)*1000})
        row = {"order":order,"members":count,"requestSha256":sha256(payload).hexdigest(),"responseSha256":sha256(response).hexdigest(),"samples":samples}
        row["median"] = {name:{field:median(chosen) if (chosen:=[row[field] for row in values if row[field] is not None]) else None for field in ("elapsedMs","cpuMs")} for name,values in samples.items()}
        report["rows"].append(row)
    assert initial == {name:digest(path) for name,path in bins.items()}
    print(json.dumps(report,indent=2))


if __name__ == "__main__":
    main()
