"""Check pivot values and axis layout independently with pandas."""
from pathlib import Path
import json, pandas as pd
root=Path(__file__).resolve().parents[7]
f=root/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧮️formula-recalculation/🧮️pivotby.json"
cases=json.loads(f.read_text())['arrays'];sparse=pd.DataFrame({'row':['b','a','b'],'col':['x','y','y'],'val':[2,3,6]});dense=pd.DataFrame({'row':['a','a','b','b'],'col':['x','y','x','y'],'val':[2,4,3,6]})
for i,(case,op) in enumerate(zip(cases,['sum','sum','count','mean','min','max'])):
 frame=sparse if i==0 else dense
 table=frame.pivot_table(index='row',columns='col',values='val',aggfunc=op,dropna=False).sort_index().sort_index(axis=1)
 actual=[['']+list(table.columns)]+[[str(index)]+['' if pd.isna(value) else float(value) for value in row] for index,row in table.iterrows()]
 assert actual==case['result'],(case['formula'],actual,case['result'])
print('Verified six PIVOTBY matrices with pandas')
