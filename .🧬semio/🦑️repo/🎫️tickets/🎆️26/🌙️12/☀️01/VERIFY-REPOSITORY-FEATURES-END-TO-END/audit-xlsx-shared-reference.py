"""🧪 Exercise actual source-bound bounded reference translation against the cold translator."""
from pathlib import Path
import runpy,subprocess,shutil,tempfile
from openpyxl.formula.translate import Translator
T=Path(__file__).parent
p=runpy.run_path(str(T/"audit-xlsx-shared-master.py"));repo=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
s=next(repo.rglob("🧮️reference-work/shared-reference.rs")).read_text();s=s[s.index("/// 🚦 Unsupported"):]
cold=next(repo.rglob("🧮️calculation/📋️shared-formula/🦀️.rs")).read_text();cold=cold[cold.index("/// 🧭️ The master"):]
helpers=r"""const XLSX_MAX_COLUMN:u32=16383;const XLSX_MAX_ROW:u32=1048576;fn column_index(s:&str)->Option<u32>{let mut n=0u32;for c in s.bytes(){if !c.is_ascii_alphabetic(){return None}n=n.checked_mul(26)?.checked_add(u32::from(c.to_ascii_uppercase()-b'A'+1))?}n.checked_sub(1)}fn column_letter(mut n:u32)->String{let mut b=Vec::new();n+=1;while n>0{n-=1;b.push((b'A'+(n%26) as u8) as char);n/=26}b.iter().rev().collect()}"""
body=p["body"].replace('mod shared_master{','mod cold{'+helpers+cold+'}\nmod shared_reference{use super::*;use super::shared_master::SharedMasterWork;'+s+'}\nmod shared_master{',1)
needle='assert!(shared_master::SharedMasterWork::close(&mut master,&mut turn(usize::MAX,true)).unwrap());'
check=r"""let mut translated=None;assert!(!shared_reference::SharedReferenceWork::receive(master.as_ref().unwrap(),&mut translated,&mut turn(0,false)).unwrap());assert!(shared_reference::SharedReferenceWork::receive(master.as_ref().unwrap(),&mut translated,&mut turn(usize::MAX,false)).unwrap());assert_eq!(translated.as_mut().unwrap().advance(&mut turn(0,false)).unwrap(),shared_reference::SharedReferenceStep::Waiting);let mut complete=false;for _ in 0..10000{let mut t=turn(usize::MAX,false);match translated.as_mut().unwrap().advance(&mut t).unwrap(){shared_reference::SharedReferenceStep::Ready=>{complete=true;break},shared_reference::SharedReferenceStep::Progress=>assert_eq!(t.work,1),x=>panic!("unexpected {x:?}")}}assert!(complete);let expected=cold::translate_formula("FORMULA",0,-2);assert_eq!(translated.as_ref().unwrap().reference(&turn(usize::MAX,false)).unwrap(),Some(expected.as_str()));let mut wrong=turn(usize::MAX,false);wrong.source+=1;assert!(translated.as_ref().unwrap().reference(&wrong).is_err());assert!(shared_reference::SharedReferenceWork::close(&mut translated,&mut turn(usize::MAX,true)).unwrap());"""
assert needle in body
with tempfile.TemporaryDirectory(prefix="shared-reference-",dir=T/"🗑️generated") as d:
 d=Path(d);source=d/"law.rs";exe=d/"law"
 for formula in ["$C$3","D5","A1","$XFD1048576","AB3","AAA1","$a$01"]:
  candidate=body.replace('XmlNode::Text{text:"B2+1".into()}','XmlNode::Text{text:"'+formula+'".into()}').replace(needle,check.replace('FORMULA',formula)+needle)
  source.write_text(candidate);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(source),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
 for formula in ["A1+1", "A"*65+"1"]:
  refused=check.replace('shared_reference::SharedReferenceStep::Ready=>{complete=true;break}', 'shared_reference::SharedReferenceStep::Unsupported=>{complete=true;break}')
  refused=refused.replace('let expected=cold::translate_formula("FORMULA",0,-2);assert_eq!(translated.as_ref().unwrap().reference(&turn(usize::MAX,false)).unwrap(),Some(expected.as_str()));','assert!(translated.as_ref().unwrap().reference(&turn(usize::MAX,false)).unwrap().is_none());')
  candidate=body.replace('XmlNode::Text{text:"B2+1".into()}','XmlNode::Text{text:"'+formula+'".into()}').replace(needle,refused+needle)
  source.write_text(candidate);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(source),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
assert Translator('=D5',origin='D2').translate_formula('B2')=='=B5'
assert Translator('=$C$3',origin='D2').translate_formula('B2')=='=$C$3'
