from pathlib import Path
import hashlib,json,os,subprocess
root=Path.cwd();ticket=Path(__file__).parent;recovery=root/".cache/f/preserved-held"
wanted={"b7d526371a1eef9785c24ca66df358248a60896918e91fec0e4ef69376feda0c","e997fe673a7d20b604093a3c14933bf1177483790c1460dcd714b7a2344d287d","0a56408187a1cc60f54dfbc162b5336d1b1ad1c304e31e8d89e741b1666a8862"}
rows=[json.loads(line) for line in (root/".cache/f/conflicts/events.jsonl").read_text().splitlines() if line.strip()]
paths={row["path"]:row["base"] for row in rows if row.get("event")=="conflict-detected" and row.get("base") in wanted}
cmd=["repo","tools","exec","--light","git","--"];env={**os.environ,"GIT_OPTIONAL_LOCKS":"0","SEMIO_REPO_SELF_REINSTALL":"off"};out=[]
for path,digest in paths.items():
 try:
  result=subprocess.run(cmd+["log","--all","-n","30","--format=%H","--",path],capture_output=True,check=True,timeout=60,env=env)
  commits=result.stdout.decode().splitlines();matched=False
  for commit in commits:
   data=subprocess.run(cmd+["show",commit+":"+path],capture_output=True,timeout=60,env=env)
   if data.returncode or hashlib.sha256(data.stdout).hexdigest()!=digest:continue
   folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True)
   if recovery.is_symlink() or folder.is_symlink():raise ValueError("unsafe recovery")
   target=folder/"payload"
   if target.is_symlink():raise ValueError("unsafe payload")
   try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
   except FileExistsError:
    if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("existing mismatch")
   else:
    with os.fdopen(fd,"wb") as stream:stream.write(data.stdout);stream.flush();os.fsync(stream.fileno())
   if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("backup mismatch")
   matched=True;break
  out.append((path,digest,len(commits),matched))
 except (OSError,ValueError,subprocess.SubprocessError) as error:out.append((path,digest,type(error).__name__))
(ticket/"held-base-history.md").write_text("# Held Merge Base Search\n\nRead-only search of up to 30 commits per path from locally available refs. An exact matching blob was copied exclusively and verified. Missing, unreachable or unexamined versions remain unverified.\n\n"+"".join("- `"+str(row[0])+"`: "+repr(row[1:])+"\n" for row in out))
print("paths",len(out),"matched",sum(len(x)==4 and x[3] for x in out))
