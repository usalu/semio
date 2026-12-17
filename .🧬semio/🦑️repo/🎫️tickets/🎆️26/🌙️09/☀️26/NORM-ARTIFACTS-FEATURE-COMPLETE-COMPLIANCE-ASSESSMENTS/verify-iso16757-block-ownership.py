from pathlib import Path
import json, sqlite3, subprocess

root = next(p.parent for p in Path(__file__).resolve().parents if p.name == '.🧬semio')
base = root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/📚️part4'
block = (base/'🧱️block-links/🦀️.rs').read_text()
part = (base/'🧩️part-links/🦀️.rs').read_text()
code = block[block.index('#[derive(Clone, Copy, Debug, PartialEq, Eq)]'):block.index('pub(super) fn check_block_links')]
code += part[part.index('pub(super) fn part_link'):part.index('pub(super) fn check_part_links')]
code = code.replace('pub(super) ', '').replace('super::part_links::part_link', 'part_link')
cases = json.loads((base/'🧱️block-links/ownership-cases.json').read_text())
out = Path(__file__).parent/'🗑️generated'; out.mkdir(exist_ok=True)
q = lambda x: json.dumps(x, ensure_ascii=False)
body = []
for case in cases:
    subjects = ','.join('Subject{id:%s.into(),kind:SubjectKind::%s}' % (q(i), k) for i,k in case['subjects'])
    edges = ','.join('Relationship{kind:RelationshipKind::%s,source_id:%s.into(),target_id:%s.into()}' % (k,q(s),q(t)) for k,s,t in case['edges'])
    body.append('''let d=Dictionary{subjects:vec![%s],relationships:vec![%s]};
    println!("{:?}",block_ownership(&d,%s,&mut 100000));
    let mut report=CheckReport::default();
    check_block_ownership(&Iso16757Snapshot{dictionary:d},&mut report);
    let mut rows=std::collections::BTreeSet::new();
    assert!(report.checks.iter().all(|row|rows.insert(&row.id)),"duplicate ownership report key: {}",%s);
    assert_eq!(report.checks.iter().find(|row|row.id==format!("iso16757.4.3.3.blockOwnership.{}",%s)).unwrap().status,CheckStatus::%s);
    ''' % (subjects,edges,q(case['target']),q(case['id']),q(case['target']),
           {'Valid':'Pass','Invalid':'Fail','Unknown':'UnverifiedBasis'}[case['expected']]))
body.append('let d=Dictionary{subjects:vec![],relationships:vec![]};assert_eq!(block_ownership(&d,"x",&mut 0),Verdict::Unknown);')
src = out/'iso-block-ownership.rs'
src.write_text('''#[derive(Clone,Copy,Debug)] enum SubjectKind { ProductClass, CatalogueMetadata, PropertyBlock, Port, Inlet, Outlet, InOutlet, ProductGroup }
#[derive(Clone,Copy,PartialEq)] enum RelationshipKind { HasBlock, HasPart, Other }
struct Subject { id:String, kind:SubjectKind } struct Dictionary { subjects:Vec<Subject>, relationships:Vec<Relationship> } struct Relationship { kind:RelationshipKind, source_id:String, target_id:String }
struct Iso16757Snapshot { dictionary:Dictionary }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] enum CheckStatus { Pass, Fail, UnverifiedBasis }
struct CheckResult { id:String, status:CheckStatus }
#[derive(Default)] struct CheckReport { checks:Vec<CheckResult> }
impl CheckReport { fn push(&mut self, row:CheckResult) { self.checks.push(row) } }
fn subject(_: &str,_:String,_:&str,_:&str) {}
fn copy(_: &str,_:&str) {}
fn q_dim(_: f64) {}
fn assess(id:String,_:&str,_:&str,_:(),_:(),_:(),status:CheckStatus,_:(),_:(),_:Vec<()>) -> CheckResult { CheckResult{id,status} }
'''+code+'\nfn main(){'+''.join(body)+'}')
subprocess.run(['repo','tools','exec','--light','rustup','--','run','nightly-2026-07-20','rustc','--edition=2021','-A','dead_code',str(src),'-o',str(out/'iso-block-ownership')],check=True)
actual = subprocess.check_output([str(out/'iso-block-ownership')],text=True).splitlines()
db = sqlite3.connect(':memory:')
db.executescript('create table subjects(id text, kind text); create table edges(kind text, source text, target text); create table known(kind text, class text);')
db.executemany('insert into known values(?,?)', [(x,'root') for x in ('ProductClass','CatalogueMetadata')] + [(x,'block') for x in ('PropertyBlock','Port','Inlet','Outlet','InOutlet')])
for case, result in zip(cases,actual):
    db.execute('delete from subjects'); db.execute('delete from edges')
    db.executemany('insert into subjects values(?,?)',case['subjects']); db.executemany('insert into edges values(?,?,?)',case['edges'])
    row = db.execute('''with target as (select count(*) n, min(kind) k from subjects where id=:id), candidates as (
      select e.kind, count(s.id) n, min(s.kind) sk from edges e left join subjects s on s.id=e.source
      where e.target=:id and e.kind in ('HasBlock','HasPart') group by e.rowid), judged as (
      select case when n != 1 or sk not in (select kind from known) then 'Unknown'
       when kind='HasBlock' and sk in (select kind from known where class='root') then 'Valid'
       when kind='HasPart' and sk='PropertyBlock' and (select k from target)='PropertyBlock' then 'Valid'
       when kind='HasPart' and (sk not in ('ProductClass','CatalogueMetadata','PropertyBlock') or (select k from target)!='PropertyBlock') then 'Unknown'
       else 'Invalid' end v from candidates)
      select case when target.n != 1 or target.k not in (select kind from known where class='block') then 'Unknown'
       when exists(select 1 from judged where v='Valid') then 'Valid'
       when exists(select 1 from judged where v='Unknown') then 'Unknown' else 'Invalid' end from target''',{'id':case['target']}).fetchone()[0]
    assert result == row == case['expected'], (case['id'],result,row,case['expected'])
assert len(actual)==len(cases)
print(f'{len(cases)} Rust ownership cases agree with independent SQLite; exhausted work is unverified')
