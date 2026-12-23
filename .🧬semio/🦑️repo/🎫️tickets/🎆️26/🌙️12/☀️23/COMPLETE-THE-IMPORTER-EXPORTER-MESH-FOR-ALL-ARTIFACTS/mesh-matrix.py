"""Prints, per plugin artifact, which target importer/exporter cells still lack a declaration or a mounted leaf. Static reading only: it proves nothing about behaviour."""
import json,os,pathlib,re
root=pathlib.Path("✏️s/🔌️plugins")
targets=json.loads((root/"🧪️tests/🔀️io-mesh/🧫️fixtures/🔣️.json").read_text())["artifacts"]
skip={"node_modules","target","dist","🗑️generated","🤖️generated"}
kinds=lambda body:re.findall(r'"(?:s\.)?stdio\.([^"]+)"',body)
def test_only(artifact):
    """Folders of crates under 🧪️tests that no crate outside 🧪️tests depends on, directly or through other crates."""
    names,needs={},{}
    for base,dirs,files in os.walk(root/artifact):
        dirs[:]=[d for d in dirs if d not in skip]
        if "Cargo.toml" not in files: continue
        text=(pathlib.Path(base)/"Cargo.toml").read_text(errors="replace")
        name=re.search(r'^\[package\][^\[]*?^name\s*=\s*"([^"]+)"',text,re.S|re.M)
        if not name: continue
        body="".join(re.findall(r"^\[(?:target\.[^\n]*\.)?dependencies[^\n]*\][^\n]*\n(?:(?!^\[).*\n?)*",text,re.M))
        names[name[1]]=base; needs[name[1]]=set(re.findall(r"[\w-]{4,}",body))
    live={n for n,b in names.items() if "🧪️tests" not in b}; todo=list(live)
    while todo:
        for other in needs[todo.pop()]&names.keys()-live: live.add(other); todo.append(other)
    return [b+"/" for n,b in names.items() if n not in live]
total=done=0
for artifact,row in targets.items():
    texts,leaves,dead=[],[],test_only(artifact)
    for base,dirs,files in os.walk(root/artifact):
        dirs[:]=[d for d in dirs if d not in skip]
        for name in files:
            if name.endswith(".rs"):
                path=pathlib.Path(base)/name
                if ("🧪️tests" in base and "📦️packages" not in base) or any(str(path).startswith(d) for d in dead): continue
                texts.append(path.read_text(errors="replace")); leaves.append(str(path))
    text="\n".join(texts)
    constants={n:kinds(b) for n,b in re.findall(r"(?:const|static) ([A-Z][A-Z0-9_]*STDIO_KINDS)\s*:[^=]*=\s*&?\[([^\]]*)\]",text)}
    mounts=re.findall(r'#\[path\s*=\s*"([^"]+)"\]',text)
    gaps=[]
    for direction in("import","export"):
        declared=set()
        for body in re.findall(r"fn "+direction+r"_stdio_kinds\(\)[^{]*\{([^}]*)\}",text):
            declared.update(kinds(body))
            for name in re.findall(r"\b[A-Z][A-Z0-9_]*STDIO_KINDS\b",body): declared.update(constants.get(name,[]))
        mounted=set()
        for path in leaves:
            match=re.search(r"/([^/]*"+direction+r"/[^/]*serializers/[^/]*artifacts/([^/]+)/.*\.rs)$",path)
            if match and any(match[1].endswith(m) or m.endswith(match[1]) for m in mounts): mounted.add(re.sub(r"[^ -~]","",match[2]))
        for kind in row[direction]:
            total+=1
            lacks=[w for w,s in(("declaration",declared),("leaf",mounted)) if kind not in s]
            done+=not lacks
            if lacks: gaps.append(f"{direction} {kind} ({'+'.join(lacks)})")
        gaps+=[f"{direction} {k} (no target)" for k in sorted(declared-set(row[direction]))]
    print(f"- {artifact}: "+("complete" if not gaps else "; ".join(gaps)))
print(f"\n{done} of {total} target cells are declared and have a mounted leaf.")
