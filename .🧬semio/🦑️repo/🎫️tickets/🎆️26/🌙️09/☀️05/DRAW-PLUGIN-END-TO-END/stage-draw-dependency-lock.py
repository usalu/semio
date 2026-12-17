from pathlib import Path
import difflib,re,sys,tomllib
ticket=Path(__file__).parent.resolve()
helper=(ticket/"check-staged-draw-graph.py").read_text()
scope={"Path":Path,"re":re,"staged":{}}
exec(helper[helper.index("def changed_files(patch):"):helper.index("for patch in patches:")],scope)
for path in sys.argv[2:]:
    scope["changed_files"](Path(path).read_text())
additions={}
for path,text in scope["staged"].items():
    if path.name!="Cargo.toml":
        continue
    old,new=tomllib.loads(path.read_text()),tomllib.loads(text)
    added=set(new.get("dependencies",{}))-set(old.get("dependencies",{}))
    if added:
        additions[new["package"]["name"]]=added
locks=[
    "Cargo.lock", "🌎️hub/Cargo.lock", "✏️s/Cargo.lock",
    "✏️s/🔌️plugins/🖍️draw/🏭️bridge/Cargo.lock",
    "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.lock",
]
patches=[]
for lock in map(Path,locks):
    original=lock.read_text()
    entries=tomllib.loads(original)["package"]
    updated=original
    for name,added in additions.items():
        if not any(row["name"]==name for row in entries):
            continue
        for dependency in added:
            if sum(row["name"]==dependency for row in entries) != 1:
                raise ValueError(f"{lock}: resolve {name}'s {dependency} with the Cargo lock owner")
        anchor=re.compile(r'(?m)^name = "'+re.escape(name)+r'"\nversion = "[^"]+"\ndependencies = \[\n([^\]]*)\]\n')
        matches=list(anchor.finditer(updated))
        if len(matches)!=1:
            raise ValueError(f"{lock}: ambiguous workspace lock owner for {name}")
        match=matches[0]
        deps=tomllib.loads("dependencies = [\n"+match[1]+"]")["dependencies"]
        ordered=sorted(set(deps)|added)
        if ordered==deps:
            continue
        updated=updated[:match.start(1)]+"".join(f' "{dep}",\n' for dep in ordered)+updated[match.end(1):]
        print(lock, name, ", ".join(sorted(set(ordered)-set(deps))))
    tomllib.loads(updated)
    patches.append("".join(difflib.unified_diff(original.splitlines(keepends=True),updated.splitlines(keepends=True),fromfile=f"a/{lock}",tofile=f"b/{lock}")))
patch="".join(patches)
if not patch:
    raise ValueError("No workspace lock additions")
Path(sys.argv[1]).write_text(patch)
