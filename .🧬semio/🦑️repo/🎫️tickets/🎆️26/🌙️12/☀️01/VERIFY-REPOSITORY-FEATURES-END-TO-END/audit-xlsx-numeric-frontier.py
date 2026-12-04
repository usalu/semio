# Test actual-source ordered numeric staging with shaped issued handles and independent XML.
from pathlib import Path
from io import BytesIO
from zipfile import ZipFile
import json,runpy,tempfile,shutil,subprocess
from openpyxl import Workbook,load_workbook
case=json.loads(next(Path('✏️s').rglob('📋️retained-insert/🔤️.json')).read_text());prior=runpy.run_path(str(Path(__file__).parent/'audit-xlsx-staged-numeric.py'));s=prior['s'];s=s[:s.index('fn main(){')]
s+="\nimpl<'a,T> retained_clone::RetainedCloneRef<'a,T>{pub fn source_identity(self)->u64{self.id}}\n"
actual=next(Path('✏️s').rglob('🧳️retained-insert/🔢️numeric-stage/🦀️.rs')).read_text().replace('//!','//',1);s+='\nmod numeric_stage {\n'+actual+'\n}\nuse numeric_stage::*;\n'
s+="""
fn main(){let row=XmlNode::Element{name:"z:row".into(),attrs:vec![],children:vec![]};let data=XmlNode::Element{name:"z:sheetData".into(),attrs:vec![],children:vec![row]};let root=XmlNode::Element{name:"z:worksheet".into(),attrs:vec![],children:vec![data]};let source=RetainedCloneRef{value:&root,id:7};let address=xlsx_inferences::cell_address::XlsxCellVacancyAddress{row:2,column:1,placement:None,worksheet:xlsx_inferences::cell_address::Worksheet{node_path:vec![0]}};let addr=RetainedCloneRef{value:&address,id:8};let original=xlsx_model::snapshot::XlsxCellValue::Number(12.5);let number=RetainedCloneRef{value:&original,id:8};let proof=ScalarVacancyProof{site:ScalarInsertionSite{insertion:WorksheetChildInsertion::Cell{sheet_data:0,row:0,cell:0}},id:7};let mut binding=None;let mut marker=None;let mut e=effect(&mut marker,true);let _=ScalarAddressBinding::receive(&proof,source,addr,&mut binding,&mut e).unwrap();let binding=binding.unwrap();let mut canceled=None;let mut marker=None;let mut e=effect(&mut marker,true);let _=ScalarNumericStage::receive(binding,source,addr,number,&mut canceled,&mut e).unwrap();let mut canceled=canceled.unwrap();for _ in 0..2{let mut marker=None;let mut e=effect(&mut marker,true);let _=canceled.advance(source,addr,number,&mut e).unwrap();}let mut custody=None;let mut marker=None;let mut e=effect(&mut marker,true);let _=canceled.take_state(&mut custody,&mut e).unwrap();let mut custody=custody.unwrap();let mut marker=None;let mut e=effect(&mut marker,true);let _=custody.number.as_mut().unwrap().close(&mut e).unwrap();drop(custody);let mut stage=None;let mut marker=None;let mut e=effect(&mut marker,true);let _=ScalarNumericStage::receive(binding,source,addr,number,&mut stage,&mut e).unwrap();let mut stage=stage.unwrap();let mut marker=None;let mut denied=effect(&mut marker,false);let _=stage.advance(source,addr,number,&mut denied).unwrap();let mut done=false;for _ in 0..1000{let mut marker=None;let mut e=effect(&mut marker,true);if matches!(stage.advance(source,addr,number,&mut e).unwrap(),RetainedCloneStep::Complete(_)){done=true;break}}assert!(done);let mut output=None;let mut marker=None;let mut e=effect(&mut marker,true);let _=stage.take(source,addr,number,&mut output,&mut e).unwrap();let mut returned=None;let mut marker=None;let mut e=effect(&mut marker,true);let _=stage.take_state(&mut returned,&mut e).unwrap();drop(returned);let XmlNode::Element{name,attrs,children}=output.unwrap()else{panic!()};let XmlNode::Element{name:v,children:body,..}=&children[0]else{panic!()};let XmlNode::Text{text}=&body[0]else{panic!()};println!("<{name} xmlns:z='http://schemas.openxmlformats.org/spreadsheetml/2006/main' {}='{}'><{v}>{text}</{v}></{name}>",attrs[0].name,attrs[0].value);}
"""
boolean_glue = r"""
fn boolean(flag:bool) {
    use xlsx_model::snapshot::XlsxCellValue;
    let row=XmlNode::Element{name:"z:row".into(),attrs:vec![],children:vec![]};
    let data=XmlNode::Element{name:"z:sheetData".into(),attrs:vec![],children:vec![row]};
    let root=XmlNode::Element{name:"z:worksheet".into(),attrs:vec![],children:vec![data]};
    let source=RetainedCloneRef{value:&root,id:7};
    let address=xlsx_inferences::cell_address::XlsxCellVacancyAddress {
        row:2,column:1,placement:None,worksheet:xlsx_inferences::cell_address::Worksheet{node_path:vec![0]},
    };
    let addr=RetainedCloneRef{value:&address,id:8};
    let original=XlsxCellValue::Boolean(flag);
    let value=RetainedCloneRef{value:&original,id:8};
    let proof=ScalarVacancyProof{site:ScalarInsertionSite{insertion:WorksheetChildInsertion::Cell{sheet_data:0,row:0,cell:0}},id:7};
    let mut binding=None;
    let mut marker=None;
    ScalarAddressBinding::receive(&proof,source,addr,&mut binding,&mut effect(&mut marker,true)).unwrap();
    let binding=binding.unwrap();
    for cut in 0..400 {
        let mut stage=None;
        let mut marker=None;
        ScalarNumericStage::receive(binding,source,addr,value,&mut stage,&mut effect(&mut marker,true)).unwrap();
        let mut stage=stage.unwrap();
        let mut credit=0;
        for _ in 0..cut {
            let (quote,_)=stage.next_demand(source,addr,value).unwrap();
            let mut denied_marker=None;
            let denied=stage.advance(source,addr,value,&mut effect(&mut denied_marker,false)).unwrap().progress();
            assert!(denied_marker.is_none()&&denied.retained_capacity_bytes==0&&denied.copied_bytes==0);
            let mut marker=None;
            let step=stage.advance(source,addr,value,&mut effect(&mut marker,true)).unwrap();
            let progress=step.progress();
            assert!(progress.copied_bytes<=quote.copy_bytes&&progress.retained_capacity_bytes<=quote.capacity_bytes);
            assert_eq!(progress.retained_capacity_bytes,marker.unwrap_or(0));
            credit+=progress.retained_capacity_bytes;
            if matches!(step,RetainedCloneStep::Complete(_)) { break; }
        }
        let ready=stage.node_ready(source,addr,value).unwrap();
        if ready {
            let mut output=None;
            let mut marker=None;
            stage.take(source,addr,value,&mut output,&mut effect(&mut marker,true)).unwrap();
            let XmlNode::Element{name,attrs,children}=output.unwrap() else { panic!("missing cell"); };
            assert_eq!(attrs.iter().map(|a|(a.name.as_str(),a.value.as_str())).collect::<Vec<_>>(),[("r","B2"),("t","b")]);
            let [XmlNode::Element{name:v,children:body,..}]=children.as_slice() else { panic!("missing value"); };
            let [XmlNode::Text{text}]=body.as_slice() else { panic!("missing spelling"); };
            assert_eq!(text,if flag{"1"}else{"0"});
            println!("<{name} xmlns:z='http://schemas.openxmlformats.org/spreadsheetml/2006/main' r='B2' t='b'><{v}>{text}</{v}></{name}>");
        }
        let mut returned=None;
        let mut marker=None;
        stage.take_state(&mut returned,&mut effect(&mut marker,true)).unwrap();
        let mut returned=returned.unwrap();
        if ready { return; }
        while let Some(quote)=returned.close_non_node_demand().unwrap() {
            let mut marker=None;
            let progress=returned.close_non_node(&mut effect(&mut marker,true)).unwrap().progress();
            assert_eq!(progress.released_bytes,quote.release_bytes);
            credit-=progress.released_bytes;
        }
        assert_eq!(credit,0);
    }
    panic!("Boolean emission did not complete");
}
"""
s = s.replace("fn main(){", "fn numeric(){") + boolean_glue
s += "fn main(){numeric();" + "".join(f"boolean({str(value).lower()});" for value in case["booleanValues"]) + "}"

with tempfile.TemporaryDirectory(prefix='numeric-frontier-',dir=Path(__file__).parent/'🗑️generated') as d:
 d=Path(d);src=d/'law.rs';exe=d/'law';src.write_text(s);subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60);xml=subprocess.check_output([str(exe)],text=True,timeout=30).strip()
b=Workbook();b.active[case['reference']]=1;old=BytesIO();b.save(old)
expected = [case["value"], *case["booleanValues"]]
for payload, value in zip(xml.splitlines(), expected, strict=True):
    out=BytesIO()
    with ZipFile(old) as src, ZipFile(out,'w') as dst:
        for name in src.namelist():
            data=src.read(name)
            if name=='xl/worksheets/sheet1.xml':
                target=b'<c r="B2" t="n"><v>1</v></c>'
                assert target in data
                data=data.replace(target,payload.encode())
            dst.writestr(name,data)
    result = load_workbook(out).active[case['reference']].value
    assert result==value and isinstance(result,bool)==isinstance(value,bool)
print('Ordered paid Number and Boolean staging and OpenPyXL checks passed')
