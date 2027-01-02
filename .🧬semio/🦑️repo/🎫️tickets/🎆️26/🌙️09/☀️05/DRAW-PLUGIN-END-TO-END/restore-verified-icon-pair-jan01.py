import base64,hashlib,json,os,subprocess,sys,tempfile
from pathlib import Path
root=Path.cwd()
textures=Path(sys.argv[1])
generated=Path(sys.argv[2])/"🗑️generated"
assert textures.is_dir()
hashes={
 "surface-coverage.ts":"beb1b5f3411dd0e263cf5eb53ebcc9fdc08a5604d158ad7228f0fb0a84655390",
 "alpha-range.ts":"9dc156657cdca619e2179b389c187031c359904832b22be3833df3c6aed2396a",
 "surface-coverage.test.ts":"9a2a600bac0f64bc49769e6f933793294bd2d28f231f90fbe7c693c02847b911",
 "surface-coverage.json":"21381a4b99adfd14144eed2949fd7d9e77d326fb5758745b8351243a7c0eb375",
 "surface-coverage.schema.json":"599625d6b06e90fa1b82fb69417a6eecd8b8247fad25663bd7e0e47f0c4190ba",
}
expected={
 textures.parent/"🟦️.ts":"481c9ed12342e5cfd74d27fe745b8d9ae06a4a01395377afa6bd1e8c53821d37",
 textures.parent/"🧊️model"/"🟦️.ts":"beb6f6001077bc2c483134fc104a50f075f9e6cc2323f6251663ecbbe35b15ca",
 textures/"🟦️.ts":"8357d948d6d74a481cf6ec5e61d006b0575bd0d887146ee165c24dd872ffb44c",
}
def sha(bytes_): return hashlib.sha256(bytes_).hexdigest()
def check_owner():
 for file,digest in expected.items():
    assert sha(file.read_bytes())==digest, f"Current importer changed: {file}"
paths={str(textures/name):digest for name,digest in hashes.items()}
assert all(len(str((root/path).absolute()).encode("utf-16-le"))//2<=256 for path in paths)
check_owner()
response=subprocess.run(["repo","fleet","mesh","call","g1-m15","read","--input="+json.dumps({"paths":list(paths)},ensure_ascii=False),"--json"],capture_output=True,check=True,timeout=12)
answer=json.loads(response.stdout)
assert answer["ok"] and answer["target"]=="g1-m15" and not answer["result"]["rest"]
rows=answer["result"]["rows"]
assert {row["path"] for row in rows}==paths.keys()
data={}
for row in rows:
 file=Path(row["path"])
 bytes_=base64.b64decode(row["base64"],validate=True)
 assert sha(bytes_)==row["sha256"]==paths[str(file)] and len(bytes_)==row["bytes"], file
 if file.exists():
    assert not file.is_symlink() and sha(file.read_bytes())==row["sha256"], f"Different file already present: {file}"
 else:
    assert not file.is_symlink(), file
    data[file]=bytes_
check_owner()
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="icon-pair-",dir=generated) as scratch:
 stages=[]
 for file,bytes_ in data.items():
    temp=Path(scratch)/file.name
    temp.write_bytes(bytes_)
    stages.append((temp,file))
 installed=[]
 try:
    for temp,file in stages:
        os.link(temp,file)
        installed.append((temp,file))
    check_owner()
    assert all(not Path(file).is_symlink() and sha(Path(file).read_bytes())==digest for file,digest in paths.items())
 except BaseException:
    for temp,file in reversed(installed):
        if file.is_file() and not file.is_symlink() and file.samefile(temp) and sha(file.read_bytes())==paths[str(file)]:
            file.unlink()
    raise
 for _,file in installed: print("Restored",file.name,paths[str(file)])
 print("Verified",len(paths),"authored files in the matching icon-drawing closure")
