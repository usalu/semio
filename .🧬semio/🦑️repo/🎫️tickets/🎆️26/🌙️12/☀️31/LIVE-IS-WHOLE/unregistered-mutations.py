"""🧾️ Names the mutations on live whose descriptor stands below a registered domain root but which mutation-authority.json does not list, or lists under another kind, and the listed ones that do not exist: a crate that mounts such a mutation with the MutationLeaf macro stops there. Only a hint, not a proof: it does not look whether a crate mounts it; on 31 December it named 32 of energy although energy's editor compiled with exit 0. Also says whether the projection and taxonomy.json agree. Reads only. Usage, from the checkout root: python3 -I unregistered-mutations.py [--stage=<folder>]"""
import json,os,sys
S=next((a[8:] for a in sys.argv if a.startswith("--stage=")),None);L=lambda p:json.load(open(f"{S}/tree/{p}" if S and os.path.isfile(f"{S}/tree/{p}") else p,encoding="utf8"))
A=L("🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🔣️mutation-authority.json");T=json.dumps(L("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json"),ensure_ascii=False);n=bad=0
for r,ds in A["mutationDomainOwners"].items():
    if json.dumps(ds,ensure_ascii=False) not in T:print("taxonomy differs from the projection:",r[-90:]);bad+=1
    for d,ops in ds.items():
        for o in sorted(set(ops)|set(os.listdir(f"{r}/{d}") if os.path.isdir(f"{r}/{d}") else [])):
            p=f"{r}/{d}/{o}/🔣️.json"
            if not os.path.isfile(p):
                if o in ops:print("listed, not there:",p[-110:]);bad+=1
                continue
            k=L(p).get("semanticKind");n+=1
            if k and ops.get(o)!=k:print("NOT REGISTERED" if o not in ops else "other kind "+ops[o],k,p[-110:]);bad+=1
    for d in os.listdir(r) if os.path.isdir(r) else []:
        if d not in ds and os.path.isdir(f"{r}/{d}"):
            for o in os.listdir(f"{r}/{d}"):
                if os.path.isfile(f"{r}/{d}/{o}/🔣️.json") and "semanticKind" in L(f"{r}/{d}/{o}/🔣️.json"):print("DOMAIN NOT REGISTERED",f"{r}/{d}/{o}"[-110:]);bad+=1
print(n,"mutations in",len(A["mutationDomainOwners"]),"roots,",bad,"problems")
