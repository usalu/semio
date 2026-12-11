from pathlib import Path
import copy,json,sqlite3,struct
from jsonschema import Draft7Validator
root=next(p.parent for p in Path(__file__).resolve().parents if p.name=='.🧬semio')
base=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any'
schema=json.loads((base/'🧬️schema/📸️snapshot/🔣️.json').read_text())['properties']['thermalBridgeCorrection']
evidence={'category':'B','coverageConfirmed':True,'bridges':[{'id':'reveal','source':'Bavaria guide figure 9','lengthM':48.3,'actualPsiWMk':0.18,'referencePsiWMk':0.07},{'id':'unlisted','source':'project calculation','lengthM':3.0,'actualPsiWMk':-0.02,'referencePsiWMk':None}]}
validator=Draft7Validator(schema)
assert validator.is_valid(evidence) and validator.is_valid(None)
invalid=copy.deepcopy(evidence);del invalid['bridges'][0]['source'];assert not validator.is_valid(invalid)
invalid=copy.deepcopy(evidence);invalid['category']='C';assert not validator.is_valid(invalid)
invalid=copy.deepcopy(evidence);invalid['bridges'][0]['lengthM']='48.3';assert not validator.is_valid(invalid)
connection=sqlite3.connect(':memory:');connection.executescript((base/'🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql').read_text())
connection.execute("insert into din18599_document values(1,'Residential','Detached','Residential','DetailedMonthly',1,1,1,0.1,'C',0,'finite',0,'finite',0,'finite',0,'finite')")
connection.execute('insert into din18599_bridge_correction values(1,1,?,?)',(evidence['category'],int(evidence['coverageConfirmed'])))
def word(x): return struct.unpack('>q',struct.pack('>d',x))[0]
for i,row in enumerate(evidence['bridges']):
 values=[row[k] for k in ('lengthM','actualPsiWMk','referencePsiWMk')]
 connection.execute('insert into din18599_bridge_evidence values(?,?,?,?,?,?,?,?,?,?,?,?,?,?)',(i+1,1,i,row['id'],row['source'],*values,*sum(([None,None] if v is None else [word(v),'finite'] for v in values),[])))
records=connection.execute('select logical_id,source,length_m,actual_psi_w_mk,reference_psi_w_mk from din18599_bridge_evidence order by ordinal').fetchall()
assert records==[(r['id'],r['source'],r['lengthM'],r['actualPsiWMk'],r['referencePsiWMk']) for r in evidence['bridges']]
print('JSON Schema: 2 valid / 3 invalid; SQLite: 2 ordered evidence rows preserved')
