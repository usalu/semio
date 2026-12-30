"""🗂️ Check Layout's real filename and ZIP-header output with Python's ZIP reader."""
import io
import json
from pathlib import Path
import struct
import subprocess
import sys
import zipfile


root, scratch = map(Path, sys.argv[1:3])
scratch.mkdir(parents=True, exist_ok=True)
options = (root / "🎯️options/🦀️.rs").read_text(encoding="utf-8")
zip_source = (root / "📕️pdf-png-and-package-encoding/📦️zip/🦀️.rs").read_text(encoding="utf-8")
cases = json.loads((root / "🎯️options/🧫️fixtures/🔣️.json").read_text(encoding="utf-8"))["names"]
package_members = ["document.json", "preflight-report.json", "package-manifest.json"]
expected = [(case["name"], case["flags"]) for case in cases] + [(name, 8) for name in package_members]
assert len(expected) == len(set(name for name, _ in expected))
assert all(0 < len(name.encode("utf-8")) <= 80 and "/" not in name and "\\" not in name for name, _ in expected)

bounds = options[options.index("const ENTRY_STEM_"):options.index("const PAGE_SET_WORDS")]
names = options[options.index("pub fn page_entry_name("):options.index("#[cfg(test)]")]
members = zip_source[zip_source.index("#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum PackageMember"):zip_source.index("const METADATA:")]
items = ",\n".join(
    "(" + json.dumps(case["document"], ensure_ascii=False).replace("\u202e", r"\u{202e}") + "," + str(case["page"]) + ","
    + json.dumps(case["extension"]) + ")" for case in cases
)
main = r"""
use std::mem::MaybeUninit;
use std::io::Write;
fn main() {
    let mut output = Vec::new();
    let mut directory = Vec::<u8>::new();
    let mut count = 0;
    for (document, page, extension) in [ITEMS] {
        let mut name = [0; PAGE_ENTRY_NAME_BYTES];
        let length = page_entry_name(document, page, extension, &mut name);
        let offset = output.len() as u32;
        output.extend(Fragment::local_named(&name[..length]).bytes());
        output.extend(Fragment::descriptor(ZipEntry {member: PackageMember::Document, crc: 0, size: 0, offset}).bytes());
        directory.extend(Fragment::central_named(&name[..length], 0, 0, offset).bytes());
        count += 1;
    }
    for member in [PackageMember::Document, PackageMember::Preflight, PackageMember::Manifest] {
        let entry = ZipEntry {member, crc: 0, size: 0, offset: output.len() as u32};
        output.extend(Fragment::local(member).bytes());
        output.extend(Fragment::descriptor(entry).bytes());
        directory.extend(Fragment::central(entry).bytes());
        count += 1;
    }
    let end = Fragment::end(count, directory.len() as u32, output.len() as u32);
    output.extend(directory);
    output.extend(end.bytes());
    std::io::stdout().write_all(&output).unwrap();
}
""".replace("ITEMS", items)
executable = scratch / ("zip-names.exe" if sys.platform == "win32" else "zip-names")
subprocess.run(["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2024", "-o", str(executable), "-"],
               input="\n".join([bounds, names, members, main]), text=True, check=True)
actual = subprocess.check_output([str(executable.resolve())])
(scratch / "zip-names.zip").write_bytes(actual)


class StreamingZipBuffer(io.BytesIO):
    def seek(self, *_):
        raise io.UnsupportedOperation("streamed ZIP")


def observe(data):
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        assert archive.testzip() is None
        return [
            (entry.filename, entry.flag_bits, struct.unpack_from("<H", data, entry.header_offset + 6)[0])
            for entry in archive.infolist()
        ]


reference = StreamingZipBuffer()
with zipfile.ZipFile(reference, "w") as archive:
    for name, _ in expected:
        archive.writestr(name, b"")
witness = [(name, flags, flags) for name, flags in expected]
assert observe(reference.getvalue()) == witness
assert observe(actual) == witness, observe(actual)
print(f"ZIP reader verified {len(cases)} page names and {len(package_members)} unchanged package names")
