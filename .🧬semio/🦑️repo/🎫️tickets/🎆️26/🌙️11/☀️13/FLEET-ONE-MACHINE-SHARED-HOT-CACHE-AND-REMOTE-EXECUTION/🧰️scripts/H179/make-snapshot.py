"""H179: writes the snapshot a worker without git needs for the real-table proof: the tracked files and git's ignore answer for every output probe. usage (cwd = checkout): python3 make-snapshot.py <oracle.py> <out.json>"""
import importlib.util,json,subprocess,sys
spec=importlib.util.spec_from_file_location("oracle",sys.argv[1]);m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
files=[x for x in subprocess.run(["git","ls-files","-z","-c","-o","--exclude-standard"],capture_output=True,text=True).stdout.split("\0") if x]
fs=set(files);probes=set();prefixes=set()
for f in files:
    if f.endswith("/📋️project.json") or f=="📋️project.json":
        try:j=json.load(open(f))
        except Exception:continue
        root=f.rsplit("/",1)[0] if "/" in f else ""
        for t in (j.get("targets") or {}).values():
            for o in t.get("outputs") or []:
                if isinstance(o,str) and not o.startswith("!"):
                    for s in m.shapes(o,root,fs):probes.add(m.probe(s));prefixes.add("/".join(m.literal_prefix(s)))
def check(ps):
    if not ps:return set()
    r=subprocess.run(["git","check-ignore","--stdin","-z","--no-index"],input="\0".join(ps)+"\0",capture_output=True,text=True)
    if r.returncode in(0,1):return set(x for x in r.stdout.split("\0") if x)
    if len(ps)==1:return set()
    h=len(ps)//2;return check(ps[:h])|check(ps[h:])
import bisect
srt=sorted(files);keep=set(f for f in files if f.endswith(('/📋️project.json','/Cargo.toml','/📜️script.ts')) or f in('nx.json','📋️project.json'))
for pre in prefixes:
    if not pre:continue
    keep.add(pre) if pre in fs else None
    i=bisect.bisect_left(srt,pre+"/")
    while i<len(srt) and srt[i].startswith(pre+"/"):keep.add(srt[i]);i+=1
files=sorted(keep)
ignored=sorted(check(sorted(probes)))
json.dump({"files":files,"ignored":ignored},open(sys.argv[2],"w"),ensure_ascii=False)
print(len(files),len(probes),len(ignored))
