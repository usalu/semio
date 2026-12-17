from pathlib import Path
import hashlib,json,subprocess,zipfile
p=Path(__file__).parent
rustc=subprocess.run(["rustup","which","--toolchain","nightly-2026-07-20","rustc"],capture_output=True,text=True,check=True).stdout.strip()
with zipfile.ZipFile(p/"🗑️generated/fleet-browser-head-differences-dec11.zip") as z:
 rows=[r for r in json.loads(z.read("manifest.json"))["items"] if r["state"]=="compare-both-changes" and r["path"].startswith("✏️s/")]
 for i,row in enumerate(rows):
  source=z.read(row["heldSha256"])
  if hashlib.sha256(source).hexdigest()!=row["heldSha256"]:raise SystemExit("held hash mismatch")
  result=subprocess.run([rustc,"--edition=2021","--crate-name",f"draw_candidate_{i}","--crate-type=lib","-Zunpretty=ast-tree","-"],input=source,stdout=subprocess.DEVNULL,stderr=subprocess.PIPE)
  print(row["path"],"parse",result.returncode)
  if result.returncode:
   print(result.stderr.decode(errors="replace")[:3000]);raise SystemExit(result.returncode)
