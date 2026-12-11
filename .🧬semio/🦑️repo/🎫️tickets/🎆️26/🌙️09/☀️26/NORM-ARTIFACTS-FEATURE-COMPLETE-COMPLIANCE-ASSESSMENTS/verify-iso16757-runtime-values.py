from pathlib import Path
import json, sqlite3, subprocess
root = next(p.parent for p in Path(__file__).resolve().parents if p.name == '.🧬semio')
base = root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/📚️part4/⏱️runtime-values'
source=(base/'🦀️.rs').read_text(); code=source[source.index('#[derive(Clone, Copy, Debug, PartialEq, Eq)]'):source.index('pub(super) fn check_runtime_values')]
cases=json.loads((base/'cases.json').read_text()); out=Path(__file__).parent/'🗑️generated'; out.mkdir(exist_ok=True)
q=lambda value:json.dumps(value,ensure_ascii=False)
body=[]
for case in cases:
 defs=','.join('Definition{id:%s.into(),kind:PropertyKind::%s,dictionary_property_id:%s}'%(q(id),kind,'None' if link is None else 'Some(%s.into())'%q(link)) for id,kind,link in case['definitions'])
 props=','.join('Property{id:%s.into(),kind:PropertyKind::%s}'%(q(id),kind) for id,kind in case['dictionary'])
 body.append('let c=Catalogue{property_definitions:vec![%s]};let d=Dictionary{properties:vec![%s]};let mut n=100;println!("{:?}",value_kind(&c,&d,"p",&mut n));'%(defs,props))
body.append('let c=Catalogue{property_definitions:vec![Definition{id:"p".into(),kind:PropertyKind::Static,dictionary_property_id:None}]};let d=Dictionary{properties:vec![]};assert_eq!(value_kind(&c,&d,"p",&mut 0),Verdict::Unknown);')
src=out/'iso-runtime-values.rs';src.write_text('''#[derive(Clone,Copy,PartialEq,Eq)] enum PropertyKind { Static, Dynamic, External, Selection }
struct Definition{id:String,kind:PropertyKind,dictionary_property_id:Option<String>} struct Catalogue{property_definitions:Vec<Definition>}
struct Property{id:String,kind:PropertyKind} struct Dictionary{properties:Vec<Property>}
'''+code+'\nfn main(){'+''.join(body)+'}')
subprocess.run(['/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc','--edition=2021',str(src),'-o',str(out/'iso-runtime-values')],check=True)
actual=subprocess.check_output([str(out/'iso-runtime-values')],text=True).splitlines()
db=sqlite3.connect(':memory:');db.executescript('create table defs(id text, kind text, dictionary_id text); create table dictionary(id text, kind text);')
for case,result in zip(cases,actual):
 db.executescript('delete from defs; delete from dictionary;');db.executemany('insert into defs values(?,?,?)',case['definitions']);db.executemany('insert into dictionary values(?,?)',case['dictionary'])
 row=db.execute('''with d as (select count(*) n,min(kind) kind,min(dictionary_id) ref from defs where id='p'), x as (select count(*) n,min(kind) kind from dictionary where id=(select ref from d)) select case when d.n<>1 then 'Unknown' when d.ref is not null and (x.n<>1 or d.kind<>x.kind) then 'Unknown' when d.kind='Static' then 'Static' when d.kind in ('Dynamic','External') then 'Runtime' else 'Unknown' end from d cross join x''').fetchone()[0]
 assert result==row==case['expected'],(case['id'],result,row,case['expected'])
assert len(actual)==len(cases)
print(f'{len(cases)} Rust runtime-value cases agree with independent SQLite; exhausted work is unverified')
