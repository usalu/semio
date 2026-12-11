import json,pathlib,subprocess,sys
root=next(p.parent for p in pathlib.Path(__file__).resolve().parents if p.name=='.🧬semio')
r=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📐️formulas/📇️catalogue';p=r/'🧮️evaluators/🦀️.rs';s=p.read_text();body=s[s.index('pub fn silo_anchor_connections('):];kernel=p.parent/'silo-anchor-connection.rs';fixture=r/'🧪️tests/🔬️unit/silo-anchor-connection.tsv';out=pathlib.Path(__file__).parent/'🗑️generated';out.mkdir(exist_ok=True);rust=out/'en1998-anchor-eval.rs';binary=out/'en1998-anchor-eval.exe'
shim=r'''
use std::collections::HashMap;
#[derive(Clone,Copy,Debug,PartialEq)]enum CheckStatus{UnverifiedBasis}
enum QuantityKind{Force,Dimensionless}
struct Row{demand:f64,capacity:f64,status:Option<CheckStatus>}
impl Row{fn new(_:&str,_:&str,_:&str,_:QuantityKind,d:f64,c:f64,_:String)->Self{Self{demand:d,capacity:c,status:None}}fn status(mut self,s:CheckStatus)->Self{self.status=Some(s);self}}
type Outcome=Result<Vec<Row>,String>;
struct Inputs<'a>(HashMap<&'a str,&'a str>);
impl<'a> Inputs<'a>{fn t(&self,k:&str)->Result<&str,String>{self.0.get(k).copied().ok_or("missing".into())}fn n(&self,k:&str)->Result<f64,String>{self.t(k)?.parse().map_err(|_|"invalid".into())}}
'''
main=r'''
fn main(){let input=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();for line in input.lines().skip(1){let f:Vec<_>=line.split('\t').collect();let source=if f[2]=="-"{""}else{f[2]};let q=Inputs([("silo_anchor_basis",f[1]),("silo_anchor_source",source),("silo_anchor_resistance",f[3]),("silo_anchor_structure",f[4]),("silo_anchor_foundation",f[5])].into_iter().collect());let rows=silo_anchor_connections(&q).unwrap();for i in 0..2{let status=if rows[i].status.is_some(){"unverified"}else if rows[i].demand<=rows[i].capacity{"pass"}else{"fail"};assert_eq!(status,f[6+i],"{}",f[0]);}assert_eq!(rows[2].status,Some(CheckStatus::UnverifiedBasis));}println!("Production silo anchor evaluator matches neutral vectors and leaves ductility unverified.");}
'''
rust.write_text('#[path = '+json.dumps(str(kernel),ensure_ascii=False)+'] mod silo_anchor_connection;\n'+shim+body+main);compiler=sys.argv[1:] or ['repo','tools','exec','--light','rustc','--'];subprocess.run(compiler+['--edition','2021',str(rust),'-o',str(binary)],cwd=root,check=True);subprocess.run([str(binary),str(fixture)],cwd=root,check=True)
