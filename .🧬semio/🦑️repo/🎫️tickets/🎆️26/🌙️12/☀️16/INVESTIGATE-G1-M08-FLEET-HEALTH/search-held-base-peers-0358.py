from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import base64,hashlib,json,os,subprocess
root=Path.cwd();ticket=Path(__file__).parent;recovery=root/".cache/f/preserved-held"
wanted={"b7d526371a1eef9785c24ca66df358248a60896918e91fec0e4ef69376feda0c","e997fe673a7d20b604093a3c14933bf1177483790c1460dcd714b7a2344d287d","0a56408187a1cc60f54dfbc162b5336d1b1ad1c304e31e8d89e741b1666a8862"}
rows=[json.loads(line) for line in (root/".cache/f/conflicts/events.jsonl").read_text().splitlines() if line.strip()]
paths={row["path"]:row["base"] for row in rows if row.get("event")=="conflict-detected" and row.get("base") in wanted}
peers=["g1-m01","g1-m02","g1-m03","g1-m04","g1-m06","g1-m07","g1-m10","g1-m11","g1-m12","g1-m13","g1-m14","g1-m15","g1-m16","g1-m17","g1-m18","g1-m20","g1-m21","g1-m22","g1-server"]
request=json.dumps({"paths":list(paths)},ensure_ascii=False)
def check(peer):
 try:
  result=subprocess.run(["repo","fleet","mesh","call",peer,"read","--json","--input="+request],capture_output=True,text=True,timeout=35,check=True,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"})
  found=[]
  for row in json.loads(result.stdout)["result"]["rows"]:
   data=base64.b64decode(row["base64"]);digest=hashlib.sha256(data).hexdigest()
   if digest!=row["sha256"]:raise ValueError("peer digest mismatch")
   if paths.get(row["path"])!=digest:continue
   folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True)
   if recovery.is_symlink() or folder.is_symlink():raise ValueError("unsafe recovery")
   target=folder/"payload"
   if target.is_symlink():raise ValueError("unsafe payload")
   try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
   except FileExistsError:
    if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("existing mismatch")
   else:
    with os.fdopen(fd,"wb") as stream:stream.write(data);stream.flush();os.fsync(stream.fileno())
   if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("backup mismatch")
   found.append(digest)
  return (peer,found,"ok")
 except (OSError,ValueError,KeyError,subprocess.SubprocessError) as error:return (peer,[],type(error).__name__)
with ThreadPoolExecutor(max_workers=3) as pool:out=list(pool.map(check,peers))
(ticket/"held-base-peer-search-0358.md").write_text("# Held Merge Base Peer Search\n\nRead-only current-file comparisons; peer bytes and saved exact matches were hash-verified. A mismatch or inaccessible peer does not search that peer history.\n\n"+"".join("- `"+peer+"`: "+status+"; matches "+repr(found)+"\n" for peer,found,status in out))
print("peers",len(out),"accessible",sum(x[2]=="ok" for x in out),"matches",len({d for _,a,_ in out for d in a}))
