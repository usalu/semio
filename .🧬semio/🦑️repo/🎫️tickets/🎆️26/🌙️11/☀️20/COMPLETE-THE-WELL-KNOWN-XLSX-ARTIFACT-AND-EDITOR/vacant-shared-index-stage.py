from pathlib import Path

ticket = Path(__file__).resolve().parent
stage = ticket / "🗑️generated"
out = stage / "store-array-vacant-shared-index"
out.mkdir(parents=True, exist_ok=True)
source = (stage / "store-array-vacant-inline-cell/author.rs").read_text()
source = source.replace("Format, ErrorText, Number", "Format, ErrorText, SharedText, Number")
source = source.replace("inline_value: bool, typed: bool, error: bool", "inline_value: bool, typed: bool, error: bool, shared: bool")
source = source.replace("XlsxCellValue::Error(_) | XlsxCellValue::InlineString(_)", "XlsxCellValue::Error(_) | XlsxCellValue::InlineString(_) | XlsxCellValue::SharedString(_)")
source = source.replace("let inline_value=matches!(value.get(),XlsxCellValue::InlineString(_)); let error=", "let shared=matches!(value.get(),XlsxCellValue::SharedString(_)); let inline_value=matches!(value.get(),XlsxCellValue::InlineString(_)); let error=")
source = source.replace("let typed=inline_value || error ||", "let typed=shared || inline_value || error ||")
source = source.replace("inline_value,typed,error,published:false", "inline_value,typed,error,shared,published:false")
source = source.replace('if self.inline_value {"inlineStr"} else if self.error {"e"} else {"b"}', 'if self.inline_value {"inlineStr"} else if self.error {"e"} else if self.shared {"s"} else {"b"}')
source = source.replace('        if self.error { let XlsxCellValue::Error', '        if self.shared {let XlsxCellValue::SharedString(index)=value.get() else{return Err(invalid())};if self.parts.numeric_text.as_ref().is_none_or(|text|text.len()<decimal_digits(*index)){return Ok(Step::SharedText);}} else if self.error { let XlsxCellValue::Error')
source = source.replace('            Step::ErrorText=>{let XlsxCellValue::Error(text)=value.get() else {return Err(invalid())}; let demand=', '            Step::SharedText=>{let XlsxCellValue::SharedString(index)=value.get() else{return Err(invalid())};let demand=if self.parts.numeric_text.is_none(){RetirementDemand{capacity_bytes:decimal_digits(*index),..fixed(size_of::<Option<String>>() + size_of::<bool>())}}else{fixed(size_of::<String>()+1)};(demand,128)},\n            Step::ErrorText=>{let XlsxCellValue::Error(text)=value.get() else {return Err(invalid())}; let demand=')
source = source.replace('            Step::ErrorText=>{let XlsxCellValue::Error(source)=value.get()', '''            Step::SharedText=>{let XlsxCellValue::SharedString(index)=value.get() else{return Err(invalid())};if self.parts.numeric_text.is_none()&&effect.actual().is_some(){return Err(invalid());}if !effect.performed(128)?{return Err(invalid());}if self.parts.numeric_text.is_none(){*effect.actual()=Some(0);let required=decimal_digits(*index);let mut text=String::new();let ok=text.try_reserve_exact(required).is_ok();let actual=text.capacity();*effect.actual()=Some(actual);self.parts.numeric_text=Some(text);let receipt=marker(fixed(size_of::<Option<String>>() + size_of::<bool>()),actual);if !ok||actual<required||actual>effect.grant().maximum_capacity_bytes{return Err(invalid().with_retained_progress(receipt));}return Ok(RetainedCloneStep::Progress(receipt));}let text=self.parts.numeric_text.as_mut().ok_or_else(invalid)?;let mut divisor=1usize;for _ in text.len()+1..decimal_digits(*index){divisor=divisor.checked_mul(10).ok_or_else(invalid)?;}let digit=((*index/divisor)%10) as u8;if text.len()>=text.capacity(){return Err(invalid());}text.push((b'0'+digit) as char);Ok(RetainedCloneStep::Progress(marker(fixed(size_of::<String>()+1),0)))},
            Step::ErrorText=>{let XlsxCellValue::Error(source)=value.get()''')
source += '\nfn decimal_digits(mut index:usize)->usize{let mut count=1;while index>=10{index/=10;count+=1;}count}\n'
assert "Step::SharedText=>" in source and "XlsxCellValue::SharedString(_)" in source
(out / "author.rs").write_text(source)
base = (stage / "store-array-vacant-inline-cell/run/fixture.rs").read_text()
base = base.split("use retained_clone::RetainedCloneRef;use author::", 1)[0]
base = base.replace("InlineString(String),Empty", "InlineString(String),SharedString(usize),Empty")
base = base.replace(str(stage / "store-array-vacant-inline-cell/author.rs"), str(out / "author.rs"))
base += '\n#[path="' + str(stage / "store-array-vacant-inline-plain/inline.rs") + '"]mod inline;\n'
base += (out / "laws.rs").read_text()
(out / "fixture.rs").write_text(base)
