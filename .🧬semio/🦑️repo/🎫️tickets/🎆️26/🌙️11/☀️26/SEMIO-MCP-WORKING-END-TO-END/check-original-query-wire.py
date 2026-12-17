import json
import os
from pathlib import Path
import struct
import subprocess


ticket = Path(__file__).resolve().parent
contract = ticket.parents[6] / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️guest-contract"
fixture = json.loads((contract / "original-query-wire.json").read_text())
fields = [fixture["document"].encode(), fixture["link"].encode(), bytes(fixture["pack"]), bytes(fixture["spr"])]
wire = struct.pack(">4s4I", b"SQO1", *map(len, fields)) + b"".join(fields)
header_bytes = struct.calcsize(">4s4I")
cases = {
    "magic": b"\0" + wire[1:],
    "more": wire + b"\0",
    "less": wire[:-1],
    "empty-link": wire[:8] + bytes(4) + wire[12:],
    "bad-utf8": wire[:header_bytes] + b"\xff" + wire[header_bytes + 1:],
    "overflow": wire[:12] + bytes([255]) * 4 + wire[16:],
}
assert set(cases) == set(fixture["negative"])

generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
source = generated / "original-query-wire-oracle.rs"
source.write_text(
    "#[path = " + json.dumps(str(contract / "original-query-wire.rs"), ensure_ascii=False) + "]\n"
    + """mod wire;
fn main() {
    let hex = std::env::args().nth(1).unwrap();
    let bytes: Vec<_> = (0..hex.len()).step_by(2)
        .map(|offset| u8::from_str_radix(&hex[offset..offset + 2], 16).unwrap())
        .collect();
    if let Some(request) = wire::OriginalQueryWire::parse(&bytes) {
        for byte in request.header().unwrap().iter().chain(request.fields().into_iter().flatten()) {
            print!("{byte:02x}");
        }
    } else {
        print!("refused");
    }
}
"""
)
binary = generated / ("original-query-wire-oracle.exe" if os.name == "nt" else "original-query-wire-oracle")
subprocess.run(["rustc", "--edition=2024", str(source), "-o", str(binary)], check=True)
for label, payload in {"valid": wire, **cases}.items():
    result = subprocess.check_output([str(binary), payload.hex()], text=True)
    assert result == (wire.hex() if label == "valid" else "refused"), label
print(f"OriginalQueryWire matched struct encoding and {len(cases)} refused inputs.")
