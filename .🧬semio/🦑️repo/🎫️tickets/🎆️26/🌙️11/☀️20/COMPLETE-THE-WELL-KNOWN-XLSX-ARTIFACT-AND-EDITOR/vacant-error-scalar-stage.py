from pathlib import Path

p = Path(__file__).resolve().parent
base = p / "🗑️generated" / "store-array-vacant-numeric"
out = p / "🗑️generated" / "store-array-vacant-error-scalar"
out.mkdir(parents=True, exist_ok=True)
author = (base / "author.rs").read_text()
author = author.replace("Format, Number, TakeNumber", "Format, ErrorText, Number, TakeNumber")
author = author.replace("typed: bool, published:", "typed: bool, error: bool, published:")
author = author.replace("!ScalarNumericText::supports(value.get())", "!(ScalarNumericText::supports(value.get()) || matches!(value.get(), XlsxCellValue::Error(_)))")
author = author.replace("let typed=matches!(value.get(),XlsxCellValue::Boolean(_));", "let error=matches!(value.get(),XlsxCellValue::Error(_)); let typed=error || matches!(value.get(),XlsxCellValue::Boolean(_));")
author = author.replace("typed,published:false", "typed,error,published:false")
author = author.replace('5=>["b","",""]', '5=>[if self.error {"e"} else {"b"},"",""]')
author = author.replace("if self.parts.numeric_text.is_none(){return match", "if self.error { let XlsxCellValue::Error(text)=value.get() else {return Err(invalid())}; if self.parts.numeric_text.as_ref().is_none_or(|out|out.len()<text.len()) {return Ok(Step::ErrorText);} } else if self.parts.numeric_text.is_none(){return match")
author = author.replace("Step::Format=>(ScalarNumericText::receive_demand()", "Step::ErrorText=>{let XlsxCellValue::Error(text)=value.get() else {return Err(invalid())}; let demand=match self.parts.numeric_text.as_ref(){None=>RetirementDemand{capacity_bytes:text.len(),..fixed(size_of::<Option<String>>() + size_of::<bool>())},Some(out)=>fixed(size_of::<String>()+text.get(out.len()..).and_then(|s|s.chars().next()).ok_or_else(invalid)?.len_utf8())};(demand,1)},\n            Step::Format=>(ScalarNumericText::receive_demand()")
author = author.replace("Step::Format=>ScalarNumericText::receive", "Step::ErrorText=>{let XlsxCellValue::Error(source)=value.get() else {return Err(invalid())}; if self.parts.numeric_text.is_none(){if effect.actual().is_some()||!effect.performed(1)?{return Err(invalid());} *effect.actual()=Some(0);let mut text=String::new();let ok=text.try_reserve_exact(source.len()).is_ok();let actual=text.capacity();*effect.actual()=Some(actual);self.parts.numeric_text=Some(text);let receipt=marker(fixed(size_of::<Option<String>>() + size_of::<bool>()),actual);if !ok||actual<source.len()||actual>effect.grant().maximum_capacity_bytes{return Err(invalid().with_retained_progress(receipt));}return Ok(RetainedCloneStep::Progress(receipt));} let text=self.parts.numeric_text.as_mut().ok_or_else(invalid)?;let next=source.get(text.len()..).and_then(|s|s.chars().next()).ok_or_else(invalid)?;if text.capacity()-text.len()<next.len_utf8()||!effect.performed(1)?{return Err(invalid());}text.push(next);Ok(RetainedCloneStep::Progress(marker(fixed(size_of::<String>()+next.len_utf8()),0)))},\n            Step::Format=>ScalarNumericText::receive")
(out / "author.rs").write_text(author)
fixture = (base / "fixture.rs").read_text().replace("Boolean(bool),Empty", "Boolean(bool),Error(String),Empty")
(out / "fixture.rs").write_text(fixture)
laws = (base / "laws.rs").read_text()
laws += r'''
#[test] fn error_scalar_exact_text_and_cancellation(){
 for text in ["#DIV/0!", "#N/A", "#VALUE!", "", "λ<&"] {
  for cut in 0..130 {let parent=node("s:row");let input_value=XlsxCellValue::Error(text.into());let(parent,value,witness)=input(&parent,&input_value,7,26);let(d,w)=VacantNumericCell::receive_quote();let mut owner=None;VacantNumericCell::receive(&witness,parent,value,&mut owner,&mut effect(d,w)).unwrap();let owner=owner.as_mut().unwrap();let mut allocated=0;let mut output=None;let mut complete=false;
   for _ in 0..cut {let(d,w)=owner.quote(parent,value).unwrap();let mut turn=effect(d,w);let step=owner.advance(parent,value,&mut output,&mut turn).unwrap();let p=step.progress();assert!(p.copied_items<=1&&p.copied_bytes<=d.copy_bytes&&p.retained_capacity_bytes<=d.capacity_bytes&&turn.work<=w);allocated+=p.retained_capacity_bytes;if matches!(step,RetainedCloneStep::Complete(_)){complete=true;break}}
   let released=close(owner);if complete {let XmlNode::Element{name,attrs,children}=output.unwrap() else {panic!()};assert_eq!(name,"s:c");assert_eq!(attrs,vec![XmlAttr{name:"r".into(),value:"AA7".into()},XmlAttr{name:"t".into(),value:"e".into()}]);let [XmlNode::Element{name,children,..}]=children.as_slice() else {panic!()};assert_eq!(name,"s:v");assert!(matches!(children.as_slice(),[XmlNode::Text{text:actual}] if actual==text));assert_eq!(released,0);} else {assert!(output.is_none());assert_eq!(allocated,released);}
  }
 }
}
'''
(out / "laws.rs").write_text(laws)
verify = (base / "verify.py").read_text()
verify = verify.replace("with TemporaryDirectory(dir=b,prefix=\"test-\") as temp:", "if True:\n temp=b/\"run\";temp.mkdir(exist_ok=True)")
verify = verify[:verify.index(' rustc=next(')] if ' rustc=next(' in verify else verify
verify = verify.replace(';rustc=next((Path.home()/".rustup/toolchains").glob("*/bin/rustc"))', '')
verify = verify[:verify.find(' subprocess.run(')] if ' subprocess.run(' in verify else verify
(out / "prepare.py").write_text(verify)
