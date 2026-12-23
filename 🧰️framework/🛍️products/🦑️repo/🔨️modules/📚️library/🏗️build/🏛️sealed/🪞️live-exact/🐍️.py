"""🪞️ Independent model of the live-exact proof: replays every vector on a real temporary directory, looks twice at the captured files, listings and absences with `os.stat` and `hashlib`, and answers the reason the proof must give.
@see ./🟦️.ts
@see ./🧪️vectors.json
"""
import hashlib,json,os,sys,tempfile,time

VECTORS=json.load(open(sys.argv[1],encoding="utf-8"))
TREE=VECTORS["tree"]
ENTRIES=("door","kernel")

def apply(root,change):
    path=os.path.join(root,*change["path"].split("/"))
    time.sleep(0.02)
    if change["op"]=="rename":
        os.rename(path,os.path.join(root,*change["to"].split("/")))
    elif change["op"]=="delete":
        os.remove(path)
    else:
        with open(path,"w",encoding="utf-8") as handle:
            handle.write(change["content"])

def digest(path):
    with open(path,"rb") as handle:
        return hashlib.sha256(handle.read()).hexdigest()

def stamp(path):
    row=os.stat(path)
    return (row.st_dev,row.st_ino,row.st_size,row.st_nlink,row.st_mtime_ns,row.st_ctime_ns)

def spelled(root,path):
    for name in path.split("/"):
        if name not in os.listdir(root):
            return False
        root=os.path.join(root,name)
    return True

def case(row):
    with tempfile.TemporaryDirectory() as root:
        at=lambda path:os.path.join(root,*path.split("/"))
        for path,content in TREE["files"].items():
            os.makedirs(os.path.dirname(at(path)),exist_ok=True)
            with open(at(path),"w",encoding="utf-8") as handle:
                handle.write(content)
        captured={name:{"files":{p:digest(at(p)) for p in TREE[name]["files"]},"listed":{p:sorted(os.listdir(at(p))) for p in TREE[name]["listed"]},"absent":TREE[name]["absent"]} for name in ENTRIES}
        def step(moment):
            for change in row["changes"]:
                if change["at"]==moment:
                    apply(root,change)
        def look(name,memo):
            for entry in ENTRIES:
                if row["receipt"]=="absent":
                    return "pointer"
                if row["receipt"]!="exact":
                    return "source"
                held=captured[entry]
                if any(not spelled(root,path) for path in held["files"]):
                    return "source"
                for path,want in held["files"].items():
                    if path not in memo:
                        memo[path]=(stamp(at(path)),digest(at(path))) if os.path.isfile(at(path)) else None
                    if memo[path] is None or memo[path][1]!=want:
                        return "source"
                if any(sorted(os.listdir(at(p)))!=names for p,names in held["listed"].items()) or any(os.path.exists(at(p)) for p in held["absent"]):
                    return "source"
                step(name+"-"+entry)
            return None
        step("before")
        first,second={},{}
        refused=look("first",first)
        if refused:
            return refused
        step("between")
        refused=look("second",second)
        if refused:
            return refused
        if any(first[path][0]!=second[path][0] for path in first):
            return "changed"
        return "exact" if row["published"] else "unpublished"

print(json.dumps([case(row) for row in VECTORS["cases"]]))
