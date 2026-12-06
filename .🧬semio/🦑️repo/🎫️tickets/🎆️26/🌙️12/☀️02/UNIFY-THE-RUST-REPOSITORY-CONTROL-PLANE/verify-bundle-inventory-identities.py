"""🌳 Compare complete public file and folder identity projections in grouped bundles."""
from pathlib import Path
import hashlib,json,statistics,subprocess,sys,tempfile,time
t=Path(__file__).parent;g=t/"🗑️generated"
base=next(Path(x) for x in (t/"query-export-release-materials.txt").read_text().splitlines() if "🚶️walk/📋️inventory" in x).parents[2]
spec=json.loads(next(base.rglob("grouped-bundles.json")).read_bytes())
actors=[Path(p).resolve() for p in sys.argv[1:]]
sha=lambda b:hashlib.sha256(b).hexdigest()
results={"binaries":[sha(p.read_bytes()) for p in actors],"runs":{}}
with tempfile.TemporaryDirectory(prefix="owners-",dir=g) as location:
    root=Path(location)
    for entry in spec["entries"]:
        target=root/entry["path"];target.parent.mkdir(parents=True,exist_ok=True);target.write_text(entry["content"])
    (root/".🧬semio/🦑️repo").mkdir(parents=True)
    (root/"📋️project.json").write_text("{}")
    for bundle in spec["bundles"]:
        for directory in range(20):
            for file in range(40):
                p=root/bundle["root"]/f"group-{directory}"/f"f-{file}.rs";p.parent.mkdir(exist_ok=True,parents=True);p.write_bytes(b"")
    for flag in ("--only-file","--only-folder"):
        ref=None;samples=[[] for p in actors]
        for rep in range(4):
            for i in (range(len(actors)) if rep%2==0 else reversed(range(len(actors)))):
                start=time.monotonic_ns();res=subprocess.run([actors[i],"--repo",root,"--lang=en","--json","tree","monorepo",flag],capture_output=True,check=True,timeout=60,cwd=root)
                samples[i].append((time.monotonic_ns()-start)/1e6)
                if ref is None:ref=res.stdout
                assert ref==res.stdout
        stack=[json.loads(ref)];count=0
        while stack:
            node=stack.pop()
            if node["Kind"]==flag[7:]:count+=1
            stack.extend(node.get("Children") or [])
        assert count>=len(spec["bundles"])*(800 if flag.endswith("file") else 20),(flag,count)
        results["runs"][flag]=dict(count=count,sha256=sha(ref),medianMs=list(map(statistics.median,samples)),samplesMs=samples)
    for key,args in {
        "folder-name-search":["group-1","--only-folder"],
        "scoped-folders":["--scope",spec["bundles"][0]["root"],"--only-folder"],
        "file-scope":["--scope",spec["bundles"][0]["root"]+"/group-1/f-1.rs","--only-folder"],
        "file-name-search":["f-19.rs","--only-folder"],
    }.items():
        outputs=[subprocess.check_output([actor,"--repo",root,"--lang=en","--json","tree","monorepo",*args],cwd=root,timeout=60) for actor in actors]
        assert all(out==outputs[0] for out in outputs)
        stack=[json.loads(outputs[0])];count=0
        while stack:
            node=stack.pop();count+=node["Kind"]=="folder";stack.extend(node.get("Children") or [])
        if key in ("folder-name-search","scoped-folders"):assert count>0
        if key=="file-scope":assert count==0
        results.setdefault("scopeAndSearch",{})[key]={"folders":count,"sha256":sha(outputs[0])}
(g/"routes/bundle-owner-public.json").write_text(json.dumps(results,indent=2))
print({flag:(data["count"],data["medianMs"]) for flag,data in results["runs"].items()})
