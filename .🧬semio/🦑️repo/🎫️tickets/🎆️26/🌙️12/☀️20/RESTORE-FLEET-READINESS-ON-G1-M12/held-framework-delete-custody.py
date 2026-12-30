"""🛟 Preserve byte-verified regular files underneath held framework tombstones."""
import json
import os
from pathlib import Path
import runpy
import stat

ticket = Path(__file__).parent
rows = json.loads((ticket/"🗑️generated/queue-custody-0937/framework-delete-preimages-1016.json").read_bytes())
vault = Path.home()/".local/share/semio/replica-recovery"
output = vault/"g1-m12-20261227-framework-tombstone-working-1016"
repo = ticket.parents[6]
if repo != Path.cwd() or len(rows) != 123:
    raise ValueError("unexpected recovery source scope")
files = [row for row in rows if (row["working"] or {}).get("operation")=="put"]
if len(files)!=92 or sum(row["working"]["bytes"] for row in files)!=714568:
    raise ValueError("unexpected working file inventory")
vault_stat = vault.lstat()
if not stat.S_ISDIR(vault_stat.st_mode) or vault_stat.st_uid!=os.getuid() or vault_stat.st_mode & 0o077:
    raise ValueError("unexpected custody permissions")
output.mkdir(mode=0o700)
capture = runpy.run_path(str(ticket/"queue-overlap-working-custody.py"))["capture"]
root = os.open(repo,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
destination = os.open(output,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
saved = []
try:
    with os.fdopen(os.open("working.jsonl",os.O_WRONLY|os.O_CREAT|os.O_EXCL|os.O_NOFOLLOW,0o600,dir_fd=destination),"w") as evidence:
        for index,row in enumerate(files):
            witness = row["working"]
            archive = capture(root,destination,row["path"],f"{index:03d}.blob",witness["bytes"])
            if not (archive.get("stable") and archive["kind"]=="file" and archive["sha256"]==witness["sha256"] and archive["bytes"]==witness["bytes"] and bool(archive["mode"] & 0o111)==witness["executable"]):
                raise ValueError("working bytes changed since observation")
            evidence.write(json.dumps({**row,"archive":archive},ensure_ascii=False)+"\n")
            evidence.flush()
            os.fsync(evidence.fileno())
            saved.append(archive["bytes"])
    os.fsync(destination)
finally:
    os.close(destination)
    os.close(root)
vault_fd = os.open(vault,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
try:
    os.fsync(vault_fd)
finally:
    os.close(vault_fd)
print(json.dumps({"preserved":len(saved),"bytes":sum(saved)}))
