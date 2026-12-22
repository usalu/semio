"""🧪️ Compiles only the raster compositor and its laws against cached crates, without cargo."""
from pathlib import Path
import subprocess
import sys

out = Path(__file__).resolve().parent / "🗑️generated" / "raster-build"
out.mkdir(parents=True, exist_ok=True)
root = next(parent for parent in out.parents if (parent / "AGENTS.md").is_file())
rustc = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
module = next(root.glob("🧰️framework/🛍️products/💻️os/🔨️modules/*renderer/*engine/*elements/*IconRenderHost/*targets/*wgpu/*export/*raster/🦀️.rs"))
harness = out / "harness.rs"
harness.write_text(f'#![allow(dead_code)]\n#[path = "{module}"]\nmod raster;\n', encoding="utf-8")
names = {"serde_json": "serde_json", "resvg": "resvg", "usvg": "usvg", "tiny-skia": "tiny_skia"}
for cache in sorted((root / ".cache/b/r/m/u/l").glob("*/debug/build")):
    links = [f"-Ldependency={path}" for path in cache.glob("*/*/out")]
    externs = []
    for package, crate in names.items():
        found = sorted(cache.glob(f"{package}/*/out/lib{crate}-*.rlib"))
        if not found:
            break
        externs.append([[f"--extern={crate}={file}" for file in (path.with_suffix(".rmeta"), path) if file.is_file()] for path in found])
    if len(externs) != len(names):
        continue
    binary = out / "raster-tests"
    attempts = [[]]
    for candidates in externs:
        attempts = [chosen + candidate for chosen in attempts for candidate in candidates]
    failure = ""
    for chosen in attempts:
        build = subprocess.run([rustc, "--edition=2021", "-O", "--test", "--crate-name=raster", *links, *chosen, harness, "-o", binary], capture_output=True, text=True)
        if build.returncode == 0:
            print(f"compiled against {cache.relative_to(root)}")
            print(build.stderr[:4000])
            sys.exit(subprocess.run([binary, *sys.argv[1:]]).returncode)
        failure = build.stderr
    print(f"{cache.relative_to(root)}: {failure[:3000]}")
sys.exit("no cached crate set compiled the raster module")
