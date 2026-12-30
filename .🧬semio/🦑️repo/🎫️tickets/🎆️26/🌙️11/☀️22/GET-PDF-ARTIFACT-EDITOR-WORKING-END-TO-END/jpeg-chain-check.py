from base64 import b64encode
from pathlib import Path
import re
import subprocess
import sys
import tempfile

import fitz
from pypdf import PdfReader

ticket = Path(__file__).parent
framework = Path("🧰️framework/🔨️modules")
fixture = ticket / "🗑️generated/large-jpeg-page/fixture.pdf"
objects = PdfReader(fixture, strict=True).pages[0]["/Resources"]["/XObject"]
images = [value.get_object() for value in objects.values() if value.get_object()["/Subtype"] == "/Image"]
assert len(images) == 1 and images[0]["/Filter"] == "/DCTDecode"
original = images[0]._data
source = original[:2] + b"".join(bytes((255, m)) + (60002).to_bytes(2, "big") + bytes(60000) for m in (254, 225)) + original[2:]
reference = fitz.Pixmap(original)
assert fitz.Pixmap(source).samples == reference.samples

def sanitize(source):
    source = source.replace(",semio_framework_value::RetireOwned", "")
    return "\n".join(
        re.sub(r"^use semio_framework_", "use crate::semio_framework_", line)
        .replace("matches!(error.kind,semio_framework_value::", "matches!(error.kind,crate::semio_framework_value::")
        for line in source.splitlines()
        if not line.startswith(("//!", "semio_framework_value::artifact_retire_leaf!", "#[derive(semio_framework_value::RetireOwned)]"))
    )

def module(name, source):
    return "mod " + name + " {\n" + sanitize(source) + "\n}\n"

def region(path, start, end=None):
    text = (framework / path).read_text()
    begin = text.index(start) if start else 0
    return text[begin:text.index(end, begin) if end else len(text)]

base64 = "🚪️io/🔤️base64/🦀️.rs"
units = (
    (ticket / "jpeg-chain-test-shim.rs").read_text(),
    module("semio_framework_io_base64", region(base64, "pub enum Base64Error", "impl std::fmt::Display for Base64Error") + region(base64, "fn sextet(", "fn decode_bytes(")),
    module("semio_framework_io_binary_source", region("🚪️io/🔢️binary/📥️source/🦀️.rs", None, "#[cfg(test)]")),
    module("semio_framework_pixels_jpeg", region("🔲️pixels/📸️jpeg/📥️decode/🦀️.rs", None).split("#[cfg(test)]")[0]),
    module("semio_framework_image_decoding", region("🔲️pixels/🖼️image/📥️decode/🦀️.rs", None, "/// 🚰️ Admission").replace(",Orientation,encoded_orientation,apply_orientation", "").replace("use semio_framework_2d_retire::{BlockingTurns,EffectTurns};\n", "")),
    (ticket / "jpeg-chain-test-driver.rs").read_text(),
)

with tempfile.TemporaryDirectory(prefix="jpeg-chain-", dir=ticket / "🗑️generated") as directory:
    work = Path(directory)
    source_path = work / "source.txt"
    source_path.write_bytes(b"data:image/jpeg;base64," + b64encode(source))
    code = work / "chain.rs"
    code.write_text("\n".join(units))
    exe = work / ("chain.exe" if sys.platform == "win32" else "chain")
    output = work / "output.rgba"
    rustc = ["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2021", "-Awarnings", str(code)]
    subprocess.run(rustc + ["--target", "wasm32-wasip2", "--crate-type=lib", "--emit=metadata", "-o", str(work / "chain.rmeta")], check=True)
    subprocess.run(rustc + ["-O", "-o", str(exe)], check=True)
    subprocess.run([str(exe), str(source_path), str(output), "16"], check=True)
    rgba = output.read_bytes()
    subprocess.run([str(exe), str(source_path), str(output), "4096"], check=True)
    assert output.read_bytes() == rgba
    assert len(rgba) == 1450 * 1450 * 4 and rgba[3::4] == b"\xff" * (1450 * 1450)
    for channel in range(3):
        assert rgba[channel::4] == reference.samples[channel::3]
print("Exact Base64 -> BinarySourceJob -> ImageDecodeJob -> JPEG pixels match MuPDF")
