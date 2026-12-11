from pathlib import Path
import json, sqlite3, subprocess
root = next(p.parent for p in Path(__file__).resolve().parents if p.name == '.🧬semio')
base = root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/📚️part4/🧩️part-links'
source = (base/'🦀️.rs').read_text()
block = (base.parent/'🧱️block-links/🦀️.rs').read_text()
code = block[block.index('#[derive(Clone, Copy, Debug, PartialEq, Eq)]'):block.index('fn block_link')] + source[source.index('fn part_link'):source.index('pub(super) fn check_part_links')]
code = code.replace('pub(super) ', '')
cases = json.loads((base/'cases.json').read_text())
out = Path(__file__).parent/'🗑️generated'; out.mkdir(exist_ok=True)
q = lambda x: json.dumps(x, ensure_ascii=False)
body = []
for case in cases:
    rows = ','.join('Subject{id:%s.into(),kind:SubjectKind::%s}' % (q(id), kind) for id,kind in case['subjects'])
    body.append('let d=Dictionary{subjects:vec![%s]};let r=Relationship{source_id:%s.into(),target_id:%s.into()};let mut n=100000;println!("{:?}",part_link(&d,&r,&mut n));' % (rows,q(case['source']),q(case['target'])))
body.append('let d=Dictionary{subjects:vec![Subject{id:"a".into(),kind:SubjectKind::ProductClass}]};let r=Relationship{source_id:"a".into(),target_id:"a".into()};let mut n=0;assert_eq!(part_link(&d,&r,&mut n),Verdict::Unknown);')
src = out/'iso-part-link.rs'
src.write_text('''#[derive(Clone,Copy,Debug)] enum SubjectKind { ProductClass, CatalogueMetadata, PropertyBlock, Port, Inlet, Outlet, InOutlet, ProductGroup }
struct Subject { id:String, kind:SubjectKind } struct Dictionary { subjects:Vec<Subject> } struct Relationship { source_id:String, target_id:String }
'''+code+'\nfn main(){'+''.join(body)+'}')
subprocess.run(['/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc','--edition=2021','-A','dead_code',str(src),'-o',str(out/'iso-part-link')],check=True)
actual = subprocess.check_output([str(out/'iso-part-link')],text=True).splitlines()
db = sqlite3.connect(':memory:')
db.executescript('create table subjects(id text, kind text); create table kinds(kind text, can_source integer, can_target integer);')
db.executemany('insert into kinds values(?,?,?)', [(x,1,1) for x in ('ProductClass','CatalogueMetadata','PropertyBlock')])
for case, result in zip(cases,actual):
    db.execute('delete from subjects'); db.executemany('insert into subjects values(?,?)',case['subjects'])
    row = db.execute('''with s as (select count(*) n, min(kind) k from subjects where id=?), t as (select count(*) n, min(kind) k from subjects where id=?) select case when s.n != 1 or t.n != 1 then 'Unknown' when sk.kind is not null and tk.kind is not null and sk.kind<>tk.kind then 'Invalid' when sk.kind is not null and sk.kind=tk.kind then 'Valid' else 'Unknown' end from s cross join t left join kinds sk on sk.kind=s.k left join kinds tk on tk.kind=t.k''',(case['source'],case['target'])).fetchone()[0]
    assert result == row == case['expected'], (case['id'],result,row,case['expected'])
assert len(actual)==len(cases)
print(f'{len(cases)} Rust part-link cases agree with independent SQLite; exhausted work is unverified')
