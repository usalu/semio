from pathlib import Path
import subprocess
ticket=Path(__file__).parent
p=ticket/'sheet-inert-scan-probe.py';s=p.read_text();scope={'__file__':str(p)};exec(s[:s.index('checks=[]')],scope)
base=scope['base'];source=(base/'✏️editor/🧮️reference-work/cache-mutation.rs').read_text()
def block(marker):
 start=source.index(marker);i=source.index('{',start)+1;depth=1
 while depth:
  if source[i]=='{':depth+=1
  if source[i]=='}':depth-=1
  i+=1
 return source[start:i]
method=block('    fn compare_step(');compare=block('fn compare_byte(')
pre=scope['preamble']+r'''
extern crate self as semio_s_artifact_stdio_xlsx_base_mutations;
pub mod standards{pub mod v_ecma_376{pub mod subsets{pub mod base{pub mod schema{pub mod mutations{pub mod cell_address{pub struct XlsxWorksheetAddress{pub namespace_uri:String,pub part_path:String}}}}}}}}
use standards::v_ecma_376::subsets::base::schema::mutations::cell_address::XlsxWorksheetAddress;
#[derive(Debug)]struct ValueError;impl ValueError{fn invariant(_:&str)->Self{Self}}
enum XlsxCellValue{Number(f64),Boolean(bool),Error(String)}
enum NumericScalarFailure{Unsupported,Unresolved,Excel(&'static str)}
enum NumericValue{Number(f64),Boolean(bool),Empty}
enum NumericEvaluationStatus{Value(NumericValue),Failure(NumericScalarFailure)}
struct Address{namespace_uri:String,part_path:String,local_name:String,node_path:Vec<usize>,revision:String}
struct CacheMutationBuilder{address:Option<Address>,cache:Option<Option<Vec<XlsxCellValue>>>,name:WorksheetQualifiedNameCursor,namespace:WorksheetNamespaceCursor,phase:u8,offset:usize}
'''
test=r'''
#[test]fn real_comparator_checks_exact_cached_scalar_and_revision(){
 let root=xml("worksheet",&[("xmlns",SML_NS)],vec![xml("sheetData",&[],vec![xml("row",&[],vec![xml("c",&[],vec![])])])]);
 let XmlNode::Element{children,..}=&root else{panic!()};let data=&children[0];let XmlNode::Element{children,..}=data else{panic!()};let row=&children[0];let XmlNode::Element{children,..}=row else{panic!()};let cell=&children[0];let ancestors=[&root,data,row,cell];
 let sheet=XlsxWorksheetAddress{namespace_uri:SML_NS.into(),part_path:"xl/worksheets/sheet1.xml".into()};
 let make=|revision:&str,value:f64|CacheMutationBuilder{address:Some(Address{namespace_uri:SML_NS.into(),part_path:sheet.part_path.clone(),local_name:"c".into(),node_path:vec![0,0,0],revision:revision.into()}),cache:Some(Some(vec![XlsxCellValue::Number(value)])),name:Default::default(),namespace:Default::default(),phase:0,offset:0};
 let mut ok=make("0000000000000123",45720.0);for _ in 0..500{ok.compare_step(NumericEvaluationStatus::Value(NumericValue::Number(45720.0)),&sheet,ancestors,0x123,[0,0,0]).unwrap();if ok.phase==9{break}}assert_eq!(ok.phase,9);
 let mut bad=make("0000000000000123",44258.0);let mut refused=false;for _ in 0..500{if bad.compare_step(NumericEvaluationStatus::Value(NumericValue::Number(45720.0)),&sheet,ancestors,0x123,[0,0,0]).is_err(){refused=true;break}}assert!(refused);
 let mut stale=make("0000000000000124",45720.0);let mut refused=false;for _ in 0..500{if stale.compare_step(NumericEvaluationStatus::Value(NumericValue::Number(45720.0)),&sheet,ancestors,0x123,[0,0,0]).is_err(){refused=true;break}}assert!(refused);
}
'''
out=ticket/'🗑️generated/owned-cache-compare-native'
r=subprocess.run(['rustc','--crate-name','owned_cache_compare','--edition','2021','--test','-','-o',str(out)],input=pre+scope['names']+'\nimpl CacheMutationBuilder{'+method+'}\n'+compare+test,text=True,capture_output=True)
if r.returncode:print(r.stderr);raise SystemExit(r.returncode)
r=subprocess.run([str(out)],text=True,capture_output=True);print(r.stdout);print(r.stderr);raise SystemExit(r.returncode)
