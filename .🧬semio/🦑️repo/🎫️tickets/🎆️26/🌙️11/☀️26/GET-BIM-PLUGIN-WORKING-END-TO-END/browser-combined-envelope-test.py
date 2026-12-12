from pathlib import Path
import importlib.util,json,sqlite3
r=Path(__file__).parent
spec=importlib.util.spec_from_file_location("combined",r/"browser-combined-envelope.py")
m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
v=json.loads((r/"browser-combined-envelope-vectors.json").read_text())
db=sqlite3.connect(":memory:")
q="""SELECT CASE WHEN json_extract(?1, "$.parent") AND json_extract(?1, "$.ancestry") AND json_extract(?1, "$.receipt") AND json_extract(?1, "$.live") AND json_extract(?1, "$.publisherReady") AND NOT json_extract(?1, "$.runnerLive") AND NOT json_extract(?1, "$.cancelled") AND json_extract(?1, "$.reserved") >= json_extract(?1, "$.service") + json_extract(?1, "$.smoke") + json_extract(?1, "$.margin") AND json_extract(?1, "$.demandGrant") >= json_extract(?1, "$.requiredDemand") THEN "accept" ELSE "stop" END"""
for row in v["cases"]:
 x={**v["base"],**row["change"]}; actual=m.decision(x);oracle=db.execute(q,(json.dumps(x),)).fetchone()[0]
 assert actual==oracle==row["expect"],row["id"]
print(len(v["cases"]), "neutral vectors agree with SQLite")
