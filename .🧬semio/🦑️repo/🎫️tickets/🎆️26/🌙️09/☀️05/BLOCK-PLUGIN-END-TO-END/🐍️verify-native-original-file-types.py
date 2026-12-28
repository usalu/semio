"""🧪 Checks native original-media classification against Python's MIME database."""
import json
import mimetypes
from pathlib import Path
import subprocess

ticket = Path(__file__).parent
source = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🎨️theme-file-import-and-accessibility/🎞️original-picker.rs").read_text()
cases = json.loads((ticket / "🧪️native-original-file-types.json").read_text())
assert "fn original_media_extensions(" in source, "native picker ignores the declared accept filter"
assert "fn original_media_mime(" in source, "native picker hardcodes the delivered MIME"
start = source.index("const ORIGINAL_IMAGE_TYPES:")
end = source.index("/// 🧾 Projects accepted bytes")
actual = source[start:end]
assert "original_media_extensions(accept)" in source
assert "original_media_mime(&name, accept)" in actual
assert "File::open(path)" in actual
def rust(value):
    return json.dumps(value, ensure_ascii=False)
body = []
for index, case in enumerate(cases):
    mime = mimetypes.guess_type(case["name"].lower())[0] or "application/octet-stream"
    accepts = case["accept"].split(",")
    allowed = any(a == mime or a == "image/*" and mime.startswith("image/") or
                  a == Path(case["name"]).suffix.lower() for a in accepts)
    assert case["mime"] == (mime if allowed else None), case
    expected = "None" if case["mime"] is None else f"Some({rust(case['mime'])})"
    extensions = ", ".join(map(rust, case["extensions"]))
    body.append(f"assert_eq!(original_media_extensions({rust(case['accept'])}), vec![{extensions}]);")
    body.append(f"assert_eq!(original_media_mime({rust(case['name'])}, {rust(case['accept'])}), {expected});")
    path = ticket / "🗑️generated" / "native-original-types" / str(index) / case["name"]
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(bytes.fromhex("000a80ff"))
    opening = f"open_original_media(Path::new({rust(str(path))}), {rust(case['accept'])})"
    if case["mime"]:
        body.append("{" + f"let (mut file, name, mime, extent) = {opening}.unwrap();")
        body.append(f"assert_eq!((name.as_str(), mime, extent), ({rust(case['name'])}, {rust(case['mime'])}, 4));")
        body.append("let mut data = [0; 4]; std::io::Read::read_exact(&mut file, &mut data).unwrap();")
        body.append("assert_eq!(data, [0, 10, 128, 255]); }")
    else:
        body.append(f"assert_eq!({opening}.unwrap_err(), \"original-media.file-type\");")

scratch = ticket / "🗑️generated"
scratch.mkdir(exist_ok=True)
harness = scratch / "native-original-file-types.rs"
binary = scratch / "native-original-file-types"
harness.write_text("use std::{fs::File, path::Path};\n" + actual + "\nfn main() {\n" + "\n".join(body) + "\n}")
subprocess.run(["rustc", "--edition=2021", str(harness), "-o", str(binary)], check=True)
subprocess.run([str(binary)], check=True)
print(f"{len(cases)} Rust original-media cases agree with Python's MIME database")
