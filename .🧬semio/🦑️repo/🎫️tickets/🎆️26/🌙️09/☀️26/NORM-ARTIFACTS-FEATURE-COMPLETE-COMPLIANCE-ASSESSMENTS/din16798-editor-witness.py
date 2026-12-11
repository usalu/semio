import pathlib
import subprocess
import sys

ticket=pathlib.Path(__file__).resolve().parent
root=next(p.parent for p in ticket.parents if p.name=='.🧬semio')
p=next(root.glob('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/**/🧬️mutations/🧭️edit-rules/🦀️.rs'))
s=p.read_text(encoding='utf-8');start=s.index('        if let Some((row_path, field)) = path.split_once(".monthlyFanEvidence.")');end=s.index('\n    }\n    if let NormEdit::RemoveItem',start);body=s[start:end]
out=ticket/'🗑️generated';out.mkdir(exist_ok=True);source=out/'din16798-editor-witness.rs';binary=source.with_suffix('.exe')
source.write_text(r'''
extern crate self as semio_framework_value;
#[derive(Clone)] pub struct Number(f64);impl Number{fn as_f64(&self)->f64{self.0}}
#[derive(Clone)]pub enum DslValue{Null,Number(Number),String(String)}
enum NormEdit{SetField{path:String,value:DslValue}}
#[derive(Clone,Default)]struct MonthlyFanEvidence{scope:String,reference:String,year:u32,
'''+''.join('m%02d_hours:Option<f64>,'%i for i in range(1,13))+r'''
supply_power_kw:Option<f64>,extract_power_kw:Option<f64>,control_factor:Option<f64>}
#[derive(Clone,Default)]struct InspectionEvidence{original_documents:String,subsequent_alterations:String,original_documents_basis:String,subsequent_alterations_basis:String,design_documentation:String,system_characteristics:String,operations_and_maintenance:String,visual_survey:String,inspection_report:String,recommendations:String,supply_airflow_m3_h:Option<f64>,supply_airflow_reference:String,extract_airflow_m3_h:Option<f64>,extract_airflow_reference:String,building_use_periods:String,control_operating_periods:String,operating_period_comparison:String,fan_power_kw:Option<f64>,fan_power_reference:Option<String>,filter_findings:Option<String>}
#[derive(Clone)]struct Vent{id:String,monthly_fan_evidence:Option<MonthlyFanEvidence>,inspection_evidence:Option<InspectionEvidence>}
struct Din16798Snapshot{vent_systems:Vec<Vent>}
mod change_vent_monthly_fan_evidence {use super::*;pub struct ChangeVentMonthlyFanEvidence{pub vent_id:String,pub new_monthly_fan_evidence:MonthlyFanEvidence}}
mod change_vent_inspection_evidence {use super::*;pub struct ChangeVentInspectionEvidence{pub vent_id:String,pub new_inspection_evidence:InspectionEvidence}}
enum Din16798Mutation{ChangeVentMonthlyFanEvidence(change_vent_monthly_fan_evidence::ChangeVentMonthlyFanEvidence),ChangeVentInspectionEvidence(change_vent_inspection_evidence::ChangeVentInspectionEvidence)}
fn row_position(_: &str,_:&str,_:usize,ids:&[&str])->Result<Option<String>,String>{Ok(ids.first().map(|s|s.to_string()))}
fn resolve(document:&Din16798Snapshot,edit:&NormEdit)->Result<Vec<Din16798Mutation>,String>{let NormEdit::SetField{path,value}=edit;
'''+body+r'''
Ok(vec![])}
fn main(){let mut monthly=MonthlyFanEvidence::default();monthly.m03_hours=Some(42.0);monthly.m04_hours=Some(20.0);let mut inspection=InspectionEvidence::default();inspection.fan_power_reference=Some("meter".into());let doc=Din16798Snapshot{vent_systems:vec![Vent{id:"v".into(),monthly_fan_evidence:Some(monthly),inspection_evidence:Some(inspection)}]};
let edit=NormEdit::SetField{path:"ventSystems[id=v].monthlyFanEvidence.m04Hours".into(),value:DslValue::Number(Number(720.0))};let mut events=resolve(&doc,&edit).unwrap();let Din16798Mutation::ChangeVentMonthlyFanEvidence(event)=events.remove(0) else{panic!()};assert_eq!(event.new_monthly_fan_evidence.m03_hours,Some(42.0));assert_eq!(event.new_monthly_fan_evidence.m04_hours,Some(720.0));
let edit=NormEdit::SetField{path:"ventSystems[id=v].inspectionEvidence.fanPowerKw".into(),value:DslValue::Number(Number(1.25))};let mut events=resolve(&doc,&edit).unwrap();let Din16798Mutation::ChangeVentInspectionEvidence(event)=events.remove(0) else{panic!()};assert_eq!(event.new_inspection_evidence.fan_power_kw,Some(1.25));assert_eq!(event.new_inspection_evidence.fan_power_reference.as_deref(),Some("meter"));let edit=NormEdit::SetField{path:"ventSystems[id=v].inspectionEvidence.filterFindings".into(),value:DslValue::String("blocked supply filter".into())};let mut events=resolve(&doc,&edit).unwrap();let Din16798Mutation::ChangeVentInspectionEvidence(event)=events.remove(0) else{panic!()};assert_eq!(event.new_inspection_evidence.filter_findings.as_deref(),Some("blocked supply filter"));assert_eq!(event.new_inspection_evidence.fan_power_reference.as_deref(),Some("meter"));println!("Production editor dispatch preserves neighbouring monthly, fan and filter evidence.");}
''',encoding='utf-8')
compiler=sys.argv[1:] or ['repo','tools','exec','--light','rustc','--'];subprocess.run(compiler+['--edition','2021',str(source),'-o',str(binary)],check=True,cwd=root);subprocess.run([str(binary)],check=True,cwd=root)
