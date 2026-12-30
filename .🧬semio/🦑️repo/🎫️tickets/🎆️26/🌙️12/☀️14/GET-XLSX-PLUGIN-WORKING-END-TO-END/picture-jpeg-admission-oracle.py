"""📸 Independently author JPEG cases with Pillow and check the actual XLSX admission source."""
import json
import subprocess
import sys
from io import BytesIO
from pathlib import Path
from PIL import Image, ImageCms

suite = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
viewer = Path(sys.argv[2])
output = Path(__file__).parent / "🗑️generated"
output.mkdir(exist_ok=True)
cases = []
for case in suite["cases"]:
    image = Image.new(case["mode"], case["size"], 17)
    options = {"progressive": case["progressive"]}
    if case["source"] == "exif":
        exif = Image.Exif()
        exif[274] = 6
        options["exif"] = exif
    elif case["source"] == "icc":
        options["icc_profile"] = ImageCms.ImageCmsProfile(ImageCms.createProfile("sRGB")).tobytes()
    binary = BytesIO()
    image.save(binary, format="JPEG", **options)
    original = binary.getvalue()
    decoded = Image.open(BytesIO(original))
    decoded.load()
    assert list(decoded.size) == case["size"] and decoded.mode == case["mode"]
    assert bool(decoded.info.get("progressive")) == case["progressive"]
    assert (b"\xff\xc2" in original) == case["progressive"]
    if case["source"] == "exif":
        assert decoded.getexif()[274] == 6 and b"Exif\0\0" in original
    if case["source"] == "icc":
        assert decoded.info.get("icc_profile") and b"ICC_PROFILE\0" in original
    data = original[:-2] if case["source"] == "truncated" else original
    path = output / f'preview-{case["id"]}.jpg'
    path.write_bytes(data)
    expected = "None" if case["expected"] is None else f'Some(({case["expected"][0]}, {case["expected"][1]}))'
    cases.append(f'assert_eq!(jpeg::jpeg_dimensions(&std::fs::read({json.dumps(str(path), ensure_ascii=False)}).unwrap()), {expected}, "{case["id"]}");')

source = (viewer / "picture-raster.rs").read_text(encoding="utf-8").split("\n", 1)[1]
probe = output / "picture-jpeg-admission.rs"
binary = output / "picture-jpeg-admission"
probe.write_text("mod jpeg {\n" + source + "\n}\nfn main() {\n" + "\n".join(cases) + "\n}\n", encoding="utf-8")
rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
subprocess.run([rustc, "--edition=2024", "-Awarnings", "-o", binary, probe], check=True)
subprocess.run([binary], check=True)
print(f'{len(cases)} independent Pillow and live JPEG admission cases passed')
