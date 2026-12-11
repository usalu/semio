from pathlib import Path
import json, sqlite3, subprocess, tempfile

base=Path.cwd()/"✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any"
source=(base/"🧬️schema/💡️inferences/⚖️checks/🏗️project-checks/🦀️.rs").read_text()
fixture=json.loads((base/"🧪️tests/🧫️fixtures/📇️catalogue/sliding-embedded-basis.json").read_text())
start=source.index("        let r_h = if use_undrained {")
end=source.index("        let path_hv =",start)
branch=source[start:end]
start=source.index("        if footing.embedment > 0.0 {\n            let path_lc =",end)
end=source.index("        let u_sliding",start)
action=source[start:end]
helper=(base/"🧬️schema/💡️inferences/⚖️checks/📐️geotechnical-parts/🦀️.rs").read_text()
def extract(name):
 start=helper.index("pub fn "+name+"(");opening=helper.index("{",start);level=1;end=opening+1
 while level:
  level+=(helper[end]=="{")-(helper[end]=="}");end+=1
 return helper[start:end]
rust='''#![allow(private_interfaces,unused_variables)]
struct AnnexParams{gamma_phi:f64,gamma_r_e:f64,gamma_r_h:f64,gamma_cu:f64,gamma_c:f64}
mod part_1 {use super::AnnexParams;
 fn passive_earth_force_n(_:f64,_:f64,_:f64,_:f64,_:f64)->f64{0.0}
 DRAINED
 UNDRAINED
}
struct Load{id:String,vertical_permanent:f64}
struct Layer{cohesion_undrained:f64}
struct Footing{id:String,embedment:f64,length:f64}
struct Label{en:String,de:String}
struct ClauseId;impl ClauseId{fn new(_:&str,_:&str,_:&str)->Self{Self}}
#[derive(PartialEq)] enum CheckStatus{UnverifiedBasis}
struct CheckResult;
impl CheckResult{fn assess(_:String,_:&str,_:ClauseId,_:(),_:())->Self{Self}fn status(self,s:CheckStatus)->Self{assert!(s==CheckStatus::UnverifiedBasis);self}fn annex(self,_:())->Self{self}fn explanation(self,_:())->Self{self}fn build(self)->Self{self}}
fn subject_entity(_:&str,_:&str,_:&str,_:&str){}
fn loc(_:&str,_:&str){}
fn main(){
 for (embedment,use_undrained,gamma_phi,gamma_r_h,gamma_cu) in [(0.0,false,1.0,1.0,1.0),(1.0,false,1.0,1.0,1.0),(2.0,false,1.25,1.1,1.0),(1.0,true,1.0,1.1,1.4)]{
 let footing=Footing{id:"f".into(),embedment,length:1.0};let lc=Load{id:"lc".into(),vertical_permanent:400000.0};let layer=Layer{cohesion_undrained:50000.0};let p=AnnexParams{gamma_phi,gamma_r_e:1.0,gamma_r_h,gamma_cu,gamma_c:1.0};let a=4.0;let sliding_phi=30.0;
 BRANCH
 let mut report:Vec<CheckResult>=Vec::new();let path_hv=String::new();let label=Label{en:String::new(),de:String::new()};let part1="EN 1997-1";let annex=();
 ACTION
 println!("{:.12}|{}",r_h,report.len());
 }
}
'''.replace("UNDRAINED",extract("undrained_sliding_resistance_n")).replace("DRAINED",extract("sliding_resistance_with_params")).replace("BRANCH",branch).replace("ACTION",action)
generated=Path(__file__).parent/"🗑️generated";generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as d:
 file,exe=Path(d)/"embedded.rs",Path(d)/"embedded";file.write_text(rust)
 subprocess.run(["rustc","--edition=2021","--crate-name","embedded_sliding",str(file),"-o",str(exe)],check=True)
 lines=subprocess.check_output([str(exe)],text=True).splitlines()
 sql=sqlite3.connect(":memory:")
 expected=[sql.execute("select 400000/sqrt(3)").fetchone()[0],sql.execute("select 400000/sqrt(3)").fetchone()[0],sql.execute("select 400000/sqrt(3)/1.25/1.1").fetchone()[0],sql.execute("select 50000/1.4*4/1.1").fetchone()[0]]
 for line,value,count in zip(lines,expected,[0,1,1,1]):
  actual,rows=line.split("|");assert abs(float(actual)-value)<1e-6,(line,value);assert int(rows)==count
 assert abs(expected[0]-fixture["expectedBaseResistanceN"])<1e-6
 print("production embedded branch and active-action basis: 3 drained/1 undrained cases match SQLite and positive embedment is unverified")
if not any(generated.iterdir()):generated.rmdir()
