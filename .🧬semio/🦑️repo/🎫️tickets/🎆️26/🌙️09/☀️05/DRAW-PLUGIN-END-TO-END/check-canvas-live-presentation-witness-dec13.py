"""🔍 Check the actual presentation predicate and callback guard against SQLite cases."""
import csv
import os
from pathlib import Path
import shutil
import sqlite3
import subprocess
import sys
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
baseline = "--baseline" in sys.argv
name = "wgpu-mounted-canvas-routed-retirement-and-input-seal-current-dec13" if baseline else "wgpu-mounted-canvas-live-presentation-witness-dec13"
with ZipFile(generated / (name + ".zip")) as source:
    names = source.namelist()
    def read(suffix):
        path, = (path for path in names if path.endswith(suffix))
        return source.read(path).decode()
    code = read("🏁️ui-state-and-presented-input/🦀️.rs")
    start = code.index("    pub fn presented_input_candidate_matches(")
    matching = code[start:code.index("    pub fn candidate_is_sealed_for(",start)]
    start = code.index("    pub fn acknowledge_presented_input_after_checked<C, E>(")
    guard_end = code.index("        present(context)?;",start) + len("        present(context)?;")
    acknowledgement = code[start:guard_end]
    take, = [line for line in code.splitlines() if "let visibility = self.sealed_visibility_candidate.take()" in line]
    if not baseline:
        shell = read("🍱️view-chrome/🖱️pointer-input/🦀️.rs")
        seal = shell[shell.index("    pub fn seal_presented_input_candidate("):]
        assert seal.index("if self.input.presented_input_candidate.is_some()") < seal.index("self.input.next_presented_input_epoch =")
    else:
        assert ".is_none_or(" in matching

with (ticket / "canvas-live-presentation-witness-dec13.csv").open() as file:
    rows = list(csv.DictReader(file))
db = sqlite3.connect(":memory:")
query = """
select :seal<>0 and :witness=:seal and :w0=:r0 and :w1=:r1
and not :source_busy and (not :s0 or :valid0) and (not :s1 or :valid1)
"""
cases = []
for r in rows:
    case = r.pop("case")
    values = {field:int(value) for field,value in r.items()}
    assert db.execute(query,values).fetchone()[0] == values["accepted"],case
    witness, seal, w0,w1,r0,r1,s0,s1,valid0,valid1,busy,accepted=values.values()
    args = ",".join(str(value) for value in (witness,seal,w0,w1,r0,r1,s0,s1,valid0,valid1,busy))
    expected = str(bool(accepted)).lower()
    cases.append(f'assert_eq!(observe([{args}]),{expected},"{case}");')

rust = """
#[derive(Clone,Copy,PartialEq,Eq)]
struct Token {index:usize,generation:u64}
#[derive(Clone,Copy)]
struct Window { sealed_input_candidate:Option<u64>,valid:bool,presented_source:Option<()> }
impl Window {fn input_candidate_matches(&self,witness:u64)->bool{self.sealed_input_candidate==Some(witness)&&self.valid}}
struct Registry([Option<(Token,Window)>;2]);
impl Registry {
    fn token_at(&self,index:usize)->Option<Token>{self.0[index].as_ref().map(|(token,_)|*token)}
    fn get_token(&self,token:Token)->Option<&Window>{
        self.0[token.index].as_ref().and_then(|(current,window)|(*current==token).then_some(window))
    }
    fn values(&self)->impl Iterator<Item=&Window>{self.0.iter().flatten().map(|(_,window)|window)}
}
struct Visibility {witness:u64,surfaces:[Option<(Token,bool)>;2]}
struct Ui {windows:Registry,sealed_visibility_candidate:Option<Visibility>}
impl Ui {
""" + matching + acknowledgement + "\n" + take + """
        let _ = visibility;
        Ok(true)
    }
}
fn observe([witness,seal,w0,w1,r0,r1,s0,s1,valid0,valid1,busy]:[u64;11])->bool{
    let captured=|index,generation| (generation!=0).then_some((Token{index,generation},true));
    let live=|index,generation,sealed,valid| (generation!=0).then_some((Token{index,generation},Window{
        sealed_input_candidate:(sealed!=0).then_some(witness),valid:valid!=0,presented_source:(busy!=0).then_some(())
    }));
    let mut ui=Ui{
        windows:Registry([live(0,r0,s0,valid0),live(1,r1,s1,valid1)]),
        sealed_visibility_candidate:(seal!=0).then_some(Visibility{witness:seal,surfaces:[captured(0,w0),captured(1,w1)]}),
    };
    let mut calls=0;
    let accepted=ui.acknowledge_presented_input_after_checked(witness,&mut calls,|_,_|true,
      |calls|{*calls+=1;Ok::<(),()>(())}).unwrap();
    assert_eq!(calls,usize::from(accepted));
    if accepted{
        assert!(!ui.acknowledge_presented_input_after_checked(witness,&mut calls,|_,_|true,
          |calls|{*calls+=1;Ok::<(),()>(())}).unwrap());
        assert_eq!(calls,1);
    }
    accepted
}
fn main(){
""" + "\n".join(cases)+"\n}"
rustc = shutil.which("rustc") or str(Path.home() / ".cargo/bin/rustc")
suffix = ("-baseline" if baseline else "") + (".exe" if os.name == "nt" else "")
binary = generated / ("canvas-live-presentation-witness-check" + suffix)
try:
    subprocess.run([rustc,"--edition=2021","-o",str(binary),"-"],input=rust,text=True,check=True)
    subprocess.run([str(binary)],check=True)
finally:
    binary.unlink(missing_ok=True)

rust_sources = [path for path in names if path.endswith(".rs")]
with ZipFile(generated / (name+".zip")) as source:
    for path in rust_sources:
        result = subprocess.run([rustc,"--edition=2021","--crate-type=lib","-Zunpretty=ast-tree","-"],
                                input=source.read(path),stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,
                                env={**os.environ,"RUSTC_BOOTSTRAP":"1"})
        assert result.returncode == 0,(path,result.stderr.decode())
print(f"{len(rows)} Rust/SQLite vectors matched, {len(rust_sources)} Rust sources parsed")
