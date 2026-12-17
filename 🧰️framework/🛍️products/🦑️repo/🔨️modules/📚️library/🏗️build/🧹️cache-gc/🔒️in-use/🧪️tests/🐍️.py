"""🐍️ Independent oracle of the in-use verdict: reads cases of {path, claims} and prints [action, reason] for each, with Python's own path normalisation."""
import json,sys,posixpath
ORDER=["live-pin","lease","symlink-consumer"]
def norm(p):
    q=posixpath.normpath(p.replace("\\","/"))
    return "/" if q in ("","//") else q
def within(a,b):
    return a==b or b=="/" or a.startswith(b+"/")
def decide(case):
    path=norm(case["path"])
    hits=[c["kind"] for c in case["claims"] if within(norm(c["target"]),path) or within(path,norm(c["target"]))]
    for kind in ORDER:
        if kind in hits: return ["keep",kind]
    return ["delete","free"]
print(json.dumps([decide(c) for c in json.load(sys.stdin)]))
