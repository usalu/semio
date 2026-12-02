"""🌿 Exercise parser, lowering and numeric execution against actual calculation source."""
from pathlib import Path
import ast
import json
root=Path.cwd()
ticket=Path(__file__).parent
schema=root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema"
original=ast.parse((ticket / "xlsx-array-index-harness.py").read_text())
node=next(n.value for n in original.body if isinstance(n,ast.Assign) and any(isinstance(t,ast.Name) and t.id=="source" for t in n.targets))
while isinstance(node,ast.Call): node=node.func.value
module=ast.literal_eval(node)
header=module.split("fn main(){")[0].replace("FORMULA",json.dumps(str(schema / "🗣️vocabulary/🧮️formula/🦀️.rs"),ensure_ascii=False)).replace("CALCULATION",json.dumps(str(schema / "🧮️calculation/🦀️.rs"),ensure_ascii=False))
source=(schema / "🧮️calculation/🦀️.rs").read_text()
values=source[source.index("//#region 🔖️Values"):source.index("//#endregion 🔖️Values")]
binary=source[source.index("fn binary_value("):source.index("fn compare_value(")]
header += "\nmod proof {\nuse super::*;\nuse standards::v_ecma_376::subsets::base::schema::vocabulary::formula::Expr;\n" + values + binary
for name,file in [("numeric","xlsx-numeric-evaluation-stage.rs"),("lower","xlsx-numeric-lowering-stage.rs")]:
 header += "\n#[path = " + chr(34) + str((ticket / file).resolve()) + chr(34) + "] mod " + name + ";\n"
tests=r'''
pub mod tests {
use super::*; use numeric::*; use lower::*;
use standards::v_ecma_376::subsets::base::schema::vocabulary::formula::parse_formula;
fn lower(expr:&Expr)->Result<Vec<NumericInstruction>,()> {
 let mut cursor=NumericLowerCursor::default(); let mut frames=vec![]; let mut output=vec![];
 assert!(matches!(cursor.advance(expr,&mut frames,0),Ok((0,LowerStatus::Progress))));
 for _ in 0..100_000 { let (work,status)=cursor.advance(expr,&mut frames,1).unwrap(); assert!(work<=1); match status {
  LowerStatus::NeedFrames(n)=> { assert_eq!(work,0); frames.resize(n,None); }, LowerStatus::Instruction(instruction)=>output.push(instruction),
  LowerStatus::Unsupported=> { assert!(matches!(cursor.advance(expr,&mut frames,1),Ok((0,LowerStatus::Unsupported)))); return Err(()); },
  LowerStatus::Complete=> { assert!(matches!(cursor.advance(expr,&mut frames,1),Ok((0,LowerStatus::Complete)))); return Ok(output); }, _=>() } }
 panic!("lowerer did not complete")
}
fn eval(program:&[NumericInstruction])->NumericStatus {
 let mut cursor=NumericCursor::default(); let mut stack=vec![];
 for _ in 0..100_000 { let (work,status)=cursor.advance(program,&mut stack,1).unwrap(); assert!(work<=1); match status {
  NumericStatus::NeedSlots(n)=>stack.resize(n,None), NumericStatus::Value(_) | NumericStatus::Failure(_)=>return status,_=>() } }
 panic!("numeric executor did not complete")
}
fn production(expression:&str)->XlsxCellValue {
 let book=XlsxWorkbook{sheets:vec![XlsxSheet{name:"S".into(),cells:vec![XlsxCell{row:1,col:0,value:XlsxCellValue::Formula{expr:expression.into(),cached:None}}]}],shared_strings:vec![]};
 recalculate_workbook(&book)[0].cached.clone()
}
fn parser_to_postfix_matches_production_and_fixture() {
 for (text,expected) in [("1+1",2.0),("3*4-2",10.0),("-5/2",-2.5),("2^3",8.0),("2^3^2",64.0),("-2^2",4.0),("50%*2",1.0)] {
  let parsed=parse_formula(text).unwrap(); let program=lower(&parsed).unwrap();
  assert_eq!(eval(&program),NumericStatus::Value(NumericValue::Number(expected)),"{text}"); assert_eq!(production(text),XlsxCellValue::Number(expected),"{text}");
 }
}
fn deep_left_association_advances_incrementally() {
 let text=vec!["1";1000].join("+"); let parsed=parse_formula(&text).unwrap(); let program=lower(&parsed).unwrap();
 assert_eq!(program.len(),1999); assert_eq!(eval(&program),NumericStatus::Value(NumericValue::Number(1000.0)));
}
fn unsupported_ast_is_never_an_accepted_program() {
 for text in ["1+A1","1+SUM(2)","1&2","1=2", r#"1+"x""#] { assert!(lower(&parse_formula(text).unwrap()).is_err(),"{text}"); }
}
fn execution_failure_order_matches_current_calculator() {
 let text="1/0+0^0"; let program=lower(&parse_formula(text).unwrap()).unwrap();
 assert_eq!(eval(&program),NumericStatus::Failure(Fail::Excel("#DIV/0!"))); assert_eq!(production(text),XlsxCellValue::Error("#DIV/0!".into()));
}
}
}
'''
tests=tests.rsplit("\n}\n}\n",1)[0] + "\npub fn run(){ parser_to_postfix_matches_production_and_fixture(); deep_left_association_advances_incrementally(); unsupported_ast_is_never_an_accepted_program(); execution_failure_order_matches_current_calculator(); }\n}\n}\nfn main(){proof::tests::run(); println!(\"four lowering checks passed\");}\n"
out=ticket / "🗑️generated/xlsx-numeric-lowering-harness.rs"
out.write_text(header+tests)
print(out)
