"""🧪️ Verify the real bounded DEFLATE decoder with independent RFC1951 streams."""

import subprocess
import sys
import tempfile
from pathlib import Path


def main():
    """📦️ Build the original decoder files without loading the complete document workspace."""
    field = Path(__file__).parent
    generated = field / "🗑️generated"
    generated.mkdir(exist_ok=True)
    windows = sys.platform == "win32"
    library_extension = ".dll" if windows else ".dylib" if sys.platform == "darwin" else ".so"
    prefix = "" if windows else "lib"
    with tempfile.TemporaryDirectory(prefix="block-zip-", dir=generated) as output:
        directory = Path(output)
        shim = directory / f"{prefix}value_derive{library_extension}"
        binary = directory / ("decode.exe" if windows else "decode")
        rustc = ["rustc", "--edition=2024"]
        subprocess.run([*rustc, "--crate-name", "value_derive", "--crate-type=proc-macro", str(field / "🧪️zip-derive.rs"), "-o", str(shim)], check=True)
        subprocess.run([*rustc, "--crate-name", "block_zip_decoder_law", "--extern", f"value_derive={shim}", str(field / "🧪️zip-inflate.rs"), "-o", str(binary)], check=True)
        subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", str(field / "🧪️block3d-zip.mjs"), str(binary), str(generated)], check=True)


if __name__ == "__main__":
    main()
