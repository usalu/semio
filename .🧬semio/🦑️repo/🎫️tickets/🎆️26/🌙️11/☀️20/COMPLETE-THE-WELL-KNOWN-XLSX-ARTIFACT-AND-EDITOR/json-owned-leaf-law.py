"""Check the exact inline retirement constructor's two compile-time cases."""
from pathlib import Path
import os
import subprocess
import tomllib

stage = Path(__file__).parent / "🗑️generated/json-owned-leaf"
source = (stage / "retirement.rs").read_text()
declaration = source[source.index("pub struct Leaf<"):source.index("#[cfg(test)]", source.index("pub struct Leaf<"))]
constructor = source[source.index("pub fn leaf<T:"):source.index("#[macro_export]", source.index("pub fn leaf<T:"))]
projection = next(line for line in source.splitlines() if "pub fn value(&self) -> Option<T>" in line)
channel = tomllib.loads(Path("rust-toolchain.toml").read_text())["toolchain"]["channel"]
rustc_name = "rustc.exe" if os.name == "nt" else "rustc"
rustc = next((Path.home() / ".rustup" / "toolchains").glob(channel + "*/bin/" + rustc_name))
exe = stage / ("check.exe" if os.name == "nt" else "check")
common = declaration + constructor + "impl<T: Send + 'static> Leaf<T> {" + projection + "}"
cases = {
    "owned": ("struct Unique { ordinal: usize } fn main() { let owned = leaf(Unique { ordinal: 71 }); "
        "assert_eq!(owned.value.unwrap().ordinal, 71); assert_eq!(leaf(7).value(), Some(7)); }", None),
    "resource": ("fn main() { let _ = leaf(String::from(\"owned allocation\")); }", "retirement leaves must have no destructor"),
    "copy": ("struct Unique { ordinal: usize } fn copy<T: Copy>() {} fn main() { copy::<Unique>() }", "Unique: Copy"),
}
for name, (body, expected_error) in cases.items():
    test = stage / (name + ".rs")
    test.write_text(common + body)
    compile = subprocess.run([str(rustc), "--edition=2021", str(test), "-o", str(exe)], text=True, capture_output=True)
    if expected_error is None:
        assert compile.returncode == 0, compile.stderr
        subprocess.run([str(exe.resolve())], check=True)
    else:
        assert compile.returncode != 0 and expected_error in compile.stderr, compile.stderr
    print(name, "passed")
