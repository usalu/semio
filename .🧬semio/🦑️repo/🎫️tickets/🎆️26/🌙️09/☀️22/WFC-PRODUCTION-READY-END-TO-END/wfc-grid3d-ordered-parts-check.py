import base64,binascii,json,sqlite3,sys
from pathlib import Path
fixture=json.loads(Path(sys.argv[1]).read_text())
case=fixture['delivery']
with sqlite3.connect(':memory:') as db:
 results=db.execute("""
 WITH RECURSIVE incoming AS (
   SELECT key AS step, json_extract(value,'$.part') AS part,
     json_extract(value,'$.first') AS first_cell, json_extract(value,'$.count') AS cells,
     json_extract(value,'$.phase') AS expected
   FROM json_each(?)
 ), state(step, next_part, end_cell, transition) AS (
   VALUES(-1,0,0,'ignored')
   UNION ALL
   SELECT i.step,
     CASE WHEN i.part=0 AND s.next_part=0 THEN 1
          WHEN i.part=s.next_part AND i.first_cell=s.end_cell THEN (i.part+1)%3
          ELSE s.next_part END,
     CASE WHEN i.part=0 AND s.next_part=0 THEN i.cells
          WHEN i.part=s.next_part AND i.first_cell=s.end_cell THEN CASE WHEN i.part=2 THEN 0 ELSE i.first_cell+i.cells END
          ELSE s.end_cell END,
     CASE WHEN i.part=0 AND s.next_part=0 THEN 'staged'
          WHEN i.part=s.next_part AND i.first_cell=s.end_cell THEN CASE WHEN i.part=2 THEN 'ready' ELSE 'staged' END
          ELSE 'ignored' END
   FROM state s JOIN incoming i ON i.step=s.step+1
 )
 SELECT i.expected, s.transition FROM incoming i JOIN state s USING(step) ORDER BY i.step
 """,(json.dumps(case),)).fetchall()
 assert len(results)==len(case) and all(a==b for a,b in results),results
 print(f'{len(results)} Grid3D delivery steps matched the SQLite oracle')
 with sqlite3.connect(':memory:') as whole_db:
  decisions=whole_db.execute("""
   SELECT json_extract(value,'$.accept'),
      json_extract(value,'$.part')=0 AND json_extract(value,'$.first')=0 AND json_extract(value,'$.count')=9
   FROM json_each(?)
  """,(json.dumps(fixture['wholeDelivery']),)).fetchall()
  assert len(decisions)==len(fixture['wholeDelivery']) and all(a==b for a,b in decisions),decisions
  print(f'{len(decisions)} Grid3D whole deliveries matched the SQLite oracle')
alphabet=fixture['wireAlphabet']
symbols=alphabet['sextets']
width=alphabet['width']
assert symbols==''.join(chr(base64.b64encode(bytes((value << (8-width),)))[0]) for value in range(1<<width))
for invalid in alphabet['invalid']:
 try:
  base64.b64decode(invalid.encode()+b"AAA",validate=True)
 except (binascii.Error,ValueError):
  continue
 raise AssertionError(invalid)
print(f'{len(symbols)} Grid3D sextets and {len(alphabet["invalid"])} invalid symbols matched standard Base64')
