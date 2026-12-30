from array import array
from pathlib import Path
import json
import subprocess
import sys
import tempfile
import fitz
from pypdf import PdfReader

ticket = Path(__file__).parent
fixture = ticket / "🗑️generated" / "large-jpeg-page" / "fixture.pdf"
objects = PdfReader(fixture,strict=True).pages[0]['/Resources']['/XObject']
images = [value.get_object() for value in objects.values() if value.get_object()['/Subtype']=='/Image']
assert len(images)==1 and images[0]['/Filter']=='/DCTDecode'
jpeg = images[0]._data
assert jpeg.startswith(b"\xff\xd8") and jpeg.endswith(b"\xff\xd9")
tagged=jpeg[:2]+b"".join(bytes((255, marker))+(60002).to_bytes(2,"big")+b"*"*60000 for marker in (254,225))+jpeg[2:]
assert fitz.Pixmap(tagged).samples == fitz.Pixmap(jpeg).samples

source = Path("🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode/🦀️.rs").read_text()
source = "\n".join(line.replace(",semio_framework_value::RetireOwned","") for line in source.splitlines()
                   if not line.startswith("//!") and line.strip() != "#[derive(semio_framework_value::RetireOwned)]")
with tempfile.TemporaryDirectory(prefix="jpeg-core-",dir=ticket / "🗑️generated") as directory:
    work = Path(directory)
    source_file = work / "core.rs"
    source_file.write_text((ticket / "jpeg-core-test-shim.rs").read_text() + "\n" + source + "\n" + (ticket / "jpeg-core-test-driver.rs").read_text())
    subprocess.run(["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2021", "--target", "wasm32-wasip2",
                    "--emit=metadata", "--crate-type=lib", "-A", "warnings", "--crate-name", "jpeg_core_witness",
                    str(source_file), "-o", str(work / "core.rmeta")], check=True)
    exe = work / ("core.exe" if sys.platform=="win32" else "core")
    source_image, rgba = work / "source.jpg", work / "product.rgba"
    source_image.write_bytes(jpeg)
    subprocess.run(["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2021", "-C", "opt-level=1",
                    "-A", "warnings", "--crate-name", "jpeg_core_witness", str(source_file),"-o",str(exe)],check=True)
    tagged_rgba = work / "tagged.rgba"
    subprocess.run([str(exe),str(source_image),str(rgba),str(tagged_rgba)],check=True)
    pixels = rgba.read_bytes()
    assert tagged_rgba.read_bytes() == pixels
    reference = fitz.Pixmap(jpeg)
    assert (reference.width,reference.height,reference.n)==(1450,1450,3)
    assert len(pixels)==1450*1450*4 and pixels[3::4] == b"\xff"*(1450*1450)
    actual = bytearray(len(reference.samples))
    for channel in range(3):
        actual[channel::3] = pixels[channel::4]
    delta = array('B',(abs(a-b) for a,b in zip(actual,reference.samples,strict=True)))
    assert max(delta) == 0, 'authentic JPEG reconstruction differs from MuPDF'
    print(json.dumps({"meanAbsoluteDifference":round(sum(delta)/len(delta),6),"largestDifference":max(delta),
                      "changedChannels":sum(bool(x) for x in delta),"channels":len(delta),"jpegBytes":len(jpeg)}))
