"""🦀 Check the exact native producer crate against matching cached dependencies."""
from pathlib import Path
import os
import subprocess
import sys
import tempfile

build = Path(sys.argv[1]).resolve()
source = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🏭️native-producer/🦀️.rs").resolve()
paths = ["-Ldependency=" + str(p) for p in sorted(build.glob("*/*/out")) if p.is_dir()]
for name in ("semio-framework-hash", "semio-framework-toml-syntax", "serde_json"):
    crate = name.replace("-", "_")
    candidates = [p for p in (build / name).glob(f"*/out/lib{crate}-*.rmeta") if p.stem.rsplit("-", 1)[-1] == p.parent.parent.name]
    if len(candidates) != 1:
        raise SystemExit(f"Matching dependency unavailable for {name}")
    paths.append(f"--extern={crate}={candidates[0]}")
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
try:
    with tempfile.TemporaryDirectory(prefix="producer-", dir=generated) as scratch:
        response = Path(scratch) / "rustc-args"
        flags = ["--edition=2021", "--crate-name=semio_framework_repo_graph_producer", "--crate-type=rlib",
                 "--emit=metadata", "-o", str(Path(scratch) / "producer.rmeta"), str(source), *paths]
        response.write_text("\n".join(flags) + "\n", encoding="utf-8")
        args = ["repo", "tools", "exec", "--light", "rustup", "--", "run", "nightly-2026-07-20", "rustc", "@" + str(response)]
        raise SystemExit(subprocess.run(args, check=False,
            env={**os.environ, "CARGO_PKG_VERSION": "0.1.0", "TMPDIR": scratch, "TMP": scratch, "TEMP": scratch}).returncode)
finally:
    try:
        generated.rmdir()
    except OSError:
        pass
