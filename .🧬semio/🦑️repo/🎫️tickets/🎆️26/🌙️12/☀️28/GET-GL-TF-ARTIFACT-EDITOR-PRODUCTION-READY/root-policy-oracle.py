import json
from pathlib import Path
p=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/📦️package/🎯️root-policy/🧪️tests/cases.json")
fixture=json.loads(p.read_text())
for case in fixture["cases"]:
    eligible=[(path.count("/"),path.encode("utf-8"),i) for i,path in enumerate(case["paths"]) if not path.startswith("__MACOSX/") and path.encode("utf-8").lower().endswith((b".gltf", b".glb"))]
    actual=min(eligible)[2] if eligible else None
    assert actual==case["winner"],(case["name"],actual)
paths=["common/"+("x"*256)+f"{n:04}.gltf" for n in reversed(range(4096))]
expected=min(enumerate(paths),key=lambda item:(item[1].count("/"),item[1].encode()))[0]
best=None; comparisons=0
for i,path in enumerate(paths):
    if best is None: best=i;continue
    left,right=path.encode(),paths[best].encode()
    for a,b in zip(left,right):
        comparisons+=1
        if a!=b:break
    if left<right:best=i
assert best==expected and comparisons<=sum(len(p.encode()) for p in paths)
print("Python sorted verified",len(fixture["cases"]),"fixture cases and 4096 common-prefix candidates")
