"""🌳 Verify the physical generated-directory policy through a public Rust file inventory."""
from pathlib import Path
import hashlib,json,subprocess,sys,tempfile
t=Path(__file__).parent;g=t/"🗑️generated"
base=next(Path(x) for x in (t/"query-export-release-materials.txt").read_text().splitlines() if "🚶️walk/📋️inventory" in x).parents[2]
spec=json.loads(next(base.rglob("source-opacity.json")).read_bytes())
actor=Path(sys.argv[1]).resolve();tag=sys.argv[2]
ordinary=lambda path:all(not component.startswith(".") for component in path.split("/"))
with tempfile.TemporaryDirectory(dir=g) as directory:
    root=Path(directory);(root/".🧬semio/🦑️repo").mkdir(parents=True)
    (root/"package.json").write_text('{"workspaces":[]}');(root/"📋️project.json").write_text("{}")
    for path in spec["excluded"]+spec["included"]:
        f=root/path;f.parent.mkdir(exist_ok=True,parents=True);f.write_bytes(b"")
    res=subprocess.run([actor,"--lang=en","--repo",root,"--json","tree","monorepo","--only-file"],capture_output=True,check=True,cwd=root,timeout=30)
    stack=[json.loads(res.stdout)];seen=[]
    while stack:
        node=stack.pop()
        if node["Kind"]=="file":seen.append(node["Data"]["path"])
        stack.extend(node.get("Children") or [])
    expected=sorted(p for p in spec["included"]+(spec["excluded"] if tag=="baseline" else []) if ordinary(p))
    assert sorted(seen)==expected,(seen,expected)
(g/"routes"/("public-source-opacity-"+tag+".json")).write_text(json.dumps(dict(sha256=hashlib.sha256(actor.read_bytes()).hexdigest(),files=sorted(seen)),ensure_ascii=False))
print(sorted(seen))
