import json,re,sys
"""Independent recomputation of the Rust gate lock selection from the language-agnostic fixture: the lock is read with `tomllib` (a line scan where the interpreter is older than 3.11), the changed packages are the symmetric difference of the entries, and the members are found by one breadth first search over the reversed edges of both locks that does not walk on from a member (the gate follows member dependents itself). The TypeScript code (a hand written line reader with a worklist) must give the same members."""
try:
    import tomllib
except ImportError:
    tomllib=None
def packages(text):
    if text is None: return []
    if tomllib is not None: return tomllib.loads(text).get("package",[])
    out=[]
    for block in re.split(r"^\[\[package\]\]\s*$",text,flags=re.M)[1:]:
        row={}
        for key in ("name","version","source","checksum"):
            hit=re.search(r'^'+key+r' = "([^"]*)"',block,flags=re.M)
            if hit: row[key]=hit.group(1)
        deps=re.search(r"^dependencies = \[(.*?)^\]",block,flags=re.M|re.S)
        if deps: row["dependencies"]=re.findall(r'"([^"]*)"',deps.group(1))
        out.append(row)
    return out
def ident(row): return (row["name"],row["version"],row.get("source",""))
def resolve(rows,ref):
    parts=re.match(r"^(\S+)(?: (\S+))?(?: \((.*)\))?$",ref)
    name,version,source=parts.groups()
    return sorted(ident(r) for r in rows if r["name"]==name and (version is None or r["version"]==version) and (source is None or r.get("source","")==source))
def graph(text):
    rows=packages(text);out={}
    for row in rows:
        needs=set()
        for ref in row.get("dependencies",[]): needs.update(resolve(rows,ref))
        out[ident(row)]=(row["version"],row.get("source",""),row.get("checksum",""),tuple(sorted(needs)))
    return out
def select(base,staged,members):
    one,two=graph(base),graph(staged)
    changed={k for k in set(one)|set(two) if one.get(k)!=two.get(k)}
    users={}
    for g in (one,two):
        for k,v in g.items():
            for need in v[3]: users.setdefault(need,set()).add(k)
    seen=set(changed);queue=[k for k in changed if k[0] not in members]
    while queue:
        k=queue.pop(0)
        for u in users.get(k,()):
            if u not in seen:
                seen.add(u)
                if u[0] not in members: queue.append(u)
    return sorted({k[0] for k in seen if k[0] in members})
def manifest_rows(text):
    section="";rows={}
    for raw in (text or "").split("\n"):
        line=raw.strip()
        if not line: continue
        head=re.match(r"^\[(.+)\]$",line)
        if head: section=head.group(1);rows.setdefault(section,{});continue
        key,_,value=line.partition("=");rows.setdefault(section,{})[key.strip()]=value.strip()
    return rows
def narrow(base,staged,inherits):
    one,two=manifest_rows(base),manifest_rows(staged)
    free=lambda rows:{s:({k:v for k,v in r.items() if k not in ("members","exclude","default-members")} if s=="workspace" else r) for s,r in rows.items() if s!="workspace.dependencies" and s!="package" and not s.endswith("dependencies") and s not in ("features","lib")}
    if free(one)!=free(two): return None
    was,now=one.get("workspace.dependencies",{}),two.get("workspace.dependencies",{})
    moved={k for k in set(was)|set(now) if was.get(k)!=now.get(k)}
    return sorted(c for c,keys in inherits.items() if moved&set(keys))
doc=json.load(open(sys.argv[1]))
print(json.dumps({"lock":{c["id"]:select(c["base"],c["staged"],set(c["members"])) for c in doc["lock"]},"manifest":{c["id"]:narrow(c["base"],c["staged"],c["inherits"]) for c in doc["manifest"]}}))
