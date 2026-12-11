from pathlib import Path
import json,sqlite3,subprocess
root=next(p.parent for p in Path(__file__).resolve().parents if p.name=='.🧬semio')
base=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/📚️part4/🪢️inheritance'
source=(base/'🦀️.rs').read_text();start=source.index('#[derive(Clone, Copy, Debug, PartialEq, Eq)]');end=source.index('pub(super) fn check_inherited_product_properties');code=source[start:end]
cases=json.loads((base/'cases.json').read_text());out=Path(__file__).parent/'🗑️generated';out.mkdir(exist_ok=True)
def quote(s):return json.dumps(s,ensure_ascii=False)
lines=[]
for case in cases:
 subjects=','.join('Subject{id:%s.into(),kind:SubjectKind::ProductClass}'%quote(x) for x in case['subjects'])
 edges=','.join('Relationship{kind:RelationshipKind::IsSubtypeOf,source_id:%s.into(),target_id:%s.into()}'%(quote(a),quote(b)) for a,b in case['edges'])
 props=','.join('Property{id:%s.into(),applicable_subject_ids:vec![%s.into()]}'%(quote(a),quote(b)) for a,b in case['properties'])
 lines.append('let dict=Dictionary{subjects:vec![%s],relationships:vec![%s],properties:vec![%s]};let mut work=100000;println!("{:?}",inherited_properties(&dict,%s,&mut work));'%(subjects,edges,props,quote(case['root'])))
lines.append('let dict=Dictionary{subjects:vec![],relationships:vec![],properties:vec![]};let mut work=0;assert_eq!(inherited_properties(&dict,"a",&mut work),Err(Incomplete::Budget));')
h=out/'iso-inheritance.rs';h.write_text('''use std::collections::HashSet;
#[derive(Clone,Copy,PartialEq,Eq)] enum SubjectKind{ProductClass}
struct Subject{id:String,kind:SubjectKind}
#[derive(Clone,Copy,PartialEq,Eq)] enum RelationshipKind{IsSubtypeOf}
struct Relationship{kind:RelationshipKind,source_id:String,target_id:String}
struct Property{id:String,applicable_subject_ids:Vec<String>}
struct Dictionary{subjects:Vec<Subject>,relationships:Vec<Relationship>,properties:Vec<Property>}
'''+code+'\nfn main(){'+''.join(lines)+'}\n')
subprocess.run(['/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc','--edition=2021',str(h),'-o',str(out/'iso-inheritance')],check=True)
actual=subprocess.check_output([str(out/'iso-inheritance')],text=True).splitlines();db=sqlite3.connect(':memory:')
for case,result in zip(cases,actual):
 db.executescript('drop table if exists subjects;drop table if exists edges;drop table if exists props;create table subjects(id text);create table edges(child text,parent text);create table props(id text,subject text);')
 db.executemany('insert into subjects values(?)',[(x,) for x in case['subjects']]);db.executemany('insert into edges values(?,?)',case['edges']);db.executemany('insert into props values(?,?)',case['properties'])
 rows=db.execute('''with recursive walk(id,path,cycle) as (select ?,'|'||?||'|',0 union all select e.parent,w.path||e.parent||'|',instr(w.path,'|'||e.parent||'|')>0 from walk w join edges e on e.child=w.id where not w.cycle) select id,cycle from walk''',(case['root'],case['root'])).fetchall()
 invalid=any(c or db.execute('select count(*) from subjects where id=?',(id,)).fetchone()[0]!=1 or db.execute('select count(*) from edges where child=?',(id,)).fetchone()[0]>1 for id,c in rows)
 expected=None if invalid else sorted({id for id,subject in case['properties'] if subject in {x for x,c in rows if x!=case['root']}})
 parsed=None if result.startswith('Err(') else json.loads(result[3:-1])
 assert parsed==expected==case['inherited'],(case['id'],parsed,expected,case['inherited'])
assert len(actual)==len(cases)
print(f'{len(cases)} Rust subtype inheritance cases agree with SQLite recursive queries; work exhaustion is unverified')
