import json,os,re,sys,hashlib,pathlib

"""🔎️ Reads only: for each scope, whether the generation its links lead into and the one its pointer names are whole, and how far each lock is from the scope's lock of today."""
root=pathlib.Path(__file__).resolve().parents[9]
store=root/".cache/b/d/m"
pairs={"♻️mit-bestand":("07c216e0","82ef46a3"),"🌎️hub":("a86a75cb","ec0f0054"),"🎓️teaching":("7af75b28","1b92c742"),"🏢️semio-tech":("9b2b8984","f8eaebda")}
def lock(path):
    return json.loads(re.sub(r'("(?:[^"\\]|\\.)*")|,(?=\s*[}\]])',lambda m:m.group(1) or "",path.read_text()))
def specs(value):
    return {row[0] for row in value.get("packages",{}).values() if "@workspace:" not in row[0]}
def generation(prefix):
    return next(d for d in (store/"j").iterdir() if d.name.startswith(prefix))
def whole(directory):
    dangling=[];installed={};unread=[]
    trees=[directory/"node_modules"]+[w/"node_modules" for w in (directory/"w").iterdir()]
    for tree in trees:
        for base,folders,files in os.walk(tree):
            for name in folders+files:
                path=os.path.join(base,name)
                if os.path.islink(path) and not os.path.exists(path):dangling.append(path[len(str(directory))+1:])
            if "package.json" in files:
                parent=os.path.dirname(base)
                if os.path.basename(parent)=="node_modules" or (os.path.basename(parent).startswith("@") and os.path.basename(os.path.dirname(parent))=="node_modules"):
                    try:
                        value=json.loads(pathlib.Path(base,"package.json").read_text());installed.setdefault(value.get("name"),set()).add(value.get("version"))
                    except Exception:unread.append(base)
    return trees,dangling,installed,unread
for scope,keys in pairs.items():
    today=lock(root/scope/"bun.lock");want=specs(today)
    direct={n for w in today.get("workspaces",{}).values() for s in ("dependencies","devDependencies") for n in w.get(s,{})}
    for role,prefix in zip(("linked","pointer"),keys):
        directory=generation(prefix);have=specs(lock(directory/"bun.lock"));trees,dangling,installed,unread=whole(directory)
        ready=json.loads((directory/"bindings.json").read_text())
        unbound=[b["targetDirectory"] for b in ready["bindings"] if not os.path.isdir(b["targetDirectory"] if os.path.isabs(b["targetDirectory"]) else directory/b["targetDirectory"])]
        members={n for w in lock(directory/"bun.lock").get("workspaces",{}).values() for n in [w.get("name")] if n}
        absent=sorted(n for n in direct if not any((t/n/"package.json").exists() for t in trees))
        lockless=sorted(s for s in have if not s.split("@",1 if s.startswith("@") else 0) and False)
        missing=[]
        for spec in have:
            at=spec.index("@",1);name,version=spec[:at],spec[at+1:]
            if re.match(r"\d",version) and version not in installed.get(name,set()):missing.append(spec)
        ledger=sorted(p.name.split(".")[-2] for p in (store/"generation").glob(prefix+"*.json"))
        print(f"{scope} {role} {prefix}: lock differs by {len(want-have)} wanted + {len(have-want)} extra of {len(want)}; direct absent {len(absent)} {absent[:6]}; locked not installed {len(missing)} {sorted(missing)[:4]}; dangling {len(dangling)} {dangling[:2]}; bindings missing {len(unbound)}; unreadable {len(unread)}; ledger {ledger}")
