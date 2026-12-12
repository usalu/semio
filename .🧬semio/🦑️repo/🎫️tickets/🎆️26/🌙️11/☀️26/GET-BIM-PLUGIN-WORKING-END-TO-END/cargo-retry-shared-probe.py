import ast
import json
from pathlib import Path
import subprocess

ticket = Path(__file__).resolve().parent
output = ticket / "🗑️generated"
patch = (ticket / "cargo-retry-helper.patch").read_text().splitlines()

def fragment(first, last):
    start = next(i for i, line in enumerate(patch) if line.startswith(first))
    end = next(i for i, line in enumerate(patch[start + 1:], start + 1) if line.startswith(last))
    return "\n".join(line[1:] for line in patch[start:end] if line[0] in " +")

helper = fragment("+pub fn retry_when_full", " }") + "\n}"
owner = fragment("+        let result = shards::retry_when_full", "         retire.set(")
assert "recover(execution)" in helper and "lanes::volume_bytes(path)" in owner

previous = ast.parse((ticket / "cargo-retry-rust-probe.py").read_text())
header = next(ast.literal_eval(node.value) for node in previous.body
              if isinstance(node, ast.Assign) and isinstance(node.targets[0], ast.Name)
              and node.targets[0].id == "header" and isinstance(node.value, ast.Constant))
header = header.replace("    struct Number;", "    pub struct Number;")
injection = """
    fn number(_: Policy, key: &str) -> i64 { assert_eq!(key,"outOfSpaceRetries"); 1 }
    pub trait Execution { fn full(&self) -> bool; }
""" + helper
header = header.replace("    pub fn recovery() -> Policy { Policy }\n}", "    pub fn recovery() -> Policy { Policy }\n" + injection + "\n}")
header = header.replace("fn message(", "impl shards::Execution for Run { fn full(&self) -> bool { self.full } }\nfn message(")
header += "\n    let tries = Cell::new(0);\n"
rows = json.loads((ticket / "cargo-retry-volume-vectors.json").read_bytes())
core = json.loads((ticket / "cargo-retry-helper-vectors.json").read_bytes())

def rust(*values):
    return ",".join(str(v).lower() for v in values)

tests = []
for row in rows:
    free = ",".join("None" if v is None else f"Some({v})" for v in row["free"])
    args = rust(*(row[k] for k in ("compile","selected","cancelled","first","full")))
    expected = rust(*(row[k] for k in ("expectedRuns","expectedCollects","expectedCode","expectedFull")))
    tests.append(f'assert_eq!(scenario({args},[{free}]),({expected}),"{{}}",{json.dumps(row["name"])});')

core_scenario = """
fn core(states:&[(i32,bool)], recovery:&[&str], budget:i64) -> (i32,bool,usize,usize,usize) {
    let calls=Cell::new(0usize);
    let collects=Cell::new(0usize);
    let notices=Cell::new(0usize);
    let result=shards::retry_when_full(|| {
        let i=calls.get();calls.set(i+1);
        let (code,full)=states[i.min(states.len()-1)];
        Run { code,full }
    },|failed| {
        let i=collects.get();collects.set(i+1);
        match recovery[i] {
            "retry"=>Ok(()), "refuse"=>Err(failed),
            "cancel"=>Err(Run {code:130,full:false}), _=>panic!(),
        }
    },||notices.set(notices.get()+1),Some(budget));
    (result.code,result.full,calls.get(),collects.get(),notices.get())
}
"""
for case in core:
    outcomes = ",".join("("+rust(row["code"],row["full"])+")" for row in case["sequence"])
    recovery = ",".join(json.dumps(value) for value in case["recovery"])
    expected = rust(*(case[k] for k in ("expectedCode","expectedFull","runs","collections","notices")))
    tests.append(f'assert_eq!(core(&[{outcomes}],&[{recovery}],{case["retries"]}),({expected}),"{{}}",{json.dumps(case["name"])});')

source = output / "cargo-retry-shared.rs"
executable = output / "cargo-retry-shared"
source.write_text(header + owner + "\n    (runs.get(),collects.get(),result.code,result.full)\n}\n" +
                  core_scenario + "\nfn main(){\n" + "\n".join(tests) + "\n}\n")
compiler = Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
subprocess.run([str(compiler), "--edition=2024", "-Awarnings", str(source), "-o", str(executable)], check=True)
subprocess.run([str(executable)], check=True)
print(f"{len(rows)} exact owner recovery cases and {len(core)} exact shared retry cases passed", flush=True)
