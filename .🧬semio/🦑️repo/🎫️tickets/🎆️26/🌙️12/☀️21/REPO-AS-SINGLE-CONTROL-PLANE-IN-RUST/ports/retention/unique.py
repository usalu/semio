import os,json,re,sys,pathlib

"""🧩️ Reads only: the packages (name, version) that only the generations to retire hold, and which of them a lock of the checkout names."""
root=pathlib.Path(__file__).resolve().parents[9]
store=root/".cache/b/d/m/j"
retire=("82ef46a3","ec0f0054","1b92c742","f8eaebda","ba27e1c3")
def installed(generation):
    found=set()
    for base,folders,files in os.walk(store/generation):
        if "package.json" in files:
            parent=os.path.dirname(base)
            if os.path.basename(parent)=="node_modules" or (os.path.basename(parent).startswith("@") and os.path.basename(os.path.dirname(parent))=="node_modules"):
                try:
                    value=json.loads(pathlib.Path(base,"package.json").read_text());found.add((value.get("name"),value.get("version")))
                except Exception:pass
    return found
gone,kept=set(),set()
for name in os.listdir(store):
    (gone if name.startswith(retire) else kept).update(installed(name))
named=set()
for lock in [root/s/"bun.lock" for s in (".","✏️s","♻️mit-bestand","🌎️hub","🎓️teaching","🏢️semio-tech")]+[root/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/bun.lock"]:
    value=json.loads(re.sub(r'("(?:[^"\\]|\\.)*")|,(?=\s*[}\]])',lambda m:m.group(1) or "",lock.read_text()))
    for row in value.get("packages",{}).values():
        at=row[0].index("@",1);named.add((row[0][:at],row[0][at+1:]))
cache=root/".cache/b/d/m/bun-cache"
def cached(name,version):
    parent=(cache/name).parent
    return any(e.startswith(f"{name.split('/')[-1]}@{version}@@") for e in os.listdir(parent)) if parent.is_dir() else False
only=sorted(gone-kept)
print(len(only),"packages only in the five;",sum(row in named for row in only),"of them named by a present lock")
for name,version in only:
    if (name,version) in named:print(f"  {name}@{version} cached={cached(name,version)}")
