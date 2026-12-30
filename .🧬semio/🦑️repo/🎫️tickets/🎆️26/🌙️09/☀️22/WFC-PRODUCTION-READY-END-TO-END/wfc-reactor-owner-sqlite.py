from pathlib import Path
import json,sqlite3
rows=json.loads(Path(__file__).with_name("wfc-reactor-owner-cases.json").read_text())
db=sqlite3.connect(":memory:")
def uint(path):
 v=f"json_extract(o, '{path}')"
 return f"(json_type(o, '{path}')='text' AND length({v}) BETWEEN 1 AND 20 AND {v} NOT GLOB '*[^0-9]*' AND ({v}='0' OR substr({v},1,1)<>'0') AND (length({v})<20 OR {v}<='18446744073709551615'))"
def n32(path):
 return f"(json_type(o, '{path}')='integer' AND json_extract(o, '{path}') BETWEEN 0 AND 4294967295)"
def count(path,n):return f"(SELECT count(*) FROM json_each(o, '{path}'))={n}"
origin=f"(json_type(o, '$.origin')='null' OR (json_type(o, '$.origin')='object' AND {count('$.origin',2)} AND {uint('$.origin.activationGeneration')} AND {uint('$.origin.actionSequence')}))"
valid=f"""WITH w(o) AS (SELECT ?) SELECT CASE
WHEN json_extract(o,'$.kind')='independent' THEN {count('$',1)}
WHEN json_extract(o,'$.kind')='toolRun' THEN {count('$',5)} AND {n32('$.instance')} AND {uint('$.run')} AND {n32('$.generation')} AND json_type(o,'$.baseRevision')='text' AND length(json_extract(o,'$.baseRevision'))=64 AND json_extract(o,'$.baseRevision') NOT GLOB '*[^0-9a-f]*'
WHEN json_extract(o,'$.kind')='mounted' THEN {count('$',5)} AND {origin} AND {uint('$.operation')} AND {uint('$.generation')} AND {n32('$.instance')}
ELSE 0 END FROM w"""
for row in rows:
 accepted=bool(db.execute(valid,(json.dumps(row["wireOwner"]),)).fetchone()[0]);actual=row["wireOwner"] if accepted else None
 assert actual==row["expectedOwner"],row["id"];assert row["provenanceAuthorizes"] is False
print(f"SQLite independently validated {len(rows)} provenance cases; no wire authority")
