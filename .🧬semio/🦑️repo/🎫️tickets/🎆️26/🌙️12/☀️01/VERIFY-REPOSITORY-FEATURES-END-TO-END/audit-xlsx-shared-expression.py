"""🧪 Exercise actual source-bound streaming formula token translation."""
from pathlib import Path
import json,runpy,subprocess,shutil,tempfile
from openpyxl.formula.translate import Translator
T=Path(__file__).parent
p=runpy.run_path(str(T/"audit-xlsx-shared-reference.py"));body=p["body"];needle=p["needle"]
row_test=r'''pub(super) fn row_test<'a,'b,'c,'d,'e,'f>(master:&'a SharedMasterWork<'b,'c,'d,'e,'f>,text:&str)->String{let mut token=SharedReferenceWork::new(master);token.source[..text.len()].copy_from_slice(text.as_bytes());token.len=text.len();token.phase=1;for _ in 0..1000{match token.phase{1=>token.parse(2,3,1,1),2=>token.render(),3=>return std::str::from_utf8(&token.output[..token.written]).unwrap().into(),_=>panic!("unexpected token")}}panic!("unfinished token")} pub(super) fn axis_test(left:u64,right:u64,absolute:bool,delta:i64)->String{let mut a=AxisRange{kind:1,left,value:right,count:1,left_absolute:absolute,..Default::default()};a.finish(delta);let mut out=Vec::new();while a.written<a.total{out.push(a.byte());a.written+=1}String::from_utf8(out).unwrap()}'''
assert '}\nmod shared_master{' in body
body=body.replace('}\nmod shared_master{',row_test+'}\nmod shared_master{',1)
check=r"""let mut stream=None;assert!(!shared_reference::SharedExpressionWork::receive(master.as_ref().unwrap(),&mut stream,&mut turn(0,false)).unwrap());assert!(shared_reference::SharedExpressionWork::receive(master.as_ref().unwrap(),&mut stream,&mut turn(usize::MAX,false)).unwrap());let mut output=Vec::new();let mut complete=false;for _ in 0..100000{let mut t=turn(usize::MAX,false);match stream.as_mut().unwrap().advance(&mut t).unwrap(){shared_reference::SharedExpressionStep::Byte=>{let b=stream.as_ref().unwrap().byte(&turn(usize::MAX,false)).unwrap().unwrap();assert!(!stream.as_mut().unwrap().acknowledge(&mut turn(0,false)).unwrap());assert_eq!(stream.as_ref().unwrap().byte(&turn(usize::MAX,false)).unwrap(),Some(b));output.push(b);assert!(stream.as_mut().unwrap().acknowledge(&mut turn(usize::MAX,false)).unwrap())},shared_reference::SharedExpressionStep::Complete=>{complete=true;break},shared_reference::SharedExpressionStep::Progress=>assert_eq!(t.work,1),x=>panic!("unexpected {x:?}")}}assert!(complete);assert_eq!(std::str::from_utf8(&output).unwrap(),cold::translate_formula("FORMULA",0,-2));for part in ["$D5","F$6","A1"]{assert_eq!(shared_reference::row_test(master.as_ref().unwrap(),part),cold::translate_formula(part,-1,-2))}assert_eq!(shared_reference::axis_test(2,4,true,-1),cold::translate_formula("$2:4",-1,0));assert_eq!(shared_reference::axis_test(1,2,false,-1),cold::translate_formula("1:2",-1,0));assert_eq!(shared_reference::axis_test(1048575,1048576,false,1),cold::translate_formula("1048575:1048576",1,0));assert!(shared_reference::SharedExpressionWork::close(&mut stream,&mut turn(usize::MAX,true)).unwrap());"""
with tempfile.TemporaryDirectory(prefix="shared-expression-",dir=T/"🗑️generated") as d:
 d=Path(d);source=d/"law.rs";exe=d/"law"
 for formula in ['D5+$C$3*2-A1','+'.join(['D5']*40),'(AB3 + 123) / $C$3','SUM(D5,7)','Sheet1!D5',"'My ''sheet'!D5",'"a""b"&D5','D5(A1)','named_range+D5','A1.name+D5','IF(D5,1,2)','[Book.xlsx]Sheet1!D5',"[a'[b']c]Sheet1!D5",'[a[b]c]Sheet1!D5','D5:A1','$D5:F$6','D5:Sheet2!F8',"'S1'!D5:'S 2'!F8",'[Book.xlsx]Sheet1!D5:F8','D:F','$D:F','B:C','1:$5','$2:4','Sheet1!D:F','$XFD:XFD','Table1[Column]+D5','A1[Value]+D5','XFD1048576[Value]+D5']:
  literal=json.dumps(formula,ensure_ascii=False)
  candidate=body.replace('XmlNode::Text{text:"B2+1".into()}','XmlNode::Text{text:'+literal+'.into()}').replace(needle,check.replace('"FORMULA"',literal)+needle)
  source.write_text(candidate);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(source),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
 formula='D5+$C$3*2-A1'
 candidate=body.replace('XmlNode::Text{text:"B2+1".into()}','XmlNode::Text{text:"D5+".into()},XmlNode::CData{text:"$C$3*2-A1".into()}').replace(needle,check.replace('FORMULA',formula)+needle)
 source.write_text(candidate);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(source),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
 formula='"a""b"&D5'
 parts='XmlNode::Text{text:'+json.dumps('"a"')+'.into()},XmlNode::CData{text:'+json.dumps('"b"&D5')+'.into()}'
 candidate=body.replace('XmlNode::Text{text:"B2+1".into()}',parts).replace(needle,check.replace('"FORMULA"',json.dumps(formula))+needle)
 source.write_text(candidate);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(source),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
 for formula in ['A:B2','1:2A','D5:[Book.xlsx]Sheet1!F9','A'*65+'1']:
  refused=check.replace('shared_reference::SharedExpressionStep::Complete=>{complete=true;break}','shared_reference::SharedExpressionStep::Unsupported=>{complete=true;break}').replace('assert_eq!(std::str::from_utf8(&output).unwrap(),cold::translate_formula("FORMULA",0,-2));','')
  candidate=body.replace('XmlNode::Text{text:"B2+1".into()}','XmlNode::Text{text:"'+formula.replace('"','\\"')+'".into()}').replace(needle,refused+needle)
  source.write_text(candidate);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(source),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
assert Translator('=D5+$C$3*2-F1',origin='D2').translate_formula('B2')=='=B5+$C$3*2-D1'
assert Translator('=SUM(Sheet1!D5,7)',origin='D2').translate_formula('B2')=='=SUM(Sheet1!B5,7)'
assert Translator("='My ''sheet'!D5",origin='D2').translate_formula('B2')=="='My ''sheet'!B5"
assert Translator('=$D5:F$6',origin='D2').translate_formula('B2')=='=$D5:D$6'
assert Translator('=[Book.xlsx]Sheet1!D5',origin='D2').translate_formula('B2')=='=[Book.xlsx]Sheet1!B5'
assert Translator('=Sheet1!D5:Sheet2!F8',origin='D2').translate_formula('B2')=='=Sheet1!D5:Sheet2!D8'
assert Translator('=$D:F',origin='D2').translate_formula('B2')=='=$D:D'
