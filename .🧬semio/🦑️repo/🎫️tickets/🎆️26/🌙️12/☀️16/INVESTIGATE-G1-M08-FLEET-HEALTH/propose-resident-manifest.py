from pathlib import Path
import difflib,hashlib,json,tomllib
root=Path.cwd();ticket=Path(__file__).parent
rows=[json.loads(line) for line in (root/".cache/f/conflicts/events.jsonl").read_text().splitlines() if line.strip()]
row=next(row for row in reversed(rows) if row.get("event")=="conflict-detected" and row.get("base")=="e997fe673a7d20b604093a3c14933bf1177483790c1460dcd714b7a2344d287d")
path=root/row["path"];local=path.read_text();remote=(root/".cache/f/preserved-held"/row["sha256"]/"payload").read_text();base=(root/".cache/f/preserved-held"/row["base"]/"payload").read_text()
for text,digest in ((local,row["local"]),(remote,row["sha256"]),(base,row["base"])):
 if hashlib.sha256(text.encode()).hexdigest()!=digest:raise ValueError("source moved or digest mismatch")
l=tomllib.loads(local);r=tomllib.loads(remote);b=tomllib.loads(base);dep="semio-framework-process-machine-state"
if dep in b["dependencies"] or dep not in l["dependencies"] or r["dependencies"].get("machine_state",{}).get("package")!=dep:raise ValueError("unexpected dependency shape")
if l["dependencies"][dep]["path"]!=r["dependencies"]["machine_state"]["path"]:raise ValueError("dependency target differs")
old=next(line for line in remote.splitlines(True) if line.startswith("machine_state = "));new=next(line for line in local.splitlines(True) if line.startswith(dep+" = "));candidate=remote.replace(old,new,1);value=tomllib.loads(candidate)
if value["dependencies"].get(dep)!=l["dependencies"][dep] or "machine_state" in value["dependencies"]:raise ValueError("candidate mismatch")
(ticket/"🗑️generated"/"resident-manifest-merge.patch").write_text("".join(difflib.unified_diff(local.splitlines(True),candidate.splitlines(True),fromfile=row["path"],tofile=row["path"],n=2)))
(ticket/"resident-manifest-reconciliation.md").write_text("# Resident Client Manifest Reconciliation\n\nRead-only unapplied candidate based on verified held local, incoming and recovered base bytes. It retains incoming package metadata and dependencies while using the locally added full machine-state dependency name; both sides name the same path. The current local Rust source imports that full name and aliases it locally. TOML parsing succeeded; Cargo resolution, peer source compatibility and current server head remain unverified. No conflict was resolved.\n")
print("candidate parsed; no files applied")
