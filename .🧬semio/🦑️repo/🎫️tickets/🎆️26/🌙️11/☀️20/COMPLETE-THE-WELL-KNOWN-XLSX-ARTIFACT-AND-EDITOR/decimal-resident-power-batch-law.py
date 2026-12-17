import json
from pathlib import Path
powers=[1,26,27,28,53,54,55,100,1092]
rows=[]
for n in powers:
 value=5**n
 limbs=[]
 while value:
  limbs.append(value&0xffffffff)
  value>>=32
 rows.append([n,limbs])
for n in [1,2,63,120]:
 value=((1<<(32*n))-1)*5**27
 limbs=[]
 while value:
  limbs.append(value&0xffffffff)
  value>>=32
 rows.append(['carry-'+str(n),limbs])
p=Path(__file__).parent/'🗑️generated'/'decimal-fallback'/'boxed'/'power-batch-oracle.json'
p.write_text(json.dumps(rows))
print(json.dumps({'cases':len(rows)}))
