from pathlib import Path
import hashlib,json,zipfile
p=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END")
g=p/"🗑️generated"
def archive(name,sha):
    path=g/(name+".zip")
    assert hashlib.sha256(path.read_bytes()).hexdigest()==sha
    return zipfile.ZipFile(path)
with archive("draw-artboard-paired-work-dec12","9719f1f2d8194975bb2ef323280aa0211cd621365e647510f0539badbdfb2b14") as source:
    files={name:source.read(name) for name in source.namelist()}
name,=(name for name in files if name.endswith("/🖼framing-work/🦀️.rs"))
path=name.removeprefix("tree/")
with archive("artboard-paired-current-bases-dec12","7896f5b817b1ac068a59fa47a88dad8f7061aba59ae0892d08471a52d847d77e") as source:
    evidence=json.loads(source.read("manifest.json"))
    entries=dict(evidence["entries"])
    entries.update((row["path"],row) for row in sorted(evidence["matches"],key=lambda row:row["hlc"]))
    digest=entries[path]["sha256"]
    assert digest=="1fd2cd316e593b742d1f22ba988d0cbab18f1dfa4741467fa21fdd48e48496a7"
    peer=source.read("peer/"+digest)
    assert hashlib.sha256(peer).hexdigest()==digest
with archive("draw-peer-artboard-framing-dec12","549accc79ecd370ed728c5a4eeddb9732eb75de8381fc0c8c0fdc19652bdb8a2") as source:
    merged=source.read(name)
assert merged.startswith(files[name])
assert hashlib.sha256(merged).hexdigest()=="2e0bfb3ffc74c71d488f9b66370cac1e02db5f21211e6f65c6e133fb00fb100d"
assert merged.rstrip().endswith(peer[peer.index(b"#[cfg(test)]"):].rstrip())
files[name]=merged
metadata=json.loads(files["stage.json"])
assert metadata["bases"][path] is None
metadata["id"]="draw-artboard-paired-framing-dec12"
metadata["bases"][path]=digest
files["stage.json"]=json.dumps(metadata,ensure_ascii=False).encode()
output=g/(metadata["id"]+".zip")
with zipfile.ZipFile(output,"w",zipfile.ZIP_DEFLATED) as result:
    for name in sorted(files):
        result.writestr(zipfile.ZipInfo(name),files[name],compress_type=zipfile.ZIP_DEFLATED)
print(hashlib.sha256(output.read_bytes()).hexdigest())
