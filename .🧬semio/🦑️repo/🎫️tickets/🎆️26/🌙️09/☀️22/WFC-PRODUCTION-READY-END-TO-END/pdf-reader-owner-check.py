from pathlib import Path
import tomllib
root=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf")
diff=root/"🏅️standards/4️⃣1.4/🪆️subsets/🧱️base/🧬️schema/🔺️diff/📦️packages/🦀️rust/🪞️mirror/🦀️.rs"
reader=root/"🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/🪶️sqlite/📸️snapshot/🧰️reader/🦀️.rs"
users=[root/p for p in ("🏅️standards/4️⃣1.4/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/🦀️.rs","🏅️standards/4️⃣1.4/🪆️subsets/🗄️a/🧬️schema/📦️packages/🦀️rust/🦀️.rs","🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📦️packages/🦀️rust/🦀️.rs","🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs")]
name="semio_s_artifact_stdio_pdf_diff::standards::v1_7::subsets::base::io::sqlite::snapshot::reader"
text=diff.read_text();line=next((x for x in text.splitlines() if "🧰️reader/🦀️.rs" in x),None)
assert line, "reader must be mounted by production diff owner"
relative=line.split(chr(34))[1];assert (diff.parent/relative).resolve()==reader.resolve()
assert "pub mod reader;" in text
for path in users:
 s=path.read_text();assert "pub use "+name+";" in s, str(path)
 assert "semio_s_artifact_stdio_pdf_tests::standards::v1_7::subsets::base::io::sqlite::snapshot::reader" not in s
for manifest in (diff.parent.parent/"Cargo.toml",users[0].parent.parent/"Cargo.toml",users[1].parent/"Cargo.toml",users[2].parent/"Cargo.toml"):
 data=tomllib.loads(manifest.read_text()); deps=data.get("dependencies",{})
 if manifest != diff.parent.parent/"Cargo.toml": assert "semio-s-artifact-stdio-pdf-diff" in deps, str(manifest)
print("reader owner and four production reexports valid")
