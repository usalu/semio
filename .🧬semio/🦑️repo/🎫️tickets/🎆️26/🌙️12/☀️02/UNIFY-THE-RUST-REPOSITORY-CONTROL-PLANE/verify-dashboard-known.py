"""📸 Observe first cached command inventory after catalog drift."""
import hashlib,json,os,subprocess,sys,tempfile
from pathlib import Path
T=Path(__file__).resolve().parent;G=T/"🗑️generated";root=next(p for p in T.parents if (p/"Cargo.toml").exists());fixture=json.loads((root/"🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧫️fixtures/🎮️registry/🏗️workspace.json").read_text());binary=Path(sys.argv[1]).resolve();rows=[]
with tempfile.TemporaryDirectory(prefix="dashboard-known-",dir=G) as d:
 for mode in ("missing","invalid","alternate"):
  work=Path(d)/mode
  for row in fixture["files"]:
   path=work/row["path"];path.parent.mkdir(parents=True,exist_ok=True);path.write_text(json.dumps(row["json"],ensure_ascii=False) if "json" in row else row["text"])
  other=work/"other";other.mkdir();catalog_file=work/"catalog/🚀️playgrounds.json";source=catalog_file.read_bytes();data=json.loads(source);alternate=dict(data[0],variant="unique-alternate");(other/"🚀️playgrounds.json").write_text(json.dumps([alternate],ensure_ascii=False))
  p=subprocess.run([binary,work,mode],capture_output=True,timeout=20);assert p.returncode==0,(mode,p.stderr)
  lines=p.stdout.decode().splitlines();assert lines[0]=="known",lines;rows.append({"mode":mode,"known":lines[0],"stalePlayground":"playground:shell" in lines,"independent":"workspace:verify" in lines,"alternate":"playground:unique-alternate" in lines,"sourceSha256":hashlib.sha256(source).hexdigest()})
assert all(row["independent"] for row in rows)
if binary.name.endswith("after"):
 assert all(not row["stalePlayground"] and row["alternate"]==(row["mode"]=="alternate") for row in rows),rows
receipt={"binary":str(binary),"sha256":hashlib.sha256(binary.read_bytes()).hexdigest(),"cases":rows};(G/("routes/dashboard-known-"+binary.name+".json")).write_text(json.dumps(receipt,indent=2));print(json.dumps(receipt))
