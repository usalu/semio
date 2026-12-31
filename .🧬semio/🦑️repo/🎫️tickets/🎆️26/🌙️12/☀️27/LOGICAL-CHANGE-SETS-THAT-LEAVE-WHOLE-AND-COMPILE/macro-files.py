"""🧾️ Which files, beside Rust sources, the compiler reads through the macro libraries and by literal names, read from the macros' own text (dsl derive 🔖️mutation-source-authority and 🪪️mutation-leaf-attrs-and-schema-index, value derive 📸️snapshot, 30 December):
- the table of a mutation lies beside its source, or one folder up when the source lies in the payload folder 🦠️mutation;
- every source that derives MutationLeaf or Mutations by an attribute (a generator that only holds the words in a string does not count): the two files that mark the repository's root (without them the macro takes the checkout around the folder for the root), the authority projection, the whole 🧬️mutations tree it lies in (without tests), the index shard of its plugin or nearest module, the documents its schemas name by `$ref`, in turn, and every table its descriptor names;
- every literal that names a data file from the source's own folder or its package's folder.
`needed(sources, isfile, read, listing)` returns (needed files that exist, needed files that do not). Used by crate-folder.py for laying and for the refusal afterwards."""
import json,os,re
D="🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/";AUTHORITY=D+"🔣️mutation-authority.json";INDEX=D+"🗂️schema-document-index/";TESTS=("🧫️fixtures","🧪️fixtures","🧪️tests")
DERIVES=re.compile(r"(?m)^\s*#\[(?:cfg_attr\([^\n]*)?derive\([^)]*\b(?:MutationLeaf|Mutations)\b");LITERAL=re.compile(r'"([^"\n\\]{1,300}\.(?:json|jsonl|csv|tsv|txt|toml|md|svg|gltf|glb|bin|graphql|proto|wit|wgsl))"')
def search_root(p):
    parts=p.split("/")
    for kind in("🔌️plugins","🔨️modules"):
        at=[i for i,x in enumerate(parts[:-2]) if x==kind]
        if at:return "/".join(parts[:at[-1]+2])
def refs(v,out):
    if isinstance(v,dict):
        for k,x in v.items():
            if k=="$ref" and isinstance(x,str):
                if not x.startswith("#"):out.add(x.split("#")[0])
            else:refs(x,out)
    elif isinstance(v,list):
        for x in v:refs(x,out)
def needed(sources,isfile,read,listing,package):
    yes,no=set(),set();trees=set();norm=lambda *a:os.path.normpath(os.path.join(*a))
    def want(p):(yes if isfile(p) else no).add(p)
    for p in sources:
        t=read(p);d=os.path.dirname(p);k=package(p)
        for x in LITERAL.findall(t):
            for base in(d,k):
                if base is not None and not x.startswith("/") and isfile(norm(base,x)):yes.add(norm(base,x))
        if not DERIVES.search(re.sub(r"(?m)^\s*//.*$","",t)) or any(x in p.split("/") for x in TESTS) or p.startswith(D):continue
        want(AUTHORITY);want("📋️build-owners.json");want("📋️project.json");parts=p.split("/")
        if "🧬️mutations" in parts:trees.add("/".join(parts[:len(parts)-parts[::-1].index("🧬️mutations")]))
        if re.search(r"(?m)^\s*#\[(?:cfg_attr\([^\n]*)?derive\([^)]*\bMutationLeaf\b",t):want((os.path.dirname(d) if os.path.basename(d)=="🦠️mutation" and "🧬️mutations" in parts else d)+"/🔣️.json")
        root=search_root(p)
        if root:want(INDEX+root+".json")
        yes.update(listing(INDEX.rstrip("/")))
    docs=[]
    for r in trees:
        for q in listing(r):
            if any(x in q[len(r):].split("/") for x in TESTS):continue
            yes.add(q);docs+=[q] if q.endswith(".json") else []
    seen=set()
    while docs:
        q=docs.pop()
        if q in seen:continue
        seen.add(q)
        try:v=json.loads(read(q))
        except ValueError:continue
        R=set();refs(v,R);root=search_root(q);shard=INDEX+root+".json" if root else None;ids=json.loads(read(shard))["documents"] if shard and isfile(shard) else {}
        for x in R:
            f=ids.get(x) or (norm(os.path.dirname(q),x) if not re.match(r"\w+:",x) else None)
            if f:want(f);docs+=[f] if isfile(f) else []
        for x in re.findall(r'"([^"\n]+\.json)"',json.dumps(v,ensure_ascii=False)):
            if isfile(norm(os.path.dirname(q),x)):yes.add(norm(os.path.dirname(q),x));docs.append(norm(os.path.dirname(q),x))
    return yes,no
