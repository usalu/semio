"""🔏️ States the edit-id digest law at its rate, up to 64 framed bytes for one work unit (since c7d39e7de949), with the block named in the corpus:
apply.py --root <tree> [--check] (safe to run twice)."""
import json,pathlib,sys
check='--check' in sys.argv
root=pathlib.Path(sys.argv[sys.argv.index('--root')+1])
folder=root/'🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📒️ledger/🏁️publication/📚️metadata/🧪️tests'
law,corpus,schema,oracle=folder/'🦀️.rs',folder/'🔣️digest.json',folder/'🧬️digest-schema.json',folder/'🔬️digest-oracle.ts'
edits={}
def replace(path,old,new):
    text=edits.get(path) or path.read_text()
    if new in text: return
    assert text.count(old)==1,f'{path.name}: {text.count(old)} x {old[:80]!r}'; edits[path]=text.replace(old,new)

replace(law,'serde_json::from_str(include_str!("🔣️digest.json")).unwrap();for row in rows.as_array().unwrap(){',
    'serde_json::from_str(include_str!("🔣️digest.json")).unwrap();let block=usize::try_from(rows["unitBytes"].as_u64().unwrap()).unwrap();assert_eq!(block,crate::native_digest::NATIVE_EDIT_DIGEST_UNIT_BYTES,"the corpus and the digest name one block");for row in rows["rows"].as_array().unwrap(){')
replace(law,'assert!(turn.work<=1);work+=turn.work;exact(turn.result.unwrap(),heap);','assert!(turn.work<=1);work+=turn.work;let progress=turn.result.unwrap();assert!(progress.copied_bytes<=block||digest.digest().is_some(),"one unit hashes at most one block");exact(progress,heap);')
replace(law,'assert!(work>=id.len()as u128);','let extent=b"semio.artifact.cursor.v2".len()+8+b"edit-id".len()+8+id.len();assert_eq!(work,(extent.div_ceil(block)+1)as u128,"one unit for every started block and one to finish");')

if not isinstance(json.loads(corpus.read_text()),dict):
    edits[corpus]='{"unitBytes":64,"rows":'+corpus.read_text().strip()+'}\n'
    rows=json.loads(schema.read_text()); draft=rows.pop('$schema')
    edits[schema]=json.dumps({'$schema':draft,'type':'object','additionalProperties':False,'required':['unitBytes','rows'],'properties':{'unitBytes':{'const':64},'rows':rows}},separators=(',',':'))+'\n'
replace(oracle,'for(const row of cases){','for(const row of cases.rows){')
replace(oracle,'${cases.length} cases','${cases.rows.length} cases')

for path,text in edits.items():
    print(('would write ' if check else 'write ')+str(path.relative_to(root)))
    if not check: path.write_text(text)
