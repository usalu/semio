"""🖋️ Compile the actual JSON writer against a small isolated fixture."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile


def main():
    """📐️ Check unbounded and exact/short UTF-8 output without a Cargo workspace."""
    original = Path(sys.argv[1]).read_text()
    fixture = json.loads(Path(sys.argv[2]).read_text())
    writer = original[original.index("pub fn to_string(value:"):original.index("#[cfg(test)]")]
    declarations = """
use std::fmt;
#[derive(Clone, Copy)]
enum Number { UInt(u64), Int(i64), Float(f64) }
struct Object(Vec<(String, Value)>);
impl Object {
    fn is_empty(&self) -> bool { self.0.is_empty() }
    fn iter(&self) -> impl Iterator<Item = &(String, Value)> { self.0.iter() }
}
pub enum Value { Null, Bool(bool), Number(Number), String(String), Array(Vec<Value>), Object(Object) }
fn write_float_to(value: f64, out: &mut impl fmt::Write) -> fmt::Result { write!(out, "{value}") }
"""
    main = r"""
fn main() {
    let mut args = std::env::args().skip(1);
    let text = args.next().unwrap();
    let expected = args.next().unwrap();
    let payload = vec![
        Value::Null, Value::Bool(true), Value::Number(Number::UInt(7)), Value::Number(Number::Int(-4)),
        Value::Number(Number::Float(2.5)), Value::String(text), Value::String("AH//".into()),
        Value::Object(Object(vec![("nest".into(), Value::Array(vec![Value::String("deep".into())]))])),
    ];
    let value = Value::Object(Object(vec![("payload".into(), Value::Array(payload))]));
    assert_eq!(to_string_pretty(&value), expected);
    assert_eq!(to_string_pretty_bounded(&value, expected.len()), Some(expected.clone()));
    assert_eq!(to_string_pretty_bounded(&value, expected.len() - 1), None);
    assert_eq!(to_string_pretty_bounded(&Value::String("🧊".into()), 5), None);
    assert_eq!(to_string_pretty_bounded(&Value::String("🧊".into()), 6).as_deref(), Some("\"🧊\""));
}
"""
    output = Path(__file__).parent / "🗑️generated"
    with tempfile.TemporaryDirectory(dir=output) as scratch:
        root = Path(scratch)
        source = root / "probe.rs"
        program = root / ("probe.exe" if sys.platform == "win32" else "probe")
        source.write_text(declarations + writer + main)
        subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2024",
                        "-A", "private_interfaces", "-A", "dead_code", str(source), "-o", str(program)], check=True)
        subprocess.run([program, fixture["text"], fixture["expected"]], check=True)
    print("Compiled writer matched the pretty fixture and refused both short UTF-8 budgets.")


if __name__ == "__main__":
    main()
