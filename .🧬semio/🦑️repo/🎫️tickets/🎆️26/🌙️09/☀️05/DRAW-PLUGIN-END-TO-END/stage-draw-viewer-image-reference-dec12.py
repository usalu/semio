"""🖼️ Project Viewer images into asset IDs from the existing raster-source roster."""
import hashlib
import json
from pathlib import Path
import zipfile

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
source=generated/"draw-mounted-composite-dec12.zip"
peer=generated/"draw-json-peer-fresh-dec12.zip"
sha=lambda data: hashlib.sha256(data).hexdigest()
assert sha(source.read_bytes())=="622f9757d9bb78c0a2e9653785eaa6c33d70108aaf148386880cc11d41d960f5"
assert sha(peer.read_bytes())=="d4b3dd708bf8d8977d187e26ffaa425ec7f20b4d494d7428025ce07f2cdefe34"
with zipfile.ZipFile(source) as archive:
    files={name:archive.read(name) for name in archive.namelist()}
with zipfile.ZipFile(peer) as archive:
    capture=json.loads(archive.read("manifest.json"))
    observed=dict(capture["entries"])
    for row in sorted(capture["matches"],key=lambda row:row["hlc"]):
        observed[row["path"]]=row
    selected={}
    for leaf,base,peer_hash in (
        ("📃scene-json-source/🦀️.rs","88a5418b3c677bbdd11b4d1d0c34f4d9d0776279339b8e00bba6ee810564ee49","e82d1c30f0fcd04eb95737f3dd4433dfa8a627fe247d7ef5a9da80e0ab7f8739"),
        ("🧮candidate-json/🦀️.rs","fea5fd7e2b91c3da17ea21eec766a61fccb072574a1e813dde40681284c9acf5","797834158ab9481f7e60fe70b0cb90fc8ef1c60d901e669158ecb1d3f2f0f128"),
    ):
        member=next(name for name in files if name.endswith("/"+leaf))
        path=member.removeprefix("tree/")
        assert sha(files[member])==base
        assert observed[path]["sha256"]==peer_hash and sha(archive.read("peer/"+peer_hash))==peer_hash
        selected[leaf]=(member,peer_hash)
    writer=selected["📃scene-json-source/🦀️.rs"][0]
    assert b'"assetId"' in archive.read("peer/"+selected["📃scene-json-source/🦀️.rs"][1])
candidate=selected["🧮candidate-json/🦀️.rs"][0]
def replace(name,old,new):
    body=files[name].decode()
    assert body.count(old)==1,(name,old)
    files[name]=body.replace(old,new,1).encode()
replace(writer,"over the exact prepared scene and URI table","over the exact prepared scene and raster asset identities")
replace(writer,"pub images:&'a [RasterText],","")
replace(writer,"JsonWriteNode::NativeString(self.images.get(row.asset.ok_or_else(bad)?).ok_or_else(bad)?)",
    "JsonWriteNode::String(self.plan.assets.get(row.asset.ok_or_else(bad)?).ok_or_else(bad)?.id.as_str())")
replace(writer,'["src","width","height"]','["assetId","width","height"]')
replace(candidate,"SceneJsonSource{plan,rows,images,frame:","SceneJsonSource{plan,rows,frame:")

for mode in ("", "-test"):
    stage=dict(files)
    identity="draw-viewer-image-reference"+mode+"-dec12"
    manifest=json.loads(stage["stage.json"])
    manifest["id"]=identity
    manifest["title"]="Project Viewer Images and Raster Sources From One Asset Roster"
    for member,digest in selected.values():
        manifest["bases"][member.removeprefix("tree/")]=digest
    stage["stage.json"]=json.dumps(manifest,ensure_ascii=False).encode()
    if mode:
        stage[writer]+=b"\n"+(ticket/"draw-viewer-image-reference-native-dec12.rs").read_bytes()
    target=generated/(identity+".zip")
    with zipfile.ZipFile(target,"x") as archive:
        for name,body in stage.items():
            archive.writestr(zipfile.ZipInfo(name),body,compress_type=zipfile.ZIP_DEFLATED)
    print(identity,sha(target.read_bytes()))
