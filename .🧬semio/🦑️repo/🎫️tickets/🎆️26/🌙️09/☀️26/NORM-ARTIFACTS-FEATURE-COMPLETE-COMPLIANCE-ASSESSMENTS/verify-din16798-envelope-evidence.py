import csv, pathlib, sqlite3, subprocess, sys

ticket = pathlib.Path(__file__).resolve().parent
root = next(p.parent for p in ticket.parents if p.name == '.🧬semio')
source = next(root.glob('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/**/🌀️vent-and-envelope-evaluation/🦀️.rs'))
p = source.read_text()
start = p.index('    let mut out = Vec::new();', p.index('pub(super) fn evaluate_envelope'))
end = p.index('    let usage =', start)
fixture = source.parent / 'envelope-evidence.tsv'
with fixture.open() as f:
    rows = list(csv.DictReader(f, delimiter='\t'))
db = sqlite3.connect(':memory:')
db.execute('create table cases(id text, n50 real, volume real, area real, expected text)')
db.executemany('insert into cases values (?,?,?,?,?)', [(r['id'], float(r['n50']), float(r['volume_m3']), float(r['cellar_area_m2']), r['status']) for r in rows])
assert db.execute("select count(*) from cases where expected != 'unverified'").fetchone()[0] == 0
out = ticket / '🗑️generated'; out.mkdir(exist_ok=True)
rust = out / 'din16798-envelope-report.rs'; binary = out / 'din16798-envelope-report.exe'
rust.write_text(r'''
#[derive(Clone,Copy,Debug,PartialEq)] enum CheckStatus { Pass, UnverifiedBasis }
struct ClauseId; impl ClauseId { fn new(_: &str,_: &str,_: &str)->Self { Self } }
struct SubjectRef; impl SubjectRef { fn new(_: &str,_: &str,_: ())->Self { Self } }
fn loc(_: &str,_: &str) {}
struct CheckResult { id:String,status:CheckStatus }
struct Builder { id:String,status:CheckStatus }
impl CheckResult { fn assess(id:&str,_:&str,_:ClauseId,_:SubjectRef,_:())->Builder { Builder {id:id.into(),status:CheckStatus::Pass} } }
impl Builder { fn annex(self,_:())->Self{self} fn status(mut self,s:CheckStatus)->Self{self.status=s;self} fn explanation(self,_:())->Self{self} fn build(self)->CheckResult{CheckResult{id:self.id,status:self.status}} }
struct Document { annex:() }
fn evaluate(doc:&Document)->Vec<CheckResult> {
'''+p[start:end]+r'''
out }
fn main(){let result=evaluate(&Document{annex:()});assert_eq!(result.len(),3);for (r,id) in result.iter().zip(["din16798-7.n50","din16798-7.infiltration","din16798-7.cellar"]){assert_eq!(r.id,id);assert_eq!(r.status,CheckStatus::UnverifiedBasis);}println!("Production envelope report marks all three evidence gaps unverified.");}
''')
compiler=sys.argv[1:] or ['repo','tools','exec','--light','rustc','--']
subprocess.run(compiler+['--edition','2021',str(rust),'-o',str(binary)],cwd=root,check=True)
subprocess.run([str(binary)],cwd=root,check=True)
print(f'Independent SQLite checked {len(rows)} neutral cases and their expected evidence status.')
