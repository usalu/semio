"""📁 Check folder marker identity and elapsed public projection time over Unicode directories."""
from pathlib import Path
import hashlib,json,statistics,subprocess,sys,time
t=Path(__file__).parent
g=t/"🗑️generated"
root=g/"marker-probes"
commands=[Path(s).resolve() for s in sys.argv[1:]]
assert len(list(root.glob("group*/*.rs")))==7680
expected={p.name:("required" if (p/"Cargo.toml").exists() else "organization") for p in root.glob("group*")}
assert len(expected)==64 and list(expected.values()).count("required")==16
def folders(n):
 if n["Kind"]=="folder":yield n["Data"]["path"],n["Data"]["kind"]
 for c in n.get("Children") or []:yield from folders(c)
reference=None
samples=[[] for _ in commands]
for i in range(5):
 for j in (range(len(commands)) if not i%2 else reversed(range(len(commands)))):
  tick=time.monotonic()
  result=subprocess.run([commands[j],"--repo",root,"--lang=en","--json","tree","monorepo","--only-folder"],capture_output=True,check=True)
  samples[j].append(1000*(time.monotonic()-tick))
  assert dict(folders(json.loads(result.stdout)))==expected
  if reference is None:reference=result.stdout
  assert result.stdout==reference
record={"files":7680,"folders":64,"digests":[hashlib.sha256(p.read_bytes()).hexdigest() for p in commands],"output":hashlib.sha256(reference).hexdigest(),"samplesMs":samples,"mediansMs":list(map(statistics.median,samples))}
dest=g/"routes"/("folder-marker-baseline.json" if len(commands)==1 else "folder-marker-comparison.json")
dest.write_text(json.dumps(record,indent=2));print(record["mediansMs"])
