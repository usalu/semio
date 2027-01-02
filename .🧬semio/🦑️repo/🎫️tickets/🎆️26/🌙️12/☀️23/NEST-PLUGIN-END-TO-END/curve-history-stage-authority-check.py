from pathlib import Path
import json,sqlite3
p=Path(__file__).with_name("curve-history-stage-authority.json"); f=json.loads(p.read_text()); db=sqlite3.connect(":memory:")
def model(x):
    pairs=[('issuer','expectedIssuer'),('generation','expectedGeneration'),('revision','expectedRevision'),('oldOwner','expectedOldOwner'),('baseOwner','expectedBaseOwner'),('source','expectedSource'),('placed','expectedPlaced'),('missing','expectedMissing')]
    return all(x[a]==x[b] for a,b in pairs) and not x['closing'] and not x['pending'] and ((x['state'],x['request']) in [('drain','drain'),('drained','finish'),('finished','seal')]) and (x['request']=='drain' or x['placed']==x['missing']==0)
query="""select :issuer=:expectedIssuer and :generation=:expectedGeneration and :revision=:expectedRevision and :oldOwner=:expectedOldOwner and :baseOwner=:expectedBaseOwner and :source=:expectedSource and :placed=:expectedPlaced and :missing=:expectedMissing and not :closing and not :pending and ((:state='drain' and :request='drain') or (:state='drained' and :request='finish') or (:state='finished' and :request='seal')) and (:request='drain' or (:placed=0 and :missing=0))"""
for case in f['cases']:
    x=f['base']|case['changes']; actual=model(x); independent=bool(db.execute(query,x).fetchone()[0]); assert actual==independent==case['allowed'],case['name']
print(f"{len(f['cases'])} private-stage authority cases agree with SQLite; model only")
