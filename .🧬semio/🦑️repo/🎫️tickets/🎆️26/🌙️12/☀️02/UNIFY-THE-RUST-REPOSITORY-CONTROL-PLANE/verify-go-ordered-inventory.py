"""🌳 Exercise the Go source inventory and physical scope selection against the neutral corpus."""
import json,subprocess,sys,tempfile
from pathlib import Path
t=Path(__file__).parent;g=t/"🗑️generated"
source=next(Path(x) for x in (t/"query-export-release-materials.txt").read_text().splitlines() if "🚶️walk/📋️inventory" in x)
spec=json.loads(next(source.parents[2].rglob("ordered-inventory.json")).read_text())
tag=sys.argv[1];actor=g/"go-inventory"/tag;observations={}
with tempfile.TemporaryDirectory(dir=g) as directory:
    root=Path(directory)/"root";root.mkdir();(root/".gitignore").write_text("\n".join(spec["ignore"]))
    for rel in spec["files"]:
        path=root/rel;path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(b"")
    (root.parent/"other").mkdir();(root.parent/"other/sibling.rs").write_text("")
    scopes=["","parts","output/rescue","../other"]
    try:
        (root/"alias").symlink_to(root.parent/"other",target_is_directory=True)
        scopes.append("alias")
    except OSError:pass
    for scope in scopes:
        out=json.loads(subprocess.check_output([actor,root,scope],cwd=root))
        observations[scope]=out
(g/"routes"/("go-ordered-inventory-"+tag+".json")).write_text(json.dumps(observations,indent=2))
if tag=="baseline":
    assert observations[""][0]==["plain.rs"] and observations[""][1]==["plain.rs"],observations
else:
    for scope,(walk,glob) in observations.items():
        expected=[path for path in spec["visible"] if not scope or path.startswith(scope+"/")]
        assert walk==expected and glob==spec["visible"],(scope,walk,glob)
print({scope:row[0] for scope,row in observations.items()})
