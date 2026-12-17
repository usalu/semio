import json
from pathlib import Path
import subprocess
import sys
import tempfile

rustc = Path(sys.argv[1]).resolve(strict=True)
identity = Path(sys.argv[2]).resolve(strict=True)
framework = Path("🧰️framework/🔨️modules")
artifacts = Path(__file__).parent / "🗑️generated"
target = sys.argv[4] if len(sys.argv) > 4 else "x86_64-pc-windows-gnullvm"
linker = rustc.parent.parent / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
mode = sys.argv[3]
assert mode in ("metadata", "object", "link")
common = [rustc, "--edition=2021", "--target", target]
emission = ["--emit=metadata"] if mode == "metadata" else []
with tempfile.TemporaryDirectory(prefix="doctor-win-", dir=artifacts) as temporary:
    scratch = Path(temporary)
    suffix = "rmeta" if mode == "metadata" else "rlib"
    dependencies = {}
    for crate, source in (
        ("semio_framework_hash", framework / "🔏️hash/📦️packages/🦀️rust/🦀️.rs"),
        ("semio_framework_filesystem_workspace", framework / "📁️filesystem/📝️workspace/🦀️.rs"),
    ):
        output = scratch / f"lib{crate}.{suffix}"
        externs = [f"--extern={name}={path}" for name, path in dependencies.items()]
        subprocess.run([*common, "--crate-name", crate, "--crate-type=rlib",
                        *emission, *externs, source, "-o", output], check=True)
        dependencies[crate] = output
    driver = scratch / "driver.rs"
    driver.write_text(
        "#[path = " + json.dumps(str(identity), ensure_ascii=False) + "] mod identity;\n"
        "pub fn ready(path: &std::path::Path) -> bool { identity::root(path, \"fixed.dir\", \"m\").is_some() }\n"
        + ("fn main() { let path = std::env::args_os().nth(1).expect(\"partition path\");"
           "println!(\"{}\", ready(std::path::Path::new(&path))); }\n" if mode != "metadata" else ""),
        encoding="utf-8",
    )
    output = scratch / {"metadata": "probe.rmeta", "object": "probe.o", "link": "probe.exe"}[mode]
    flags = {
        "metadata": ["--crate-type=rlib", "--emit=metadata"],
        "object": ["--emit=obj"],
        "link": ["-Zunstable-options", "-Clinker-flavor=gnu-lld", f"-Clinker={linker}"],
    }[mode]
    subprocess.run([*common, *flags, "-L", f"dependency={scratch}", driver, "-o", output,
                    f"--extern=semio_framework_filesystem_workspace={dependencies['semio_framework_filesystem_workspace']}"],
                   check=True)
    assert output.stat().st_size > 0
    if mode == "link":
        assert output.read_bytes()[:2] == b"MZ"
    if mode == "object" and target.startswith("x86_64"):
        assert output.read_bytes()[:2] == b"\x64\x86"
    print(f"Native {target} partition identity probe ({mode}) verified")
