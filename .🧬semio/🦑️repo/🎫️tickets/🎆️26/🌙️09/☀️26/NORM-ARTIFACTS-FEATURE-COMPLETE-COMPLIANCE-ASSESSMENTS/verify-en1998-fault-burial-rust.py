"""🦀 Compile the actual fault-burial evaluator with minimal report stubs."""
from pathlib import Path
import shutil, subprocess
root=Path.cwd(); ticket=Path(__file__).parent
base=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any'
source=(base/'🧬️schema/📐️formulas/📇️catalogue/🧮️evaluators/🦀️.rs').read_text()
function=source.split('pub fn pipe_fault_burial',1)[1].split('/// 🌾️ Apply',1)[0]
fixture=base/'🧪️tests/🧫️fixtures/🛤️fault-burial.tsv'
pre='''use std::collections::HashMap;
#[derive(Clone,Copy)] enum CheckStatus { Info, Warning, UnverifiedBasis }
enum QuantityKind { Length, Dimensionless }
struct Row { key: &'static str, status: CheckStatus }
impl Row { fn new(key: &'static str, _: &str, _: &str, _: QuantityKind, _: f64, _: f64, _: String) -> Self { Self { key, status: CheckStatus::Info } } fn status(mut self, status: CheckStatus) -> Self { self.status=status; self } }
type Outcome=Result<Vec<Row>,()>;
struct Inputs<'a>(HashMap<&'a str,&'a str>);
impl<'a> Inputs<'a> { fn t(&self, key:&str)->Result<&str,()> { self.0.get(key).copied().ok_or(()) } fn n(&self,key:&str)->Result<f64,()> { self.t(key)?.parse().map_err(|_| ()) } }
fn pipe_basis(_: &str,_: &str)->Row { Row {key:"basis",status:CheckStatus::UnverifiedBasis} }
'''
post='''fn main() { let input=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap(); for line in input.lines().skip(1) { let f:Vec<_>=line.split('\\t').collect(); let q=Inputs([("pipe_burial_basis",f[1]),("pipe_burial_selected",f[2]),("pipe_burial_practical",f[3]),("pipe_burial_friction",f[4])].into_iter().collect()); let result=pipe_fault_burial(&q).unwrap(); let flags:String=result.iter().map(|r| match r.status {CheckStatus::Info=>'I',CheckStatus::Warning=>'W',CheckStatus::UnverifiedBasis=>'U'}).collect(); assert_eq!(flags,f[5],"{}",f[0]); } println!("Actual Rust evaluator matches all fault-burial vectors"); }'''
out=ticket/'🗑️generated'/'en1998-fault-burial'; out.mkdir(parents=True, exist_ok=True)
try:
    rust=out/'fault-burial.rs'; exe=out/'fault-burial'; rust.write_text(pre+'pub fn pipe_fault_burial'+function+post)
    subprocess.run(['rustc','--edition=2021',str(rust),'-o',str(exe)],check=True)
    subprocess.run([str(exe),str(fixture)],check=True)
finally:
    shutil.rmtree(out)
