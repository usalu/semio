import itertools,json,os,sys

def decide(row,directory,live,held,same,skipped,inside):
    if inside:
        return "ignore"
    if skipped and live=="dir":
        return "keep" if same else "link"
    if live=="absent":
        return "keep" if held=="absent" else "remove"
    if live=="file":
        if held=="file" and same:
            return "keep"
        return "clone" if held in ("absent","file") else "replace"
    if live=="link":
        return "keep" if held=="link" and same else "relink"
    if held=="dir" and row=="m" and directory:
        return "members"
    return "subtree"

def cases():
    states=("absent","file","link","dir")
    for row,directory,live,held,same,skipped,inside in itertools.product("amrn",(False,True),states,states,(False,True),(False,True),(False,True)):
        yield {"row":row,"directory":directory,"live":live,"held":held,"same":same,"skipped":skipped,"inside":inside,"action":decide(row,directory,live,held,same,skipped,inside)}

def tree(path):
    out={}
    for base,dirs,files in os.walk(path,followlinks=False):
        for name in dirs+files:
            full=os.path.join(base,name),
            full=full[0]
            rel=os.path.relpath(full,path)
            if os.path.islink(full):
                out[rel]=("link",os.readlink(full))
            elif os.path.isdir(full):
                out[rel]=("dir",)
            else:
                out[rel]=("file",open(full,"rb").read())
    return out

if __name__=="__main__":
    if sys.argv[1]=="cases":
        print(json.dumps(list(cases()),ensure_ascii=False))
    else:
        skip=set(sys.argv[4:])
        a,b=tree(sys.argv[2]),tree(sys.argv[3])
        prune=lambda t:{k:v for k,v in t.items() if not any(p in skip for p in k.split(os.sep))}
        a,b=prune(a),prune(b)
        print(json.dumps(sorted(k for k in set(a)|set(b) if a.get(k)!=b.get(k)),ensure_ascii=False))
