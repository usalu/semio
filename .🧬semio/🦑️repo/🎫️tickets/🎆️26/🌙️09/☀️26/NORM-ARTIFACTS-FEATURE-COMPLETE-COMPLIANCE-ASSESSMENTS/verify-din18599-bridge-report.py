from pathlib import Path
import json,subprocess
root=next(p.parent for p in Path(__file__).resolve().parents if p.name=='.🧬semio')
base=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks'
def function(path,name):
 s=(base/path).read_text(); start=s.index('fn '+name+'('); start=s.rfind('\n',0,start)+1; body=s.index('{',start); depth=1;i=body+1
 while depth:
  if s[i]=='{':depth+=1
  elif s[i]=='}':depth-=1
  i+=1
 return s[start:i].replace('pub(super) fn', 'fn')
model='🧮️balance-model/🦀️.rs';report='🩺️document-evaluation/🦀️.rs'
parts=[function(model,x) for x in ('heat_transferring_envelope_area','documented_bridge_surcharge','effective_thermal_bridge_surcharge')]+[function(report,'check_thermal_bridge_correction')]
kernel=base/'🧮️balance-model/🌉️thermal-bridge-correction.rs';out=Path(__file__).parent/'🗑️generated';out.mkdir(exist_ok=True)
harness=out/'bridge-report.rs'
harness.write_text('''#![allow(dead_code)]
extern crate self as semio_s_artifact_norm_din18599_model;
#[path = %s] mod kernel; use kernel::*;
#[derive(Clone,Copy,PartialEq)] enum Adjacency {Outdoor,Heated}
struct EnvelopeElement {adjacency:Adjacency,area_m2:f64}
#[derive(Debug)] enum ThermalBridgeCategory {A,B}
struct EvidenceRow {id:String,source:String,length_m:f64,actual_psi_w_mk:f64,reference_psi_w_mk:Option<f64>}
struct Evidence {category:ThermalBridgeCategory,coverage_confirmed:bool,bridges:Vec<EvidenceRow>}
struct Din18599Snapshot {thermal_bridge_correction:Option<Evidence>,delta_u_wb_w_m2k:f64,elements:Vec<EnvelopeElement>}
#[derive(Clone,Copy,Debug,PartialEq)] enum CheckStatus {Info,UnverifiedBasis}
#[derive(Clone,Copy)] struct AnnexChoice;
struct CheckResult {status:CheckStatus,value:f64}
struct CheckReport {checks:Vec<CheckResult>}
struct ClauseId; struct SubjectRef;
impl ClauseId {fn new(_: &str,_:&str,_:&str)->Self{Self}}
impl SubjectRef {fn new(_: &str,_:&str,_:(String,String))->Self{Self}}
fn copy(a:impl AsRef<str>,b:impl AsRef<str>)->(String,String){(a.as_ref().into(),b.as_ref().into())}
fn heat_transfer(v:f64)->f64{v}
impl CheckResult {
 fn assess(_: &str,_:&str,_:ClauseId,_:SubjectRef,_:(String,String))->Self{Self{status:CheckStatus::Info,value:0.0}}
 fn annex(self,_:AnnexChoice)->Self{self}
 fn informative(mut self,v:f64)->Self{self.value=v;self.status=CheckStatus::Info;self}
 fn status(mut self,s:CheckStatus)->Self{self.status=s;self}
 fn explanation(self,_:(String,String))->Self{self}
 fn build(self)->Self{self}
}
impl CheckReport {fn push(&mut self,c:CheckResult){self.checks.push(c)}}
%s
fn main(){
 let mut doc=Din18599Snapshot {delta_u_wb_w_m2k:0.1,elements:vec![EnvelopeElement{adjacency:Adjacency::Outdoor,area_m2:512.0}],thermal_bridge_correction:Some(Evidence{category:ThermalBridgeCategory::B,coverage_confirmed:true,bridges:vec![EvidenceRow{id:"reveal".into(),source:"Bavaria guide".into(),length_m:48.3,actual_psi_w_mk:0.18,reference_psi_w_mk:Some(0.07)},EvidenceRow{id:"sill".into(),source:"Bavaria guide".into(),length_m:15.2,actual_psi_w_mk:0.25,reference_psi_w_mk:Some(0.1)}]})};
 let mut report=CheckReport{checks:vec![]};check_thermal_bridge_correction(&doc,&mut report,AnnexChoice);
 assert_eq!(report.checks[0].status,CheckStatus::Info);assert!((report.checks[0].value-0.044830078125).abs()<1e-12);assert_eq!(doc.delta_u_wb_w_m2k,0.1);assert!((effective_thermal_bridge_surcharge(&doc)-0.044830078125).abs()<1e-12);
 doc.thermal_bridge_correction.as_mut().unwrap().coverage_confirmed=false;
 let mut report=CheckReport{checks:vec![]};check_thermal_bridge_correction(&doc,&mut report,AnnexChoice);assert_eq!(report.checks[0].status,CheckStatus::UnverifiedBasis);assert_eq!(effective_thermal_bridge_surcharge(&doc),0.1);
 println!("production Rust report and balance: valid value and incomplete fallback passed");
}
''' % (json.dumps(str(kernel),ensure_ascii=False),'\n'.join(parts)))
subprocess.run(['/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc','--edition=2021',str(harness),'-o',str(out/'bridge-report')],check=True)
subprocess.run([str(out/'bridge-report')],check=True)
