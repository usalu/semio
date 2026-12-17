"""Compare compact proofs from the exact scanner with CPython's JSON decoder."""
from pathlib import Path
import json
import struct
import subprocess
import sys

ticket = Path(sys.argv[1])
generated = ticket / "🗑️generated"
output = generated / "compact-spans"
inputs = json.loads((ticket / "compact-original-spans.cases.json").read_text())["cases"]
for case in inputs:
    decoder = json.JSONDecoder(parse_int=float)
    wire = case["wire"]
    document = decoder.decode(wire)
    assert len(document) == len(case["spans"])
    cursor = 1
    for span in case["spans"]:
        value, end = decoder.raw_decode(wire, cursor)
        assert len(wire[:cursor].encode()) == span["start"]
        assert len(wire[:end].encode()) == span["end"]
        assert {"dict": "object", "list": "array", "str": "string",
                "float": "number", "bool": str(value).lower(), "NoneType": "null"}[type(value).__name__] == span["kind"]
        if span["kind"] == "number":
            assert struct.pack(">d", value).hex() == span["scalarBits"]
        cursor = end + 1

row_layout = generated / "native-json" / "separate" / "row-layout"
lines = (row_layout / "staging-metrics-fixture.rs").read_text().splitlines()
model = "\n".join(line for line in lines[:222] if not line.startswith("#[path"))
model = model.replace(
    "pub fn get_source_work_demand(&self,_:usize)->Result<u64,ValueError>{Ok(1)}",
    'pub fn get_source_work_demand(&self,i:usize)->Result<u64,ValueError>{if i<self.items.len(){Ok(1)}else{Err(ValueError::invariant("unoccupied slot"))}}',
)
model += "\nimpl<F,const N:usize> Default for PagedList<F,N> { fn default() -> Self { Self::empty() } }\n"
model += "\n".join(lines[237:242]) + "\n"
lexer = next((generated / "pd" / "tree").rglob("original-json-value.rs")).parent
exact = next((generated / "pd" / "tree").rglob("exact-decimal.rs")).resolve()
model += f'#[path = "{exact}"] mod exact_decimal;\nuse exact_decimal::ExactDecimal;\n'
canonical = row_layout.parent / "row-sequence" / "canonical-character.rs"
model += f'include!("{canonical.resolve()}");\n'
for name in ("character", "lead", "header-key", "finite-number", "object", "primitive", "stack", "driver", "turn"):
    path = (lexer / f"original-json-{name}.rs").resolve()
    model += f'#[path = "{path}"] mod original_json_{name.replace("-", "_")};\n'
value = output / "original-json-value.rs"
value.write_text((lexer / value.name).read_text() + '\n#[path = "original-span-batch.rs"]\npub mod span_batch;\n')
model += '#[path="original-json-value.rs"] mod original_json_value;\n'
model += (ticket / "compact-original-spans-law.rs").read_text()
kinds = {"object":"ObjectStart", "array":"ArrayStart", "string":"String", "number":"Number",
         "true":"True", "false":"False", "null":"Null"}
calls = []
for case in inputs:
    literal = json.dumps(case["wire"], ensure_ascii=False)
    span_rows = []
    for span in case["spans"]:
        bits = "None" if "scalarBits" not in span else f'Some(0x{span["scalarBits"]})'
        span_rows.append(f'({span["start"]},{span["end"]},LeadKind::{kinds[span["kind"]]},{bits})')
    calls.append(f'    exercise({literal}, &[{",".join(span_rows)}], false);')
    if span_rows:
        calls.append(f'    exercise({literal}, &[{",".join(span_rows)}], true);')
stress = "[" + ",".join(["-0"] * 16_384) + "]"
assert len(json.loads(stress, parse_int=float)) == 16_384
assert all(struct.pack(">d", value).hex() == "8000000000000000" for value in json.loads(stress, parse_int=float))
calls.append("""    let cells = format!("[{}]", ["-0"; 16_384].join(","));
    let expected: Vec<_> = (0..16_384).map(|i| (1 + 3*i, 3 + 3*i, LeadKind::Number, Some(0x8000000000000000))).collect();
    exercise(&cells, &expected, false);""")
model += "\nfn main() {\n" + "\n".join(calls) + f'\n    println!("{16_384 + sum(len(c["spans"]) for c in inputs)} exact compact receipt cases");\n}}\n'
fixture = output / "fixture.rs"
fixture.write_text(model)
rustc = next((Path.home() / ".rustup/toolchains").glob("nightly-2026-07-20-*/bin/rustc"))
binary = output.resolve() / "law"
subprocess.run([str(rustc), "--crate-name", "compact_original_spans", "--edition=2021", str(fixture), "-o", str(binary)], check=True)
subprocess.run([str(binary)], check=True)
