import json,re,sys,tomllib

def prune(text,members):
    head,*blocks=re.split(r"(?m)^(?=\[\[package\]\]\s*$)",text)
    packs=tomllib.loads(text)["package"]
    assert len(blocks)==len(packs)
    def find(ref):
        m=re.fullmatch(r"(\S+)(?: (\S+))?(?: \((.*)\))?",ref)
        hits=[i for i,p in enumerate(packs) if p["name"]==m[1] and (m[2] is None or p["version"]==m[2]) and (m[3] is None or p.get("source")==m[3])]
        assert len(hits)==1,ref
        return hits[0]
    keep=set();todo=[i for i,p in enumerate(packs) if "source" not in p and p["name"] in members]
    while todo:
        i=todo.pop()
        if i in keep: continue
        keep.add(i);todo+=[find(r) for r in packs[i].get("dependencies",[])]
    def name(i):
        p=packs[i];same=[j for j in keep if packs[j]["name"]==p["name"]]
        if len(same)==1: return p["name"]
        if len([j for j in same if packs[j]["version"]==p["version"]])==1: return p["name"]+" "+p["version"]
        return p["name"]+" "+p["version"]+" ("+p["source"]+")"
    out=[re.sub(r'(?m)^(\s+)"([^"\n]*)",?$',lambda m:m[1]+'"'+name(find(m[2]))+'",',blocks[i]).rstrip() for i in sorted(keep)]
    return head.rstrip()+"\n\n"+"\n\n".join(out)+"\n"

print(json.dumps([prune(c["lock"],set(c["members"])) for c in json.load(sys.stdin)]))
