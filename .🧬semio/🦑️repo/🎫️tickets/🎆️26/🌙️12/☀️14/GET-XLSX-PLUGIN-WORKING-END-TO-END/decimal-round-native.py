from pathlib import Path
import json
import subprocess
import sys
import tempfile

base = Path(sys.argv[1]).resolve()
ticket = Path(__file__).parent
numeric = base/"🧬️schema/🧮️calculation/🔢️numeric"
source = (numeric/"🦀️.rs").read_text()
modes = {"ROUND":"Nearest","ROUNDUP":"AwayFromZero","ROUNDDOWN":"TowardZero"}
rounding = "enum Rounding" + source.split("enum Rounding",1)[1].split("\n}",1)[0] + "\n}"
implementation = "struct DecimalBuffer" + source.split("struct DecimalBuffer",1)[1].split("#[cfg(test)]",1)[0]
fixture = json.loads((numeric/"🧪️tests/decimal-round-boundaries.json").read_text())
calls = []
for row in fixture:
    mode = modes[row["mode"]]
    fun = json.dumps(row["mode"])
    expected = json.dumps(row["expected"])
    args = ",".join((json.dumps(row["input"]),str(float(row["digits"])),f"Rounding::{mode}",expected,fun))
    calls.append(f"check({args});")
regression = (numeric/"🧪️tests/decimal-round.rs").read_text().split("fn previous_decimal_round",1)[1].split("#[test]\nfn decimal_round_keeps_finite_values",1)[0]
regression = "fn previous_decimal_round"+regression.replace("#[test]\n","")
portion = """
fn check(input:&str, places:f64, mode:Rounding, expected:&str,name:&str) {
    let source=input.parse::<f64>().unwrap();
    let actual=decimal_round(source,places,mode);
    assert!(actual.is_finite(),"{name}({input},{places}) returned {actual}");
    assert_eq!(actual.to_bits(),expected.parse::<f64>().unwrap().to_bits(),"{name}({input},{places})");
}
fn main(){
stack_round_matches_previous_decimal_semantics();
"""+ "\n".join(calls)+"\n}"
expression = "#[derive(Clone,Copy)]\n"+rounding+"\n"+implementation.replace("pub(super) ", "")+"\n"+regression+"\n"+portion
rustc = subprocess.check_output(["rustup","which","rustc"],text=True).strip()
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated",prefix="round-") as work:
    binary = Path(work)/"round"
    subprocess.run([rustc,"--edition=2021","-","-o",str(binary)],input=expression,text=True,check=True)
    subprocess.run([binary],check=True)
print(f"Actual decimal calculator matched {len(fixture)} finite boundary cases and the deterministic representable rounding regression")
