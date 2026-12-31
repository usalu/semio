import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

here = Path(__file__).resolve().parent
generated = here / "🗑️generated"
generated.mkdir(exist_ok=True)
fixture = here / "numeric-wire-counts.json"
rows = json.loads(fixture.read_text())
paths = [
    "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧮️operations/📝️fields/🦀️.rs",
    "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧭️dispatch/🦀️.rs",
]
oracle = """
import Decimal from 'decimal.js';
const cases = await Bun.file(process.argv[2]).json();
const max = {u32:new Decimal('4294967295'),u64:new Decimal('18446744073709551615')};
for (const [type,input,expected] of cases) {
  let actual = null;
  try {
    const number = new Decimal(input);
    if (number.isFinite() && number.isInteger() && !number.isNeg() && number.lte(max[type])) actual=number.toFixed();
  } catch {}
  if (actual !== expected) throw Error(JSON.stringify({type,input,expected,actual}));
}
console.log('Decimal.js agrees with the shared count fixture');
"""
subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", "-e", oracle, "numeric-wire-counts", str(fixture)], check=True)

def extract(source, start):
    first = source.index(start)
    last = source.index("\n}", first) + 2
    return source[first:last]

checks = []
for kind, value, expected in rows:
    input_text = json.dumps(value)
    expected_text = "None" if expected is None else f"Some({expected}{kind})"
    checks.append(f"assert_eq!(number::<{kind}>({input_text}).ok(), {expected_text});")

selection = subprocess.run(["repo", "tools", "exec", "--light", "rustup", "--", "which", "rustc"],
                           check=True, capture_output=True, text=True)
rustc, = (path for path in map(Path, selection.stdout.splitlines())
          if path.is_absolute() and path.name in {"rustc", "rustc.exe"} and path.is_file())
modules = []
calls = []
for index, path in enumerate(paths):
    source = Path(path).read_text()
    helper = extract(source, "fn integral_text(")
    parser = extract(source, "fn number<T:")
    diagnostic = extract(source, "fn invalid(") if "fn invalid(" in source else ""
    modules.append(f"mod nest_{index} {{\n"
                   'type Fault = String;\nfn refusal(_: &str, message: impl Into<String>) -> Fault { message.into() }\n'
                   + "\n".join((helper, diagnostic, parser, "pub fn check() {", *checks, "}", "}")))
    calls.append(f"nest_{index}::check();")

with TemporaryDirectory(dir=generated) as scratch:
    folder = Path(scratch)
    test = folder / "test.rs"
    binary = folder / ("test.exe" if os.name == "nt" else "test")
    test.write_text("\n".join((*modules, "fn main() {", *calls, "}\n")))
    subprocess.run(["repo", "capacity", "run", "--memory=512", "--cpu=1", "--",
                    str(rustc), "--edition=2021", str(test), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)

for path in paths:
    print(f"Extracted Nest parser passed {len(rows)} exact and invalid cases: {path}")
