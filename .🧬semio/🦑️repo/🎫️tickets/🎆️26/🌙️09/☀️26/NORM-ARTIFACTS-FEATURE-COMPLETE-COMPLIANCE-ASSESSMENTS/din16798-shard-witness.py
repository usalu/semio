from pathlib import Path
import re,sqlite3,tomllib
b=Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations")
shards={"zones":"🗺️zones","zones-more":"🗺️zones-more","thermal":"🌡️thermal"};db=sqlite3.connect(":memory:");db.execute("create table mounts(shard text, module text unique, files integer)")
for shard,folder in shards.items():
 text=(b/folder/"🦀️.rs").read_text()
 for path,name in re.findall(r'#\[path = "\.\./([^/]+)/🦀️\.rs"\]\s*pub mod (\w+);',text):
  d=b/path;files=list(d.rglob("*.rs"));assert len(files)==3 and {p.parent.name for p in files} >= {path,"🔺️diff","↩️inverse"};db.execute("insert into mounts values(?,?,?)",(shard,name,len(files)))
for shard,want in [("zones",25),("zones-more",28),("thermal",25)]:
 got=1+db.execute("select coalesce(sum(files),0) from mounts where shard=?",(shard,)).fetchone()[0];assert got==want and got<=32,(shard,got);print(shard,got,"Rust source files")
facade=(b/"🗺️zones/🦀️.rs").read_text()
for name in ["change_vent_monthly_fan_evidence","clear_vent_monthly_fan_evidence","change_vent_inspection_evidence","clear_vent_inspection_evidence","change_zone_hourly_comfort","clear_zone_hourly_comfort","change_zone_local_thermal_comfort","clear_zone_local_thermal_comfort"]:
 assert name in facade and db.execute("select count(*) from mounts where module=?",(name,)).fetchone()[0]==1
for lock in [Path("🌎️hub/Cargo.lock"),Path("✏️s/🔌️plugins/📕️norm/🏭️bridge/Cargo.lock"),Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/Cargo.lock")]:
 d=tomllib.loads(lock.read_text());row=next(x for x in d["package"] if x["name"]=="semio-s-artifact-norm-din16798-mut-zones");assert "semio-s-artifact-norm-din16798-mut-thermal" in row["dependencies"]
print("SQLite source inventory, facade and three Cargo lock edges passed")
