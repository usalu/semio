from pathlib import Path
import json, sqlite3, subprocess
root=next(p.parent for p in Path(__file__).resolve().parents if p.name=='.🧬semio')
base=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/📚️part4/🔗️property-kind'
source=(base/'🦀️.rs').read_text();code=source[source.index('#[derive(Clone, Copy, Debug, PartialEq, Eq)]'):source.index('pub(super) fn check_property_kinds')]
cases=json.loads((base/'cases.json').read_text());out=Path(__file__).parent/'🗑️generated';out.mkdir(exist_ok=True)
q=lambda value:json.dumps(value,ensure_ascii=False)
body=[]
for case in cases:
 props=','.join('Property{id:%s.into(),kind:PropertyKind::%s}'%(q(id),kind) for id,kind in case['dictionary'])
 link='None' if case['link'] is None else 'Some(%s.into())'%q(case['link'])
 body.append('let d=PropertyDefinition{kind:PropertyKind::%s,dictionary_property_id:%s};let dict=Dictionary{properties:vec![%s]};let mut n=100;println!("{:?}",property_kind(&d,&dict,&mut n));'%(case['kind'],link,props))
body.append('let d=PropertyDefinition{kind:PropertyKind::Static,dictionary_property_id:Some("d".into())};let dict=Dictionary{properties:vec![Property{id:"d".into(),kind:PropertyKind::Static}]};assert_eq!(property_kind(&d,&dict,&mut 0),Verdict::Unknown);')
src=out/'iso-linked-kind.rs';src.write_text('''#[derive(Clone,Copy,PartialEq,Eq)] enum PropertyKind { Static, Dynamic, External, Selection }
struct PropertyDefinition{kind:PropertyKind,dictionary_property_id:Option<String>} struct Property{id:String,kind:PropertyKind} struct Dictionary{properties:Vec<Property>}
'''+code+'\nfn main(){'+''.join(body)+'}')
subprocess.run(['/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc','--edition=2021',str(src),'-o',str(out/'iso-linked-kind')],check=True)
actual=subprocess.check_output([str(out/'iso-linked-kind')],text=True).splitlines()
db=sqlite3.connect(':memory:');db.execute('create table dictionary(id text, kind text)')
for case,result in zip(cases,actual):
 db.execute('delete from dictionary');db.executemany('insert into dictionary values(?,?)',case['dictionary'])
 row=db.execute('''with x as (select count(*) n,min(kind) kind from dictionary where id=?) select case when ? is null or x.n<>1 or ?='Selection' or x.kind='Selection' then 'Unknown' when ?=x.kind then 'Consistent' else 'Conflict' end from x''',(case['link'],case['link'],case['kind'],case['kind'])).fetchone()[0]
 assert result==row==case['expected'],(case['id'],result,row,case['expected'])
assert len(actual)==len(cases)
print(f'{len(cases)} Rust linked-kind cases agree with independent SQLite; exhausted work is unverified')
