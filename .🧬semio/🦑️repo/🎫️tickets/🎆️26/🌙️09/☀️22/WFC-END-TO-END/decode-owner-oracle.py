import os
import tomllib
from pathlib import Path

root = Path.cwd()
dsl = root / "🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned"
loan = root / "🧰️framework/🔨️modules/🌱️value/🛬️decode/♻️retirement/🔁️loan/📦️packages/🦀️rust"
manifest = tomllib.loads((dsl / "📦️packages/🦀️rust/Cargo.toml").read_text())
loan_manifest = tomllib.loads((loan / "Cargo.toml").read_text())
assert loan_manifest["package"]["name"] == "semio-framework-value-native-decoding-loan"
assert (loan / loan_manifest["lib"]["path"]).resolve() == (root / "🧰️framework/🔨️modules/🌱️value/🛬️decode/♻️retirement/🦀️.rs").resolve()
dep = manifest["dependencies"]["semio-framework-value-native-decoding-loan"]["path"]
assert (dsl / "📦️packages/🦀️rust" / dep).resolve() == loan.resolve()
assert "pub use semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl;" in (dsl / "🦀️.rs").read_text()
for path in dsl.rglob("*.rs"):
    assert "native_owned::native_decoding::NativeRetirementDecodeControl" not in path.read_text(), path
os_source = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/📸️native-snapshot/🫴️receiving/🦀️.rs"
assert "native_owned::native_decoding::NativeRetirementDecodeControl" not in os_source.read_text()
assert "semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl" in os_source.read_text()
text_io = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io"
text_manifest = tomllib.loads((text_io / "📦️packages/🦀️rust/Cargo.toml").read_text())
text_dep = text_manifest["dependencies"]["semio-framework-value-native-decoding-loan"]["path"]
assert (text_io / "📦️packages/🦀️rust" / text_dep).resolve() == loan.resolve()
assert "semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl" in (text_io / "🦀️.rs").read_text()
assert "semio_framework_value::native_decoding::NativeRetirementDecodeControl" not in (text_io / "🦀️.rs").read_text()
checked = 0
locks = [root / "Cargo.lock", root / "✏️s/Cargo.lock", root / "🧰️framework/Cargo.lock", *(root / "✏️s/🔌️plugins/🀄️wfc").rglob("Cargo.lock")]
for lock in locks:
    data = tomllib.loads(lock.read_text())
    packages = data.get("package", [])
    for package in packages:
        if package["name"] == "semio-framework-dsl-record-receiving-owned":
            assert "semio-framework-value-native-decoding-loan" in package.get("dependencies", []), lock
            assert any(row["name"] == "semio-framework-value-native-decoding-loan" for row in packages), lock
            checked += 1
assert checked > 0
print("validated canonical loan identity, source imports and", checked, "workspace locks with Python tomllib")
