from pathlib import Path
from hashlib import sha256
import io,json,tarfile
ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
out=generated/"cb"
root=Path("/Users/ueli/.lv/o/3f08/st-agent-fe948b")
sync=Path(str(root)+".sync.json")
live=Path.cwd()
jom=generated/"worksheet-objects"
jtl=generated/"json-issued-text-length"
jtm=generated/"json-text-materializer"
def digest(data): return sha256(data).hexdigest()
def load(path): return path.read_bytes()
def stablefile(path):
 if not path.exists(): return None
 if path.is_symlink() or not path.is_file(): raise ValueError(f"nonregular: {path}")
 return load(path)
watched={}
def watch(path):
 data=stablefile(path)
 current=None if data is None else digest(data)
 if path in watched: assert watched[path]==current,f"drift: {path}"
 watched[path]=current
 return data
syncbytes=watch(sync)
syncdoc=json.loads(syncbytes)
staged=syncdoc["staged"]
assert len(staged)==86 and len(set(staged))==86
for path in staged:
 p=Path(path)
 assert not p.is_absolute() and ".." not in p.parts
for p in (jom/"inputs.json",jtl/"inputs.json",jtm/"inputs.json"): watch(p)
ji=json.loads((jom/"inputs.json").read_bytes())
li=json.loads((jtl/"inputs.json").read_bytes())
mi=json.loads((jtm/"inputs.json").read_bytes())
def checked(path,expected):
 data=watch(path)
 assert (None if data is None else digest(data))==expected, str(path)
 return data
source={}
for rel in staged:
 p=root/rel
 if p.exists(): assert p.resolve().is_relative_to(root.resolve())
 source[rel]=watch(p)
livehash={rel:None if (d:=watch(live/rel)) is None else digest(d) for rel in staged}
sub={}
chains={}
for index in [0,1,3,4,5]:
 row=ji["staged"][index]
 before=Path(row["before"])
 data=checked(Path(row["after"]),row["after_sha256"])
 checked(before,row["before_sha256"])
 if index==5:
  assert before.resolve()==(jtl/"value.rs").resolve()
  info=li["value.rs"]
  checked(root/info["source"],info["predecessor"])
  assert row["before_sha256"]==info["candidate"]
  rel=info["source"]
  chains[rel]=[info["predecessor"],info["candidate"],row["after_sha256"]]
 else:
  rel=before.relative_to(root).as_posix()
  assert rel in source and source[rel] is not None and digest(source[rel])==row["before_sha256"]
  chains[rel]=[row["before_sha256"],row["after_sha256"]]
 assert rel not in sub
 sub[rel]=("JOM",data)
for filename in ("object.rs","span-batch.rs"):
 info=li[filename];rel=info["source"]
 checked(root/rel,info["predecessor"])
 data=checked(jtl/filename,info["candidate"])
 assert rel in source and rel not in sub
 sub[rel]=("JTL",data)
 chains[rel]=[info["predecessor"],info["candidate"]]
for filename in ("root.rs","text.rs"):
 info=mi[filename];rel=info["source"]
 checked(root/rel,info["predecessor"])
 data=checked(jtm/filename,info["candidate"])
 assert rel not in sub
 sub[rel]=("JTM",data)
 chains[rel]=[info["predecessor"],info["candidate"]]
 if rel not in source:
  source[rel]=watch(root/rel)
  livebytes=watch(live/rel)
  livehash[rel]=None if livebytes is None else digest(livebytes)
assert len(sub)==9
entries=[]
blobs={}
for rel in sorted(source):
 before=source[rel]
 origin,data=sub.get(rel,("FE",before))
 h=None if data is None else digest(data)
 if data is not None: blobs[h]=data
 entries.append({"path":rel,"fe_sha256":None if before is None else digest(before),
  "live_sha256":livehash[rel],"candidate_sha256":h,"origin":origin,
  "state":"observed_absent" if data is None else "file",
  **({"chain_sha256":chains[rel]} if rel in chains else {})})
for path,expected in watched.items():
 data=stablefile(path)
 assert (None if data is None else digest(data))==expected,f"drift: {path}"
out.mkdir(parents=True,exist_ok=True)
archive=out/"bundle.tar"
assert len(str(archive.resolve()).encode("utf-16-le"))//2<=256
with tarfile.open(archive,"w",format=tarfile.USTAR_FORMAT) as tar:
 for h,data in sorted(blobs.items()):
  info=tarfile.TarInfo(h);info.size=len(data);info.mode=0o644;info.mtime=0
  tar.addfile(info,io.BytesIO(data))
with tarfile.open(archive,"r") as tar:
 assert set(tar.getnames())==set(blobs)
 for member in tar:
  assert digest(tar.extractfile(member).read())==member.name
report={"version":1,"kind":"observed-fe-staged-paths-plus-nine-substitutions",
 "fe_root":str(root),"journal_sha256":digest(syncbytes),"journal_epoch":syncdoc["epoch"],
 "journal_seq":syncdoc["seq"],"journal_staged_count":len(staged),
 "candidate_manifests":{str(p):watched[p] for p in (jom/"inputs.json",jtl/"inputs.json",jtm/"inputs.json")},
 "archive":"bundle.tar","archive_sha256":digest(archive.read_bytes()),
 "entries":entries,"blob_count":len(blobs),
 "limitations":["FE journal is not a full workspace closure or immutable snapshot",
 "observed_absent is not proof of intended deletion",
 "live hashes are point-in-time observations, not authenticated stage preimages",
 "journal-listed unstaged dependencies and lock closure are not bundled",
 "worksheet-index-child substitution is outside the requested nine",
 "no lock was held and stable double reads do not exclude intervening ABA changes"]}
manifest=out/"manifest.json"
assert len(str(manifest.resolve()).encode("utf-16-le"))//2<=256
manifest.write_text(json.dumps(report,ensure_ascii=False,indent=2)+"\n")
print("entries",len(entries),"files",sum(e["state"]=="file" for e in entries),
 "absent",sum(e["state"]=="observed_absent" for e in entries),"blobs",len(blobs),
 "archive_sha256",report["archive_sha256"],"manifest_sha256",digest(manifest.read_bytes()))
