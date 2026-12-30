import json, sqlite3
from pathlib import Path
fixture=json.loads(Path(__file__).with_name("resident-projection.json").read_text())

def model(events):
 state="idle"; reads=actual=commits=mismatches=0; result=source_error=settlement_error=None; canceled=False
 for event in events:
  op=event["op"]; value=event.get("value")
  if op=="wrong-owner":
   assert state in ("admitted","observed","settling") and event["identity"]!=fixture["identity"]; mismatches+=1; continue
  if state=="idle" and op=="deny": continue
  if state=="idle" and op=="admit": state="admitted"; continue
  if state=="admitted" and op=="cancel": state="cancelled"; continue
  if state=="admitted" and op=="observe":
   state="observed"; reads+=1; actual+=1
   if value.startswith("!"): source_error=value[1:]
   else: result=value
   continue
  if state in ("observed","settling") and op=="pending": state="settling"; continue
  if state in ("observed","settling") and op=="cancel": canceled=True; state="settling"; continue
  if state in ("observed","settling") and op=="accept":
   state="refused" if source_error else "cancelled" if canceled else "ready"
   if state=="ready": commits+=1
   continue
  if state in ("observed","settling") and op=="refuse": settlement_error=value; state="refused"; continue
  raise AssertionError((state,op))
 return dict(state=state,reads=reads,actual=actual,commits=commits,result=result,sourceError=source_error,settlementError=settlement_error,mismatches=mismatches)

sql="""
WITH RECURSIVE trace(n,state,reads,actual,commits,result,source_error,settlement_error,mismatches,canceled) AS (
 VALUES(0,'idle',0,0,0,NULL,NULL,NULL,0,0)
 UNION ALL
 SELECT t.n+1,
 CASE WHEN json_extract(j.value,'$.op')='admit' AND state='idle' THEN 'admitted'
 WHEN json_extract(j.value,'$.op')='observe' AND state='admitted' THEN 'observed'
 WHEN json_extract(j.value,'$.op')='cancel' AND state='admitted' THEN 'cancelled'
 WHEN json_extract(j.value,'$.op') IN ('pending','cancel') AND state IN ('observed','settling') THEN 'settling'
 WHEN json_extract(j.value,'$.op')='refuse' AND state IN ('observed','settling') THEN 'refused'
 WHEN json_extract(j.value,'$.op')='accept' AND state IN ('observed','settling') THEN CASE WHEN source_error IS NOT NULL THEN 'refused' WHEN canceled THEN 'cancelled' ELSE 'ready' END ELSE state END,
 reads+(json_extract(j.value,'$.op')='observe'),actual+(json_extract(j.value,'$.op')='observe'),
 commits+(json_extract(j.value,'$.op')='accept' AND source_error IS NULL AND NOT canceled),
 CASE WHEN json_extract(j.value,'$.op')='observe' AND substr(json_extract(j.value,'$.value'),1,1)!='!' THEN json_extract(j.value,'$.value') ELSE result END,
 CASE WHEN json_extract(j.value,'$.op')='observe' AND substr(json_extract(j.value,'$.value'),1,1)='!' THEN substr(json_extract(j.value,'$.value'),2) ELSE source_error END,
 CASE WHEN json_extract(j.value,'$.op')='refuse' THEN json_extract(j.value,'$.value') ELSE settlement_error END,
 mismatches+(json_extract(j.value,'$.op')='wrong-owner' AND (json_extract(j.value,'$.identity.action')!=json_extract(?2,'$.action') OR json_extract(j.value,'$.identity.receipt')!=json_extract(?2,'$.receipt') OR json_extract(j.value,'$.identity.physical')!=json_extract(?2,'$.physical'))), canceled OR (json_extract(j.value,'$.op')='cancel' AND state IN ('observed','settling'))
 FROM trace t JOIN json_each(?1) j ON CAST(j.key AS INTEGER)=t.n
) SELECT state,reads,actual,commits,result,source_error,settlement_error,mismatches FROM trace ORDER BY n DESC LIMIT 1
"""
db=sqlite3.connect(':memory:')
keys=['state','reads','actual','commits','result','sourceError','settlementError','mismatches']
for case in fixture['cases']:
 observed=model(case['events']); oracle=dict(zip(keys,db.execute(sql,(json.dumps(case['events']),json.dumps(fixture['identity']))).fetchone()))
 assert observed==case['expected'],(case['id'],'model',observed,case['expected'])
 assert oracle==case['expected'],(case['id'],'sqlite',oracle,case['expected'])
for illegal in ([{"op":"admit"},{"op":"observe","value":"v"},{"op":"pending"},{"op":"observe","value":"v"}], [{"op":"admit"},{"op":"cancel"},{"op":"observe","value":"v"}]):
 try: model(illegal)
 except AssertionError: pass
 else: raise AssertionError("illegal replay accepted")
print(f"{len(fixture['cases'])} resident projection traces agree with SQLite oracle; illegal replays rejected")
