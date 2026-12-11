import pathlib, subprocess, sys
root=next(p.parent for p in pathlib.Path(__file__).resolve().parents if p.name=='.🧬semio')
source=next(root.glob('✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/**/✏️editor/air-treatment-draft.rs'))
s=source.read_text(); body=s[s.index('pub(crate) const DRAFT_PATH'):s.index('pub(crate) fn render')]
out=pathlib.Path(__file__).parent/'🗑️generated';out.mkdir(exist_ok=True);rust=out/'din18599-air-editor.rs';binary=out/'din18599-air-editor.exe'
shim=r'''
#[derive(Clone,Copy,PartialEq)] enum Locale {En,De}
struct AirTreatmentEvidence{period:String,process:String,indicator_kwh_per_m3_h:f64,airflow_m3_h:f64,indicator_reference:String,airflow_reference:String,scope:String}
mod semio_framework_pack_json {
 use super::*; pub enum JsonMemberPolicy{Reject} pub trait Encode{fn encode(&self)->String;}
 impl Encode for String {fn encode(&self)->String{format!("\"{}\"",self)}}
 impl Encode for AirTreatmentEvidence{fn encode(&self)->String{format!("{}|{}|{}|{}|{}|{}|{}",self.period,self.process,self.indicator_kwh_per_m3_h,self.airflow_m3_h,self.indicator_reference,self.airflow_reference,self.scope)}}
 pub fn to_json_string<T:Encode>(value:&T)->String{value.encode()}
 pub fn from_json_str<T:From<String>>(input:&str,_:JsonMemberPolicy)->Result<T,()>{input.strip_prefix('"').and_then(|v|v.strip_suffix('"')).map(|v|T::from(v.into())).ok_or(())}
}
'''
main=r'''
fn main(){
 let e=AirTreatmentEvidence{period:"07".into(),process:"cooling".into(),indicator_kwh_per_m3_h:0.15,airflow_m3_h:500.0,indicator_reference:"indicator".into(),airflow_reference:"airflow".into(),scope:"nonResidentialMechanicalOutsideAir".into()};
 for locale in [Locale::En,Locale::De] {let d=draft(Some(&e),locale); assert_eq!(parse(&d).unwrap(),"07|cooling|0.15|500|indicator|airflow|nonResidentialMechanicalOutsideAir"); assert!(parse(&d.replace(if locale==Locale::De {"ja"} else {"yes"},"no")).is_none());}
 assert_eq!(parse("remove").as_deref(),Some("null"));assert_eq!(parse("entfernen").as_deref(),Some("null"));assert!(parse(&draft(None,Locale::En)).is_none());println!("Production localized editor draft handles save, missing scope and clear.");}
'''
rust.write_text(shim+body+main)
compiler=sys.argv[1:] or ['repo','tools','exec','--light','rustc','--'];subprocess.run(compiler+['--edition','2021',str(rust),'-o',str(binary)],cwd=root,check=True);subprocess.run([str(binary)],cwd=root,check=True)
