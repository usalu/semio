"""🧮 Check current ZIP directory code against independently authored count-boundary archives."""

from io import BytesIO
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import zipfile

TICKET = Path(__file__).resolve().parent
CODEC = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/🚪️io")
FIXTURES = CODEC / "🧪️tests/🧫️fixtures/🧭️zip64-record"

def segment(source, start, end):
    return source[source.index(start):source.index(end)]

def rust_source():
    primitives = (CODEC / "🧮️byte-primitives-and-text/🦀️.rs").read_text(encoding="utf-8")
    reader = (CODEC / "🔍️inspect-decode-and-sniff/🦀️.rs").read_text(encoding="utf-8")
    return "\n".join((
        "mod directory {",
        segment(primitives, "#[derive(Clone, Debug, PartialEq)]\npub enum ZipError", "/// 🛡️ Rejects member paths"),
        segment(primitives, "pub(super) fn read_u16", "/// 🔤️ Keeps a legacy EOCD"),
        segment(reader, "//#region CentralInspect", "/// 📋️ One member"),
        r"""
pub fn check(path: &std::path::Path, expected: usize) {
    let bytes = std::fs::read(path).unwrap();
    let directory = open_zip_directory(&bytes).unwrap();
    assert_eq!(directory.count, expected);
    assert_eq!(inspect_zip_central_entry_headers(&bytes).unwrap().len(), expected);
}
}
fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    directory::check(std::path::Path::new(&args[1]), args[2].to_str().unwrap().parse().unwrap());
}
""",
    ))

def reference_archive(case):
    count = case["count"]
    embedded_locator = case.get("locator_bytes_in_comment", False)
    stream = BytesIO()
    with zipfile.ZipFile(stream, "w") as archive:
        for index in range(count):
            member = zipfile.ZipInfo(str(index))
            if embedded_locator and index + 1 == count:
                member.comment = b"PK\x06\x07" + bytes(12) + b"\x01" + bytes(3)
            archive.writestr(member, b"")
    data = stream.getvalue()
    assert data[-22:-18] == b"PK\x05\x06"
    assert (data[-42:-38] == b"PK\x06\x07") == (case["zip64"] or embedded_locator)
    readable = data
    if embedded_locator:
        extent = int.from_bytes(data[-10:-6], "little")
        offset = int.from_bytes(data[-6:-2], "little")
        assert offset + extent == len(data) - 22
        readable = data[:-42] + b"Q" + data[-41:]
    with zipfile.ZipFile(BytesIO(readable)) as archive:
        assert len(archive.infolist()) == count
        assert archive.read(str(count - 1)) == b""
        if embedded_locator:
            assert archive.infolist()[-1].comment == b"Q" + data[-41:-22]
    return data

def main():
    cases = json.loads((FIXTURES / "📊️count-boundary.json").read_text(encoding="utf-8"))
    if sys.argv[1:] == ["--reference-only"]:
        for case in cases:
            print(case, len(reference_archive(case)), flush=True)
        return
    generated = TICKET / "🗑️generated"
    with tempfile.TemporaryDirectory(prefix="zc-", dir=generated) as directory:
        work = Path(directory)
        source = work / "zip_count.rs"
        source.write_text(rust_source(), encoding="utf-8")
        binary = work / "zip_count.exe"
        subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021", "-Awarnings", str(source), "-o", str(binary)], check=True)
        for case in cases:
            count = case["count"]
            fixture = work / "boundary.zip"
            fixture.write_bytes(reference_archive(case))
            subprocess.run([str(binary), str(fixture), str(count)], check=True)
            print(f"PASS {case}", flush=True)

if __name__ == "__main__":
    main()
