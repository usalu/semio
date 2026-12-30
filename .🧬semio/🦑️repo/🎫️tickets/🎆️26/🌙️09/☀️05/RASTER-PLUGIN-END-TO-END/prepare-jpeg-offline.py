"""🧪️ Prepare a bounded offline crate for the native JPEG band draft."""
from pathlib import Path
import json

ticket = Path(__file__).parent
draft = ticket / "🗑️generated" / "jpeg-band-draft"
source = Path("/Users/ueli/.l/raster/o/3f08/c/p/.cache/w/6fae2defda/🧰️framework/🔨️modules")
jpeg = source / "🔲️pixels/📸️jpeg/📥️decode"
s = (draft / "decoder.rs").read_text()
paths = {
    "🎟️entropy.rs": draft / "entropy.rs",
    "🌱️birth.rs": jpeg / "🌱️birth.rs",
    "🖼️reservation.rs": jpeg / "🖼️reservation.rs",
    "📖️window.rs": jpeg / "📖️window.rs",
    "🏃️batch/🦀️.rs": draft / "batch.rs",
    "📐️idct/🦀️.rs": draft / "idct.rs",
}
for old, target in paths.items():
    assert target.is_file(), target
    a = '#[path="' + old + '"]'
    assert s.count(a) == 1, a
    s = s.replace(a, '#[path=' + json.dumps(str(target.resolve()), ensure_ascii=False) + ']')
(draft / "lib.rs").write_text(s)
raster = source / "🔲️pixels/🖼️image/🧱️raster/📦️packages/🦀️rust"
value = source / "🌱️value/📦️packages/🦀️rust"
for path in (raster, value):
    assert (path / "Cargo.toml").is_file(), path
manifest = '''[package]
name = "jpeg-band-offline"
version = "0.1.0"
edition = "2021"
[workspace]
[lib]
path = "lib.rs"
[dependencies]
semio-framework-pixels-raster = { path = RASTER }
semio-framework-value = { path = VALUE }
'''.replace("RASTER", json.dumps(str(raster), ensure_ascii=False)).replace("VALUE", json.dumps(str(value), ensure_ascii=False))
manifest += "\n[[bin]]\nname = \"jpeg-band-probe\"\npath = " + json.dumps(str((ticket / "jpeg-band-native-probe.rs").resolve()), ensure_ascii=False) + "\n"
(draft / "Cargo.toml").write_text(manifest)
print("Prepared independent offline manifest and source links.")
