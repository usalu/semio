"""🏗️ Builds the report of lane REFIT-A: build.py '<status>' '<caveats>' fills `template.md` with the tables of `report.py` and the lines of `$GEN/repro.txt` and writes `🧾️refit-A.md` at the ticket root."""
import os, subprocess, sys
A = os.path.dirname(os.path.abspath(__file__))
out = subprocess.run(["python3", os.path.join(A, "report.py")], capture_output=True, text=True).stdout
parts = out.split("\n\n")
distance, lost, margin, proof = parts[0], parts[1], parts[2], parts[3]
repro_path = os.path.join(os.path.dirname(A), "🗑️generated", "A", "repro.txt")
repro = "\n".join("- " + line for line in open(repro_path).read().splitlines()) if os.path.exists(repro_path) else "- not run yet"
text = open(os.path.join(A, "template.md")).read()
for key, value in (("STATUS", sys.argv[1]), ("TABLE-DISTANCE", distance), ("TABLE-MARGIN", margin + "\n\nChecks above 75 % or with lost IoU or box margin after the refit: " + lost.split(": ", 1)[1].strip() + "."), ("TABLE-PROOF", proof.strip()), ("REPRO", repro), ("CAVEATS", sys.argv[2])): text = text.replace(key, value, 1)
open(os.path.join(os.path.dirname(A), "🧾️refit-A.md"), "w").write(text)
print("written", len(text))
