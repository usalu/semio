"""Independent oracle of the chunked-hold vector: a seeded memo of owners that reference rows of one shared row table by id, and the verdict of each owner (it holds when none of the rows it references is stale). Prints the vector as JSON."""
import json,random
rng=random.Random(20261128)
ROWS,OWNERS,STALE=360,36,6
rows=[{"id":i,"path":"tree/f%d"%i,"kind":"exists","fact":True} for i in range(ROWS)]
stale=set(rng.sample(range(ROWS),STALE))
for i in stale: rows[i]["fact"]=False
owners=[]
for o in range(OWNERS):
    size=rng.choice([20,60,200,330]) if o%9==0 else rng.randint(5,80)
    ids=[rng.randrange(ROWS) for _ in range(size)]
    if o%4==0: ids=[i for i in ids if i not in stale]
    owners.append({"name":"owner-%02d"%o,"ids":ids})
referenced=sorted({i for owner in owners for i in owner["ids"]})
vector={
 "seed":20261128,
 "rows":rows,
 "owners":[{"name":o["name"],"ids":o["ids"],"holds":not any(i in stale for i in o["ids"])} for o in owners],
 "references":sum(len(o["ids"]) for o in owners),
 "distinctReferenced":len(referenced),
 "tableSize":len(rows),
 "chunkRows":[1000000,64,7,1],
}
print(json.dumps(vector,indent=1))
