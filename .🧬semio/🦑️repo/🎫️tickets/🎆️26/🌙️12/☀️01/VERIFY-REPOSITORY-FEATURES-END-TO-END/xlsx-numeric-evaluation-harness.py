"""🧪 Run staged executor against the real scalar arithmetic helpers."""
from pathlib import Path
root=Path.cwd()
ticket=Path(__file__).parent
base=root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx"
source=next(p for p in base.rglob("🧮️calculation/🦀️.rs") if "fn binary_value" in p.read_text()).read_text()
values=source[source.index("//#region 🔖️Values"):source.index("//#endregion 🔖️Values")]
binary=source[source.index("fn binary_value("):source.index("fn compare_value(")]
header=r'''
#[derive(Clone,Debug,PartialEq)] enum XlsxCellValue { Number(f64), InlineString(String), Boolean(bool) }
''' + values + binary
header += "\n#[path = " + chr(34) + str((ticket / "xlsx-numeric-evaluation-stage.rs").resolve()) + chr(34) + "] mod stage;\n"
tests=r'''
#[cfg(test)] mod tests {
use super::*; use stage::*;
fn execute(program:&[NumericInstruction])->NumericStatus {
 let mut cursor=NumericCursor::default(); let mut stack=vec![];
 assert!(matches!(cursor.advance(program,&mut stack,0),Ok((0,NumericStatus::Progress))));
 for _ in 0..100_000 { let (work,status)=cursor.advance(program,&mut stack,1).unwrap(); assert!(work<=1); match status {
  NumericStatus::NeedSlots(n)=>{ assert_eq!(work,0); stack.resize(n,None); },
  NumericStatus::Value(_) | NumericStatus::Failure(_) => {assert_eq!(cursor.advance(program,&mut stack,1).unwrap(),(0,status.clone())); return status}, _=>() } }
 panic!("cursor did not terminate")
}
#[test] fn neutral_arithmetic_and_unary_match() {
 use NumericInstruction::*; use NumericValue::*;
 for (program,expected) in [
 (vec![Push(Number(1.0)),Push(Number(1.0)),Binary('+')],2.0),
 (vec![Push(Number(3.0)),Push(Number(4.0)),Binary('*'),Push(Number(2.0)),Binary('-')],10.0),
 (vec![Push(Number(5.0)),Negate,Push(Number(2.0)),Binary('/')],-2.5),
 (vec![Push(Number(2.0)),Push(Number(3.0)),Binary('^')],8.0),
 (vec![Push(Boolean(true)),Push(Empty),Binary('+'),Percent],0.01)
 ] { assert_eq!(execute(&program),NumericStatus::Value(Number(expected))); }
}
#[test] fn long_program_yields_between_every_operation() {
 use NumericInstruction::*; use NumericValue::*;
 let mut program=vec![Push(Number(0.0))];
 for _ in 0..10_000 {program.push(Push(Number(1.0)));program.push(Binary('+'));}
 assert_eq!(execute(&program),NumericStatus::Value(Number(10_000.0)));
}
#[test] fn calculator_failures_short_circuit() {
 use NumericInstruction::*; use NumericValue::*;
 let program=[Push(Number(1.0)),Push(Number(0.0)),Binary('/'),Push(Number(8.0))];
 assert_eq!(execute(&program),NumericStatus::Failure(Fail::Excel("#DIV/0!")));
 assert_eq!(execute(&[Push(Number(0.0)),Push(Number(0.0)),Binary('^')]),NumericStatus::Failure(Fail::Excel("#NUM!")));
}
}
'''
out=ticket / "🗑️generated/xlsx-numeric-evaluation-harness.rs"
out.write_text(header+tests)
print(out)
