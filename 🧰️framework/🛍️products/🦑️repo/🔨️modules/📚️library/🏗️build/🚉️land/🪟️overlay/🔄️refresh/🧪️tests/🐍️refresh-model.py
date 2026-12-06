import json,sys

def hidden(path,names):
    return any(part in names for part in path.split("/"))

def under(path,prefix):
    return path==prefix or path.startswith(prefix+"/")

def play(base,ops,names):
    live=dict(base)
    rows=[]
    for op in ops:
        kind=op["op"]
        if kind=="write":
            rows.append(["m" if op["path"] in live else "a",0,op["path"]])
            live[op["path"]]=op["content"]
        elif kind=="delete":
            rows.append(["r",0,op["path"]])
            live.pop(op["path"])
        elif kind=="rename":
            rows+=[["n",0,op["from"]],["n",0,op["to"]]]
            live[op["to"]]=live.pop(op["from"])
        elif kind=="rmdir":
            rows.append(["r",1,op["path"]])
            for path in [path for path in live if under(path,op["path"])]:
                live.pop(path)
        elif kind=="renamedir":
            rows+=[["n",1,op["from"]],["n",1,op["to"]]]
            for path in [path for path in live if under(path,op["from"])]:
                live[op["to"]+path[len(op["from"]):]]=live.pop(path)
    return live,[row for row in rows if not hidden(row[2],names)]

def judge(live,overlay,row):
    kind,directory,path=row
    if directory:
        for held in [held for held in overlay if under(held,path)]:
            if held not in live:
                overlay.pop(held)
        for present in live:
            if under(present,path):
                overlay[present]=live[present]
    elif path in live:
        overlay[path]=live[path]
    else:
        overlay.pop(path,None)

def members(live,overlay,path):
    prefix=path+"/"
    def kids(files):
        return {item[len(prefix):].split("/")[0] for item in files if item.startswith(prefix)}
    for kid in sorted(kids(overlay)|kids(live)):
        child=prefix+kid
        if child in live:
            overlay[child]=live[child]
        elif child in overlay:
            overlay.pop(child)
        else:
            held=any(under(item,child) for item in overlay)
            present=any(under(item,child) for item in live)
            if present and not held:
                judge(live,overlay,["m",1,child])
            elif held and not present:
                judge(live,overlay,["r",1,child])

def refresh(live,overlay,rows,staged,previous,names,dirty,limit=None):
    work=rows+[["m",0,path] for path in staged]+[["m",1 if folder else 0,path] for folder,path in dirty]
    for index,row in enumerate(work):
        if limit is not None and index>=limit:
            return False
        if index>=len(rows)+len(staged) and row[1]==1:
            members(live,overlay,row[2])
        else:
            judge(live,overlay,row)
    found=sorted(path for path in live if hidden(path,names))
    for path in previous:
        if path not in live:
            overlay.pop(path,None)
    for path in found:
        overlay[path]=live[path]
    return True

def run(case):
    names=case["excludedNames"]
    live,rows=play(case["base"],case["ops"],names)
    previous=sorted(path for path in case["base"] if hidden(path,names))
    dirty=set()
    for write in case["gate"]:
        parts=write["path"].split("/")
        dirty.add((False,write["path"]))
        for size in range(2,len(parts)):
            dirty.add((True,"/".join(parts[:size])))
    dirty=sorted(dirty,key=lambda item:item[1])
    def stale():
        overlay=dict(case["base"])
        for path in case["staged"]:
            overlay[path]="STAGED\n"
        for write in case["gate"]:
            if write["content"] is None:
                overlay.pop(write["path"],None)
            else:
                overlay[write["path"]]=write["content"]
        return overlay
    overlay=stale()
    refresh(live,overlay,rows,case["staged"],previous,names,dirty)
    cut=case["interruptAfter"]
    resumed=stale()
    if cut is not None:
        refresh(live,resumed,rows,case["staged"],previous,names,dirty,cut)
    refresh(live,resumed,rows,case["staged"],previous,names,dirty)
    return {"name":case["name"],"rows":rows,"live":live,"overlay":overlay,"resumed":resumed,"agree":overlay==live and resumed==live}

with open(sys.argv[1],encoding="utf-8") as handle:
    cases=json.load(handle)["scenarios"]
print(json.dumps([run(case) for case in cases]))
