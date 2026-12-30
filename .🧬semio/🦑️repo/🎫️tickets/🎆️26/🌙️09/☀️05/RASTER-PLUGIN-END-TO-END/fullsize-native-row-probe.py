"""🧪️ Compile live native tile source offline with real hash and an unused DEFLATE stub."""
from pathlib import Path
import subprocess

ticket = Path(__file__).parent
out = ticket / "🗑️generated"
out.mkdir(exist_ok=True)
rustc = "/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
stub = out / "tile-deflate-stub.rs"
stub.write_text("pub fn deflate(bytes: &[u8]) -> Vec<u8> { bytes.to_vec() }\npub fn inflate(_: &[u8], _: usize) -> Result<Vec<u8>, ()> { Err(()) }\n")
def run(args):
    subprocess.run([rustc, "--edition=2021", "-Copt-level=2", "-A", "warnings", *map(str, args)], check=True)
hashlib = out / "libsemio_framework_hash.rlib"
deflatelib = out / "libsemio_framework_deflate.rlib"
tileslib = out / "libsemio_framework_pixels_tiles.rlib"
run(["--crate-type=rlib", "--crate-name=semio_framework_hash", "🧰️framework/🔨️modules/🔏️hash/🦀️.rs", "-o", hashlib])
run(["--crate-type=rlib", "--crate-name=semio_framework_deflate", stub, "-o", deflatelib])
run(["--crate-type=rlib", "--crate-name=semio_framework_pixels_tiles", "🧰️framework/🔨️modules/🔲️pixels/🧱️tiles/🦀️.rs", "--extern", f"semio_framework_hash={hashlib}", "--extern", f"semio_framework_deflate={deflatelib}", "-L", str(out), "-o", tileslib])
program = out / "fullsize-native-row-probe"
run([ticket / "fullsize-native-row-probe.rs", "--extern", f"semio_framework_pixels_tiles={tileslib}", "-L", str(out), "-o", program])
subprocess.run([str(program.resolve())], check=True)
