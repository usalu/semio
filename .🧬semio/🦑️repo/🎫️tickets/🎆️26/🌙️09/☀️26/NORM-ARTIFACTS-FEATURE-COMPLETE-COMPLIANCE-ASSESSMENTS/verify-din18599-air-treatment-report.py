import json,pathlib,subprocess,sys
root=next(p.parent for p in pathlib.Path(__file__).resolve().parents if p.name=='.🧬semio')
source=next(root.glob('✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/**/🩺️document-evaluation/🦀️.rs'))
kernel=source.parent.parent/'🧮️balance-model/🌬️air-treatment-evidence.rs'
s=source.read_text();start=s.index('fn check_air_treatment_evidence(');end=s.index('\n/// ☀️',start);body=s[start:end]
out=pathlib.Path(__file__).parent/'🗑️generated';out.mkdir(exist_ok=True);rust=out/'din18599-air-report.rs';binary=out/'din18599-air-report.exe'
shim=r'''
#[derive(Clone,Copy,PartialEq)] enum BuildingCategory{Residential,NonResidential}
struct AirTreatmentEvidence{period:String,process:String,indicator_kwh_per_m3_h:f64,airflow_m3_h:f64,indicator_reference:String,airflow_reference:String,scope:String}
struct Din18599Snapshot{building_category:BuildingCategory,air_treatment_evidence:Option<AirTreatmentEvidence>}
#[derive(Clone,Copy,Debug,PartialEq)] enum CheckStatus{Info,UnverifiedBasis}
#[derive(Clone,Copy)] struct AnnexChoice;
struct CheckResult{status:CheckStatus,explanation:String} struct CheckReport{checks:Vec<CheckResult>}
struct ClauseId;struct SubjectRef;
impl ClauseId{fn new(_:&str,_:&str,_:&str)->Self{Self}}
impl SubjectRef{fn new(_:&str,_:&str,_:(String,String))->Self{Self}}
fn copy(a:impl AsRef<str>,b:impl AsRef<str>)->(String,String){(a.as_ref().into(),b.as_ref().into())}
impl CheckResult{fn assess(_:&str,_:&str,_:ClauseId,_:SubjectRef,_:(String,String))->Self{Self{status:CheckStatus::UnverifiedBasis,explanation:String::new()}} fn annex(self,_:AnnexChoice)->Self{self}fn status(mut self,s:CheckStatus)->Self{self.status=s;self}fn explanation(mut self,s:(String,String))->Self{self.explanation=s.0;self}fn build(self)->Self{self}}
impl CheckReport{fn push(&mut self,c:CheckResult){self.checks.push(c)}}
'''
main=r'''
fn main(){let mut d=Din18599Snapshot{building_category:BuildingCategory::NonResidential,air_treatment_evidence:None};let mut r=CheckReport{checks:vec![]};check_air_treatment_evidence(&d,&mut r,AnnexChoice);assert_eq!(r.checks[0].status,CheckStatus::UnverifiedBasis);
d.air_treatment_evidence=Some(AirTreatmentEvidence{period:"07".into(),process:"cooling".into(),indicator_kwh_per_m3_h:0.15,airflow_m3_h:500.,indicator_reference:"indicator".into(),airflow_reference:"flow".into(),scope:"nonResidentialMechanicalOutsideAir".into()});r.checks.clear();check_air_treatment_evidence(&d,&mut r,AnnexChoice);assert_eq!(r.checks[0].status,CheckStatus::Info);assert!(r.checks[0].explanation.contains("75.00 kWh"));d.building_category=BuildingCategory::Residential;r.checks.clear();check_air_treatment_evidence(&d,&mut r,AnnexChoice);assert_eq!(r.checks[0].status,CheckStatus::UnverifiedBasis);println!("Production report handles absent, documented and out-of-scope evidence.");}
'''
rust.write_text('#[path = '+json.dumps(str(kernel),ensure_ascii=False)+'] mod kernel; use kernel::*;\n'+shim+body+main)
compiler=sys.argv[1:] or ['repo','tools','exec','--light','rustc','--'];subprocess.run(compiler+['--edition','2021',str(rust),'-o',str(binary)],cwd=root,check=True);subprocess.run([str(binary)],cwd=root,check=True)
