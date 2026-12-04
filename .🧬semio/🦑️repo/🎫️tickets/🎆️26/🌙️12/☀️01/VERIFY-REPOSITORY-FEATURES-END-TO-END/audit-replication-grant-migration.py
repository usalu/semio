#!/usr/bin/env python3
import json, sqlite3, subprocess
from pathlib import Path
root=Path.cwd()
base=root / "🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained"
fixture=json.loads((base / "🧪️tests/🧫️fixtures/🔣️.json").read_text())
source=(base / "🪡️field/📦️packages/🦀️rust/🦀️.rs").read_text()
line=next(line for line in source.splitlines() if line.startswith("pub fn retained_mutation_demand_fits("))
rows=[]
db=sqlite3.connect(":memory:")
for row in fixture["grants"]:
 d,g=row["demand"],row["grant"]
 actual=(g["maximumItems"]>0 and g["maximumCopyBytes"]>=d["copyBytes"] and g["maximumCapacityBytes"]>=d["capacityBytes"] and g["maximumReleaseBytes"]>=d["releaseBytes"] and g["maximumDepth"]>=d["depth"])
 assert actual==row["admitted"]
 sqlite=db.execute("select ? > 0 and ? >= ? and ? >= ? and ? >= ? and ? >= ?",(g["maximumItems"],g["maximumCopyBytes"],d["copyBytes"],g["maximumCapacityBytes"],d["capacityBytes"],g["maximumReleaseBytes"],d["releaseBytes"],g["maximumDepth"],d["depth"])).fetchone()[0]
 assert bool(sqlite)==actual
 vals=[d["copyBytes"],d["capacityBytes"],d["releaseBytes"],d["depth"],g["maximumItems"],g["maximumCopyBytes"],g["maximumCapacityBytes"],g["maximumReleaseBytes"],g["maximumDepth"]]
 rows.append("assert_eq!(retained_mutation_demand_fits(RetirementDemand{copy_bytes:%d,capacity_bytes:%d,release_bytes:%d,depth:%d},RetainedCloneGrant{maximum_items:%d,maximum_copy_bytes:%d,maximum_capacity_bytes:%d,maximum_release_bytes:%d,maximum_depth:%d}),%s);" % (*vals,str(actual).lower()))
program="struct RetirementDemand{copy_bytes:usize,capacity_bytes:usize,release_bytes:usize,depth:usize}\nstruct RetainedCloneGrant{maximum_items:usize,maximum_copy_bytes:usize,maximum_capacity_bytes:usize,maximum_release_bytes:usize,maximum_depth:usize}\n"+line+"\nfn main(){"+"".join(rows)+"}\n"
out=root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️01/VERIFY-REPOSITORY-FEATURES-END-TO-END/🗑️generated/replication-grants"
out.parent.mkdir(parents=True,exist_ok=True)
try:
 subprocess.run([str(root/".cache/b/t/m/b/bin/rustc"),"--edition=2021","-o",str(out),"-"],input=program,text=True,check=True)
 subprocess.run([str(out)],check=True)
finally:
 out.unlink(missing_ok=True)
work=json.loads((base / "🧪️tests/🔣️work-grant.json").read_text())["initialQuote"]
assert db.execute("select ? > 1 and ? = 0",(work["aliasWork"],work["zeroBudget"])).fetchone()[0]==1
db.close()
print("actual retained grant predicate, Python and SQLite agree on",len(rows),"neutral cases; SQLite confirms the authored alias-work bounds")
