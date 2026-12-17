from pathlib import Path
import base64,difflib,hashlib,json,subprocess,zipfile
p=Path(__file__).parent
archive=p/"🗑️generated/fleet-browser-head-differences-dec11.zip"
with zipfile.ZipFile(archive) as z:
 manifest=json.loads(z.read("manifest.json"));rows=[x for x in manifest["items"] if x["state"]=="compare-both-changes" and x["path"].startswith("✏️s/")]
 if len(rows)!=4:raise SystemExit("unexpected Draw source count")
 cases=[];contents={}
 for i,row in enumerate(rows):
  versions=[]
  for key in ("headSha256","heldSha256","peerSha256"):
   digest=row[key];value=z.read(digest)
   if hashlib.sha256(value).hexdigest()!=digest:raise SystemExit("archive hash mismatch")
   versions.append(value)
  contents[str(i)]=versions
  cases.append({"name":str(i),**{name:base64.b64encode(value).decode() for name,value in zip(("base","held","peer"),versions)}})
 result=subprocess.run(["repo","tools","exec","--light","bun","--",str(p/"draw-three-way-merge.ts")],input=json.dumps(cases),text=True,capture_output=True)
 if result.returncode:raise SystemExit(result.stderr+result.stdout)
 line=next((x for x in result.stdout.splitlines() if x.startswith("MERGE_RESULT ")),None)
 if not line:raise SystemExit("missing merge result: "+result.stdout)
 outcomes=json.loads(line[len("MERGE_RESULT "):]);report=[]
 for row,out in zip(rows,outcomes):
  base,held,peer=contents[out["name"]];label=row["path"]
  if out["clean"]:
   merged=base64.b64decode(out["merged"]);digest=hashlib.sha256(merged).hexdigest()
   report.append({"path":label,"head":row["headSha256"],"held":row["heldSha256"],"peer":row["peerSha256"],"result":"clean","merged":digest,"heldEqual":held==merged})
   if merged!=held:
    patch="".join(difflib.unified_diff(held.decode().splitlines(keepends=True),merged.decode().splitlines(keepends=True),fromfile="a/"+label,tofile="b/"+label))
    (p/("draw-convergence-"+out["name"]+".guarded.patch")).write_text(patch)
  else:report.append({"path":label,"head":row["headSha256"],"held":row["heldSha256"],"peer":row["peerSha256"],"result":out["reason"]})
 print(json.dumps(report,ensure_ascii=False,indent=2))
