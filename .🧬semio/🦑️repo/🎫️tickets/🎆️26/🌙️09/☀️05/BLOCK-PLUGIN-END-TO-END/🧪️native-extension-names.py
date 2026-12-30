from pathlib import Path
import json
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
root = next(p for p in ticket.parents if (p / "🧰️framework").is_dir())
base = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧰️native-extension-store"
source = (base / "🦀️.rs").read_text()
function = source[source.index("pub fn directory_name_is_plain("):source.index("#[doc(hidden)]\npub fn valid_digest(")]
rows = json.loads((base / "🧪️names.json").read_text())
cases = ",".join("(" + json.dumps(row["name"], ensure_ascii=False) + "," + str(row["valid"]).lower() + ")" for row in rows)
code = function + "\nfn main(){ for (name,valid) in [" + cases + "] { assert_eq!(directory_name_is_plain(name),valid,\"{}\",name); } }\n"
rustc = next(iter(Path.home().glob(".rustup/toolchains/nightly*/bin/rustc*")))
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as temp:
    source = Path(temp) / "test.rs"
    binary = Path(temp) / "test"
    source.write_text(code)
    subprocess.run([str(rustc), "--edition=2021", str(source), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print("production extension directory guard passed neutral cases")
