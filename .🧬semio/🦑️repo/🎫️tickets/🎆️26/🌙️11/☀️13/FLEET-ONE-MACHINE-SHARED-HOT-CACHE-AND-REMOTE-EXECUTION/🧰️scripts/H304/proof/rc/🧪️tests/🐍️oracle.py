import json,re,sys
"""Independent recomputation of the Rust change gate tables from the language-agnostic fixture: the reverse-dependency closure from the manifests, the changed public names of simple sources, the compile job count, the shared-crate rule and the guard decision. The TypeScript code must give the same answers."""
def manifests(files):
    crates={}
    for path,text in files.items():
        if not path.endswith("/Cargo.toml"): continue
        name=None;deps=set();section=""
        for raw in text.split("\n"):
            line=raw.strip();head=re.match(r"^\[([^\]]+)\]$",line)
            if head: section=head.group(1).strip();continue
            if section=="package" and name is None:
                m=re.match(r'^name\s*=\s*"([^"]+)"',line)
                if m: name=m.group(1)
            elif section in ("dependencies","dev-dependencies","build-dependencies"):
                m=re.match(r"^([A-Za-z0-9_-]+)\s*=",line)
                if m: deps.add(m.group(1))
        if name: crates[name]=deps
    return crates
def reverse(files):
    crates=manifests(files);out={}
    for target in sorted(crates):
        seen={};frontier=[target];depth=0
        while frontier:
            depth+=1;nxt=[]
            for crate in frontier:
                for user in sorted(c for c,d in crates.items() if crate in d):
                    if user!=target and user not in seen: seen[user]=depth;nxt.append(user)
            frontier=nxt
        direct=sorted(c for c,d in crates.items() if target in d)
        out[target]={"direct":direct,"closure":sorted([[c,n] for c,n in seen.items()],key=lambda r:(r[1],r[0]))}
    return out
def signatures(source):
    out={}
    for m in re.finditer(r"(?:^|\n)\s*(pub(?:\([^)]*\))?\s+)?fn\s+(\w+)\s*(\([^)]*\))\s*(->\s*[^{;]+?)?\s*\{",source):
        out.setdefault(m.group(2),set()).add((bool(m.group(1)),re.sub(r"\s+"," ",(m.group(3)+(m.group(4) or "")).strip())))
    return out
def changed(before,after):
    one,two=signatures(before),signatures(after)
    return sorted(n for n in set(one)|set(two) if one.get(n)!=two.get(n))
def jobs(free,memory):
    room=memory["capMegabytes"] if free is None else min(memory["capMegabytes"],free)
    return max(1,min(memory["jobsMaximum"],room//memory["ceilingMegabytes"]))
def decide(row):
    if not row["shared"] or row["before"]==row["after"]: return "flow"
    return {"passed":"publish","failed":"refuse"}.get(row["check"],"hold")
def shared(row,threshold):
    if row["exempt"]: return False
    return row["declared"] or row["direct"]>=threshold
document=json.load(open(sys.argv[1]))
print(json.dumps({
 "reverse":reverse(document["workspace"]),
 "surface":{row["id"]:changed(row["before"],row["after"]) for row in document["surface"] if row["oracle"]},
 "jobs":[jobs(row["free"],document["policy"]["memory"]) for row in document["jobs"]],
 "decisions":[decide(row) for row in document["decisions"]],
 "shared":[shared(row,document["policy"]["directDependentsThreshold"]) for row in document["shared"]],
}))
