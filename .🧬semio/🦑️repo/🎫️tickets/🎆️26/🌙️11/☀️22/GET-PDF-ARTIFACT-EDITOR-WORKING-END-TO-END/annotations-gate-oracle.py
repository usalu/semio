"""🧾️ Independent SQLite witness for localized annotation release evidence."""
import json
import sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name("annotations-gate.cases.json").read_text())
db = sqlite3.connect(":memory:")
sql = """
WITH args(locale, doc) AS (SELECT ?,?),
first(log) AS (SELECT json_extract(doc,'$[0].evidence.log') FROM args),
row1(e) AS (SELECT json_extract(doc,'$[1].evidence') FROM args),
row4(e) AS (SELECT json_extract(doc,'$[4].evidence') FROM args)
SELECT json_array_length(doc)=6
   AND json_extract(doc,'$[0].step') =
       (CASE locale WHEN 'de' THEN 'de ' ELSE '' END) ||
       'create-annotation rail: all 8 kinds add a text-layer row'
   AND json_extract(doc,'$[0].evidence.before')=5
   AND (SELECT group_concat(json_extract(value,'$.name'),',') FROM first,json_each(log))=
       'highlight,underline,strikeOut,squiggly,ink,linkUri,linkPage,note'
   AND (SELECT count(*) FROM first,json_each(log) WHERE json_extract(value,'$.grew')=1 AND json_type(value,'$.covered')='false')=8
   AND (SELECT json_extract(e,'$.count')=13 AND json_extract(e,'$.afterUndo')=12 AND json_extract(e,'$.afterRedo')=13 FROM row1)
   AND json_array_length(doc,'$[2].evidence.alerts')>0
   AND json_extract(doc,'$[3].evidence.oracle')='ORACLE OK create present'
   AND (SELECT json_extract(e,'$.rows')=13 AND json_extract(e,'$.reopenedNote')=1 AND instr(json_extract(e,'$.notice'),'file-opened')>0 FROM row4)
   AND json_extract(doc,'$[5].evidence.oracle')='ORACLE OK create present'
FROM args
"""
for case in cases:
    result = db.execute(sql, [case["locale"], json.dumps(case["rows"])]).fetchone()[0]
    assert bool(result) == case["expected"], case["name"]
print(f"{len(cases)} independent SQLite annotation cases passed")
