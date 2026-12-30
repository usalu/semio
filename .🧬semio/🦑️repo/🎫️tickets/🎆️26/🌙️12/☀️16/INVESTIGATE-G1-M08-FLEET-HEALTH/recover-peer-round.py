from pathlib import Path
import base64,hashlib,json,os,subprocess,sys

root=Path.cwd();ticket=Path(__file__).parent;peer=sys.argv[1];round=sys.argv[2];assert peer=="g1-m06" and round=="1797794089775-66dbea4fb1fd"
recovery=root/".cache/f/preserved-held";rows=[json.loads(line) for line in (root/".cache/f/unpublished-edits.jsonl").read_text().splitlines() if line.strip()]
wanted={row.get("local",{}).get("sha256") for row in rows};wanted.update(("b7d526371a1eef9785c24ca66df358248a60896918e91fec0e4ef69376feda0c","0a56408187a1cc60f54dfbc162b5336d1b1ad1c304e31e8d89e741b1666a8862"));wanted={h for h in wanted if isinstance(h,str) and len(h)==64}
result={"recovered":[],"errors":[]}
try:
 request={"op":"read","rounds":[round]};cmd=["repo","fleet","mesh","call",peer,"lost","--json","--input="+json.dumps(request)];response=subprocess.run(cmd,capture_output=True,text=True,check=True,timeout=55,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"});answer=json.loads(response.stdout)["result"]
 if answer.get("rest"):raise ValueError("incomplete response")
 for row in answer.get("rows",[]):
  if row.get("verified") is not True:raise ValueError("unverified round: "+str(row.get("error")))
  data=base64.b64decode(row["base64"],validate=True);digest=hashlib.sha256(data).hexdigest()
  if digest!=row.get("sha256") or digest not in wanted:raise ValueError("unexpected content digest")
  folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True);target=folder/"payload";assert not recovery.is_symlink() and not folder.is_symlink() and not target.is_symlink()
  try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
  except FileExistsError:assert hashlib.sha256(target.read_bytes()).hexdigest()==digest
  else:
   with os.fdopen(fd,"wb") as stream:stream.write(data);stream.flush();os.fsync(stream.fileno())
  assert hashlib.sha256(target.read_bytes()).hexdigest()==digest;result["recovered"].append(digest)
 if not answer.get("rows"):raise ValueError("empty response")
except (OSError,ValueError,KeyError,subprocess.SubprocessError,AssertionError) as error:result["errors"].append(type(error).__name__+": "+str(error)[:200])
report=ticket/"peer-round-g1-m06-match.md";previous=report.read_text() if report.exists() else "# Candidate Retained Round on g1-m06\n\nRead-only retrieval of one round whose listed digest matched an unpublished local hash. The peer validates its manifest and payload, and the recovered bytes are checked again before an exclusive local save.\n"
report.write_text(previous+"\n"+json.dumps(result,ensure_ascii=False)+"\n");print(json.dumps(result,ensure_ascii=False))
