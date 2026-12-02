"""🧪 Exercise actual SetCell payload shape with staged bounded ownership."""
from pathlib import Path
root=Path.cwd()
ticket=Path(__file__).parent
source=next((root / "✏️s").rglob("✍️set-cell/🦀️.rs")).read_text()
start=source.index("pub struct SetCell {")
end=source.index("\n}\n", start)+2
shape="\n".join(line for line in source[start:end].splitlines() if not line.strip().startswith("#[value"))
header=r'''
#[derive(Clone,Debug,PartialEq)] enum XlsxCellValue { Number(f64), SharedString(usize), InlineString(String), Boolean(bool), Error(String), Formula {expr:String,cached:Option<Box<XlsxCellValue>>}, Empty }
mod cell_address { #[derive(Clone,Debug,PartialEq)] pub struct XlsxCellAddress { pub part_path:String, pub node_path:Vec<usize>, pub namespace_uri:String, pub local_name:String, pub revision:String } }
#[derive(Clone,Debug,PartialEq)] struct XmlNode;
mod set_cell { use super::*; #[derive(Clone,Debug,PartialEq)] PAYLOAD }
#[derive(Clone,Debug,PartialEq)] enum XlsxMutation { SetCell(set_cell::SetCell) }
'''.replace("PAYLOAD", shape)
header += "#[path = " + chr(34) + str((ticket / "xlsx-cache-mutation-stage.rs").resolve()) + chr(34) + "] mod stage;\n"
tests=r'''
#[cfg(test)] mod tests {
use super::*; use stage::*;
fn address()->cell_address::XlsxCellAddress {cell_address::XlsxCellAddress {part_path:"xl/sheet.xml".into(),node_path:vec![0,1,2],namespace_uri:"sml".into(),local_name:"c".into(),revision:"1234567890123456".into()}}
fn run(expr:&str, text:Option<&str>, kind:Option<CacheKind>)->XlsxMutation {
 let demand=CacheMutationCursor::demand(expr.len(),kind);
 assert_eq!(demand.boxed_value_bytes,if kind.is_some(){std::mem::size_of::<XlsxCellValue>()}else{0});
 let boxed=kind.map(|_|Box::new(XlsxCellValue::Empty));
 let mut cursor=match CacheMutationCursor::new(address(),String::with_capacity(demand.expression_bytes),String::with_capacity(demand.text_bytes),boxed,expr.len(),kind){Ok(c)=>c,Err(_)=>panic!("funded inputs refused")};
 assert!(cursor.take_ready().is_none());
 assert_eq!(cursor.advance(expr,text,0,4).unwrap(),(0,0,CacheMutationStatus::Progress));
 for _ in 0..100_000 { let (work,copied,status)=cursor.advance(expr,text,1,4).unwrap(); assert!(work<=1 && copied<=4); if status==CacheMutationStatus::Ready { let output=cursor.take_ready().unwrap(); assert_eq!(cursor.advance(expr,text,1,4).unwrap(),(0,0,CacheMutationStatus::Taken)); assert!(cursor.take_ready().is_none()); return output; } }
 panic!("builder did not finish")
}
#[test] fn exact_setcell_shape_and_evaluated_values() {
 let cases=[(Some(CacheKind::Number(2.0)),None,Some(Box::new(XlsxCellValue::Number(2.0)))),(None,None,None),(Some(CacheKind::Text{bytes:"A😀".len()}),Some("A😀"),Some(Box::new(XlsxCellValue::InlineString("A😀".into())))),(Some(CacheKind::Error{bytes:7}),Some("#DIV/0!"),Some(Box::new(XlsxCellValue::Error("#DIV/0!".into())))),(Some(CacheKind::Boolean(true)),None,Some(Box::new(XlsxCellValue::Boolean(true))))];
 for (kind,text,cached) in cases { assert_eq!(run("=1+1",text,kind),XlsxMutation::SetCell(set_cell::SetCell {address:address(),value:XlsxCellValue::Formula{expr:"=1+1".into(),cached},node:None})); }
}
#[test] fn copy_grant_unicode_and_capacity_refusal_keep_owners() {
 let mut c=match CacheMutationCursor::new(address(),String::with_capacity(4),String::new(),None,4,None){Ok(c)=>c,Err(_)=>panic!()};
 assert_eq!(c.advance("😀",None,1,3).unwrap(),(0,0,CacheMutationStatus::NeedCopyBytes(4)));
 assert_eq!(c.advance("😀",None,1,4).unwrap(),(1,4,CacheMutationStatus::Progress));
 let refused=CacheMutationCursor::new(address(),String::new(),String::new(),None,1,None); let (owner,reason)=match refused {Err(value)=>value,Ok(_)=>panic!()}; assert_eq!(reason,"unfunded or nonempty output buffer"); let (address,_,_,_)=owner.into_parts(); assert!(address.is_some());
}
}
'''
out=ticket / "🗑️generated/xlsx-cache-mutation-harness.rs"
out.write_text(header+tests)
print(out)
