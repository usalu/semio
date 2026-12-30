from pathlib import Path
import hashlib,json,os
root=Path.cwd();ticket=Path(__file__).parent;recovery=root/".cache/f/preserved-held"
wanted={"b7d526371a1eef9785c24ca66df358248a60896918e91fec0e4ef69376feda0c","e997fe673a7d20b604093a3c14933bf1177483790c1460dcd714b7a2344d287d","0a56408187a1cc60f54dfbc162b5336d1b1ad1c304e31e8d89e741b1666a8862"}
rows=[json.loads(line) for line in (root/".cache/f/conflicts/events.jsonl").read_text().splitlines() if line.strip()]
paths={row["path"]:row["base"] for row in rows if row.get("event")=="conflict-detected" and row.get("base") in wanted}
lanes=[x for x in (Path.home()/".l").glob("*/s/*") if x.is_dir() and not x.name.startswith(".")];checked=0;found=[];skipped=[]
for lane in lanes:
 for path,digest in paths.items():
  source=lane/path
  try:
   if not source.is_file() or source.is_symlink():continue
   before=source.stat();data=source.read_bytes();after=source.stat()
   if (before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns)!=(after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns):raise ValueError("unstable")
   checked+=1
   if hashlib.sha256(data).hexdigest()!=digest:continue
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
   found.append((path,digest,str(lane)))
  except (OSError,ValueError) as error:skipped.append((str(source),str(error)))
(ticket/"held-base-lane-search.md").write_text("# Held Merge Base Lane Search\n\nRead-only targeted search of currently present short-path source lanes; files can change concurrently. Matches were SHA-verified and preserved outside the ticket. Other snapshots and deleted lanes remain unsearched.\n\nLanes: "+str(len(lanes))+"; readable files: "+str(checked)+".\n\nMatches: "+repr(found)+"\n\nSkipped: "+repr(skipped)+"\n")
print("lanes",len(lanes),"files",checked,"matches",len(found),"skipped",len(skipped))
