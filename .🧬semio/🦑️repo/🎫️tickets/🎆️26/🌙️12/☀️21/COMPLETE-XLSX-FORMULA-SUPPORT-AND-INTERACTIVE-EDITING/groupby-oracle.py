"""Check language-neutral grouping examples using pandas."""
from pathlib import Path
import json
import pandas as pd
root=Path(__file__).resolve().parents[7]
f=root/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧮️formula-recalculation/🧮️groupby.json"
cases=json.loads(f.read_text())['arrays'];frame=pd.DataFrame({'key':['b','a','b','c'],'value':[2,3,6,7]}); grouped=frame.groupby('key',sort=True)['value']
for case,method in zip(cases[:5],['sum','count','mean','min','max']):
 actual=[[key,float(value)] for key,value in getattr(grouped,method)().items()];assert actual==case['result'],(method,actual,case['result'])
actual=[[key,float(value)] for key,value in grouped.sum().sort_values(ascending=False,kind='stable').items()];assert actual==cases[5]['result']
print('Verified six GROUPBY outputs with pandas')
