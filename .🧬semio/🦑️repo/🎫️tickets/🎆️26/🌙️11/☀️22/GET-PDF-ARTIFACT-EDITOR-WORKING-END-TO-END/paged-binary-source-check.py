from base64 import b64encode
from pathlib import Path
import json
import re
import subprocess
import sys
import tempfile
from urllib.parse import unquote_to_bytes

ticket = Path(__file__).parent
framework = Path("🧰️framework/🔨️modules")
binary = (framework / "🚪️io/🔢️binary/📥️source/🦀️.rs").read_text().split("#[cfg(test)]", 1)[0]
base64 = (framework / "🚪️io/🔤️base64/🦀️.rs").read_text()
cases = json.loads((ticket / "paged-binary-source-cases.json").read_text())

def replace(source, old, updated):
    assert source.count(old) == 1, old
    return source.replace(old, updated)

def sanitize(source):
    source = source.replace(",semio_framework_value::RetireOwned", "")
    return "\n".join(line.replace("use semio_framework_", "use crate::semio_framework_")
                     for line in source.splitlines()
                     if not line.startswith(("//!", "#[derive(semio_framework_value::RetireOwned)]", "semio_framework_value::artifact_retire_leaf!")))

modified = binary.replace("BinarySourceJob", "PagedBinarySource")
modified = "const DATA_URL_HEADER_LIMIT: usize = 4096;\n" + replace(modified, "self.at>=4096", "self.at>=DATA_URL_HEADER_LIMIT")
modified = replace(modified, "binary:Vec<u8>,output:Vec<u8>", "pending:[u8;3],pending_start:usize,pending_end:usize,last_output_bytes:usize")
modified = replace(modified, "binary:Vec::new(),output:Vec::new()", "pending:[0;3],pending_start:0,pending_end:0,last_output_bytes:0")
modified = replace(modified, 'self.binary.try_reserve_exact(self.total_bytes).map_err(|_|invalid("Encoded source allocation refused"))?;', "")
modified = replace(modified, "self.output=std::mem::take(&mut self.binary);", "")
modified = replace(modified, "self.binary.extend_from_slice(&bytes[..count]);self.bytes+=count;", "self.pending=bytes;self.pending_start=0;self.pending_end=count;")
modified = replace(modified, "self.binary.push(value);self.bytes+=1;", "self.pending[0]=value;self.pending_start=0;self.pending_end=1;")
modified = modified[:modified.index(" pub fn advance(")] + '''
 pub fn cancel(&mut self){self.cancelled=true;}
}
'''
candidate = (ticket / "paged-binary-frontier.rs").read_text().split("\n\n", 1)[1]
bits = base64[base64.index("pub enum Base64Error"):base64.index("impl std::fmt::Display for Base64Error")] + base64[base64.index("fn sextet("):base64.index("fn decode_bytes(")]
unit = "\n".join([
    (ticket / "jpeg-chain-test-shim.rs").read_text(),
    "mod semio_framework_io_base64 {" + sanitize(bits) + "}",
    "mod mounted {" + sanitize(binary) + "}",
    sanitize(modified) + candidate,
    (ticket / "paged-binary-source-driver.rs").read_text(),
])

def fixture(case):
    if case.get("literal") is not None:
        text = case["literal"]
        if not case.get("valid", False):
            return text.encode("ascii"), None
        return text.encode("ascii"), unquote_to_bytes(text.split(",", 1)[1])
    payload = bytes((i * 181 + i // 257 * 19) % 256 for i in range(case["bytes"]))
    body = b64encode(payload)
    if case.get("work"):
        return body, None
    if case.get("url"):
        body = b"data:image/jpeg;base64," + body
    if case.get("headerComma"):
        prefix, suffix = b"data:image/jpeg;codec=", b";base64"
        header = prefix + b"a"*(case["headerComma"]-len(prefix)-len(suffix)) + suffix
        assert len(header) == case["headerComma"]
        return header + b"," + body, None if case.get("valid") is False else payload
    if case.get("escape"):
        body = b"data:image/jpeg;base64," + b"".join(
            b"%%%02X" % byte if index % case["escape"] == 0 else bytes([byte])
            for index, byte in enumerate(b64encode(payload)))
    return body, payload

with tempfile.TemporaryDirectory(prefix="paged-binary-", dir=ticket/"🗑️generated") as directory:
    work = Path(directory)
    source = work / "binary.rs"
    source.write_text(unit)
    out = work / ("binary.exe" if sys.platform=="win32" else "binary")
    rustc = ["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2021", "-Awarnings", str(source)]
    subprocess.run(rustc + ["-O", "-o", str(out)], check=True)
    subprocess.run(rustc + ["--target", "wasm32-wasip2", "--crate-type=lib", "--emit=metadata", "-o", str(work/"binary.rmeta")], check=True)

    input_path, output_path = work/"source.txt", work/"output.bin"
    for case in cases:
        wire, expected = fixture(case)
        input_path.write_bytes(wire)
        for size in case["windows"]:
            args = [str(out), str(input_path), str(output_path), str(size), "reject" if expected is None else "ok", str(case.get("work", 10_000_000))]
            output_path.unlink(missing_ok=True)
            subprocess.run(args, check=True)
            if expected is not None:
                assert output_path.read_bytes() == expected, case
            else:
                assert not output_path.exists(), case

print(f'{len(cases)} cases compare original and paged scanners with Python base64/unquote or explicit refusal; pinned native and Wasip2 metadata')
