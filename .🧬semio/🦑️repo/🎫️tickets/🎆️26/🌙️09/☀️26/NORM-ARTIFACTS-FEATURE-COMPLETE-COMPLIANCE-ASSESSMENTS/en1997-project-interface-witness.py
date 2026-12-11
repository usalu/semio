from pathlib import Path
import json, sqlite3, subprocess, tempfile

base=Path.cwd()/"✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any"
source=(base/"🧬️schema/💡️inferences/⚖️checks/🏗️project-checks/🦀️.rs").read_text()
fixture=json.loads((base/"🧪️tests/🧫️fixtures/📇️catalogue/sliding-project-interface.json").read_text())
start=source.index("        let interface_angle = footing.base_interface_friction_deg")
end=source.index("        let r_h =",start)
basis=source[start:end]
start=source.index("        if !use_undrained {",end)
end=source.index("        if (use_undrained",start)
status=source[start:end]
helper=(base/"🧬️schema/💡️inferences/⚖️checks/📐️geotechnical-parts/🦀️.rs").read_text()
start=helper.index("pub fn sliding_resistance_with_params(");opening=helper.index("{",start);level=1;end=opening+1
while level:
 level+=(helper[end]=="{")-(helper[end]=="}");end+=1
function=helper[start:end]
rust='''#![allow(private_interfaces)]
struct Footing { base_interface_friction_deg:Option<f64>,base_interface_reference:Option<String>,embedment:f64 }
struct AnnexParams {gamma_phi:f64,gamma_r_e:f64,gamma_r_h:f64,gamma_c:f64}
fn passive_earth_force_n(_:f64,_:f64,_:f64,_:f64,_:f64)->f64{0.0}
FUNCTION
struct Check{status:&'static str,text:String}
enum CheckStatus{UnverifiedBasis}
fn loc(en:&str,_:&str)->String{en.into()}
impl Check{fn status(mut self,_:CheckStatus)->Self{self.status="unverifiedBasis";self}fn explanation(mut self,text:String)->Self{self.text=text;self}}
fn main(){
 for (reference,embedment,angle) in [(None,0.0,20.0),(Some("  "),0.0,20.0),(Some("ground report 7"),0.0,20.0),(Some("ground report 7"),1.0,20.0),(Some("ground report 7"),0.0,20.0),(Some("ground report 7"),0.0,90.0),(Some("ground report 7"),0.0,0.0),(Some("ground report 7"),0.0,-1.0)] {
 let footing=Footing{base_interface_friction_deg:if angle < 0.0 {None} else {Some(angle)},base_interface_reference:reference.map(str::to_owned),embedment};
 let phi_use=30.0; BASIS
 let p=AnnexParams{gamma_phi:1.0,gamma_r_e:1.0,gamma_r_h:1.0,gamma_c:1.0};
 let r_h=sliding_resistance_with_params(sliding_phi,0.0,400000.0,4.0,&p,0.0,0.0,18000.0,false);let h_d=300000.0;let use_undrained=false;let mut sliding=Check{status:"numeric",text:String::new()};
 STATUS
 println!("{}|{:.12}",sliding.status,r_h);
 }
}
'''.replace("FUNCTION",function).replace("BASIS",basis).replace("STATUS",status)
generated=Path(__file__).parent/"🗑️generated";generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as d:
 file,exe=Path(d)/"project.rs",Path(d)/"project";file.write_text(rust)
 subprocess.run(["rustc","--edition=2021","--crate-name","interface_project",str(file),"-o",str(exe)],check=True)
 lines=subprocess.check_output([str(exe)],text=True).splitlines()
 expected=sqlite3.connect(":memory:").execute("select ?*tan(?*pi()/180)",(fixture["verticalPermanentN"],fixture["angleDeg"])).fetchone()[0]
 for row,line in zip(fixture["cases"],lines):
  status,value=line.split("|");assert status == ("numeric" if row["status"] in ("fail", "pass") else row["status"]),(row,line)
  target=0 if row.get("angleDeg") == 0 else expected if row.get("angleDeg",20) != 90 and not row.get("angleMissing") else sqlite3.connect(":memory:").execute("select 400000/sqrt(3)").fetchone()[0]
  assert abs(float(value)-target)<1e-6
 assert abs(expected-fixture["expectedResistanceN"])<1e-6
 print(f"production basis/status and resistance agree with SQLite {expected:.6f} N for eight evidence cases")
if not any(generated.iterdir()): generated.rmdir()
