from pathlib import Path
import json
import struct
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent
cases = json.loads((ticket / "page-export-progress-cases.json").read_text())
schema = json.loads((ticket / "page-export-progress-schema.json").read_text())
wire = struct.Struct("<4sB3sII")
assert schema["length"] == wire.size

def make(sequence):
    if isinstance(sequence, list):
        return wire.pack(schema["magic"].encode(), sequence[0], b"\0" * 3, *sequence[1:])
    clean = bytearray(make([1, 0, 1]))
    match sequence:
        case "bad-magic": clean[0] = 0
        case "short": clean.pop()
        case "trailing": clean.append(0)
        case "reserved": clean[6] = 1
        case "cancel": return None
        case _: raise ValueError(sequence)
    return bytes(clean)

def check(data, previous):
    if len(data) != wire.size:
        return None
    magic, phase, reserved, completed, total = wire.unpack(data)
    if magic != b"SPG1" or reserved != b"\0" * 3 or not 0 <= completed <= total or total == 0:
        return None
    if not {0: completed == 0, 1: completed < total,
            2: completed < total, 3: completed == total,
            4: completed < total}.get(phase, False):
        return None
    rank = {0: 0, 4: 1, 1: 2, 2: 3, 3: 4}
    if previous and (previous[2] != total or (completed, rank[phase]) <= (previous[1], rank[previous[0]])):
        return None
    return phase, completed, total

for case in cases:
    encoded = []
    observed = []
    previous = None
    live = True
    for raw in case["records"]:
        record = make(raw)
        encoded.append(record.hex() if record is not None else None)
        if record is None:
            live = False
        progress = check(record, previous) if live else None
        if progress is not None:
            previous = progress
        observed.append(progress is not None)
    assert observed == case["accepted"], case["name"]
    case["encoded"] = encoded

with tempfile.TemporaryDirectory(prefix="export-progress-", dir=ticket / "🗑️generated") as directory:
    work = Path(directory)
    source = work / "progress.rs"
    rust = (ticket / "page-export-progress.rs").read_text()
    rows = []
    for case in cases:
        rows.append("    {let mut last = None; let mut live = true;")
        for record, accepted in zip(case["encoded"], case["accepted"], strict=True):
            if record is None:
                rows.append("    live = false;")
            else:
                body = ",".join(str(byte) for byte in bytes.fromhex(record))
                expect = str(accepted).lower()
                rows.append(f"    let raw = [{body}];")
                rows.append("    let item = PageExportProgress::from_wire(&raw);")
                rows.append("    let accepted = live && item.is_some_and(|item| item.advances(last));")
                rows.append(f"    assert_eq!(accepted,{expect});")
                rows.append("    if accepted { let value = item.unwrap(); assert_eq!(value.to_wire().unwrap().as_slice(), raw.as_slice()); last=Some(value); }")
        rows.append("    }")
    source.write_text(rust + "\nfn main() {\n" + "\n".join(rows) + "\n}\n")
    oracle = work / "oracle.json"
    oracle.write_text(json.dumps(cases))
    executable = work / ("progress.exe" if sys.platform == "win32" else "progress")
    command = ["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2021", "-Awarnings", str(source)]
    subprocess.run(command + ["-o", str(executable)], check=True)
    subprocess.run([str(executable)], check=True)
    subprocess.run(command + ["--target", "wasm32-wasip2", "--crate-type=lib", "--emit=metadata", "-o", str(work / "progress.rmeta")], check=True)
    subprocess.run(["node", str(ticket / "page-export-progress-test.mjs"), str(oracle)], check=True)
print(f"{len(cases)} Rust and JavaScript sequences matched Python struct framing and page progress")
