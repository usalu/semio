"""🚦 Where every person stands: `status.py <catalog humans folder> <landing folder> <proof summary> <live summary>` prints one line per person (landed or not, the last candidate line, the last live proof line of the file as it is now) and the totals."""
import hashlib
import pathlib
import sys

humans, landing, proof, live = (pathlib.Path(p) for p in sys.argv[1:5])
last = lambda path: {line.split(" ")[0] + " " + line.split(" ")[1]: line.rstrip() for line in (path.read_text(encoding="utf8").splitlines() if path.exists() else []) if " " in line}
proofs, lives = last(proof), last(live)
totals = {"landed": 0, "proven": 0, "candidate failing": 0, "waiting": 0}
for folder in sorted(humans.iterdir()):
    file = folder / "🔣️.json"
    if not file.exists():
        continue
    name, data = folder.name, file.read_bytes()
    sha = hashlib.sha256(data).hexdigest()[:16]
    candidate = landing / f"{name}.json"
    landed = candidate.exists() and candidate.read_bytes() == data
    lived = lives.get(f"{name} {sha}", "")
    proven = landed and " measure 0 " in lived and " check 0 " in lived and " validate 0: VALID" in lived and "0 FAIL" in lived and " gate 0:" in lived
    line = proofs.get(f"{name} {sha}", "")
    state = "PROVEN" if proven else "landed, proof " + ("pending" if not lived else "FAILING: " + lived[len(name) + 18 : 200]) if landed else "candidate: " + line[len(name) + 18 : 230] if line else "waiting"
    totals["landed"] += landed; totals["proven"] += proven; totals["candidate failing"] += (not landed and bool(line)); totals["waiting"] += (not landed and not line)
    print(f"{name}: {state}")
print(totals)
