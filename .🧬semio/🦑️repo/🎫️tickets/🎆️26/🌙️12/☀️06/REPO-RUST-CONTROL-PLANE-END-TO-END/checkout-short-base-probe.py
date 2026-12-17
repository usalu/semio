"""Link the checkout short-parent test against exact release dependencies."""

from argparse import ArgumentParser
import os
from pathlib import Path
import subprocess
import sys
import tempfile


def main():
    parser = ArgumentParser()
    parser.add_argument("release", type=Path)
    parser.add_argument("--rustc", type=Path)
    parser.add_argument("--sdk", type=Path)
    args, linker = parser.parse_known_args()
    release = args.release.resolve(strict=True)
    compiler = ["repo", "tools", "exec", "--light", "rustc", "--"]
    if args.rustc:
        compiler = ["repo", "capacity", "run", "--memory=384", "--language=en", "--", args.rustc.resolve(strict=True)]
    env = dict(os.environ)
    if args.sdk:
        env["SDKROOT"] = str(args.sdk.resolve(strict=True))
    artifact_names = {}
    for package, name in (("semio-framework-hash", "semio_framework_hash"), ("serde_json", "serde_json")):
        candidates = [
            path for path in (release / package).glob(f"*/out/lib{name}-*.rmeta")
            if path.name == f"lib{name}-{path.parents[1].name}.rmeta" and path.with_suffix(".rlib").is_file()
        ]
        candidate = min(candidates, key=lambda path: (path.stat().st_mtime_ns, path.name))
        artifact_names[name] = candidate.parents[1].name
    module = Path("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🧪️tests")
    expected = subprocess.check_output([
        sys.executable, "-I", module / "🐍️.py", module / "🧫️fixtures/🔣️.json",
    ])
    root = Path(__file__).parent / "🗑️generated"
    with tempfile.TemporaryDirectory(dir=root, prefix="short-base-") as directory:
        stage = Path(directory)
        for out in release.glob("*/*/out"):
            for artifact in out.iterdir():
                if artifact.suffix not in {".rmeta", ".rlib", ".dylib", ".so", ".dll"}:
                    continue
                link = stage / artifact.name
                if not link.exists():
                    link.symlink_to(artifact)
        extern = [part for name, fingerprint in artifact_names.items()
                  for suffix in ("rmeta", "rlib")
                  for part in ("--extern", f"{name}={stage}/lib{name}-{fingerprint}.{suffix}")]
        binary = stage / "short-base"
        subprocess.run([
            *compiler, "--edition=2021", "--test", "--crate-name", "checkout_short_base",
            "-L", f"dependency={stage}", *extern, *linker, module / "🦀️.rs", "-o", binary,
        ], env=env, check=True)
        subprocess.run([binary, "--nocapture"], input=expected, check=True)


if __name__ == "__main__":
    main()
