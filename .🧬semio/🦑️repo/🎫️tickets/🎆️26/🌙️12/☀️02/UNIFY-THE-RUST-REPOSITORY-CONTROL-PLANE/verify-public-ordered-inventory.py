"""🌳 Exercise bilingual public tree selection on independently specified rescue cases."""
from pathlib import Path
import hashlib,json,subprocess,sys,tempfile
t=Path(__file__).parent
g=t/"🗑️generated"
source=next(Path(x) for x in (t/"query-export-release-materials.txt").read_text().splitlines() if "🚶️walk/📋️inventory" in x)
fixture=next(source.parents[2].rglob("ordered-inventory.json"))
spec=json.loads(fixture.read_bytes())
actor=Path(sys.argv[1]).resolve();tag=sys.argv[2];out=[]
with tempfile.TemporaryDirectory(dir=g) as directory:
    root=Path(directory)
    (root/"package.json").write_text('{"workspaces":[]}')
    (root/"📋️project.json").write_text("{}")
    (root/".🧬semio/🦑️repo").mkdir(parents=True)
    (root/".gitignore").write_text("\n".join(spec["ignore"]))
    for rel in spec["files"]:
        path=root/rel;path.parent.mkdir(parents=True,exist_ok=True);path.write_text("")
    for lang in ("en","de"):
        result=subprocess.run([actor,"--repo",root,"--lang="+lang,"--json","tree","monorepo","--only-file"],cwd=root,capture_output=True,check=True,timeout=30)
        stack=[json.loads(result.stdout)];seen=[]
        while stack:
            node=stack.pop()
            if node["Kind"]=="file":seen.append(node["Data"]["path"])
            stack.extend(node.get("Children") or [])
        out.append({"lang":lang,"files":sorted(seen)})
record=dict(sha256=hashlib.sha256(actor.read_bytes()).hexdigest(),rows=out,expected=spec["visible"])
(g/"routes"/("public-ordered-inventory-"+tag+".json")).write_text(json.dumps(record,indent=2))
assert all(row["files"]==(["plain.rs"] if tag=="baseline" else spec["visible"]) for row in out),record
print(out)
