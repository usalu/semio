"""Qualify live MCP source using exact production release dependencies and catalogue patterns."""

import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile


RUSTC = ["repo", "tools", "exec", "--light", "rustc", "--"]
CRATES = (
    "semio_framework_hash",
    "semio_framework_repo_build_catalogue",
    "semio_framework_repo_mcp_wire",
    "serde",
    "serde_json",
)


def extern(name, metadata):
    return [part for path in (metadata, metadata.with_suffix(".rlib")) for part in ("--extern", f"{name}={path}")]


def main():
    release, basis, validator = [Path(argument).resolve(strict=True) for argument in sys.argv[1:4]]
    ticket = Path(__file__).parent
    modules = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp")
    header = subprocess.check_output([*RUSTC, "-Zls=root", basis], encoding="utf-8")
    direct = {"semio_framework_schema_validator": validator}
    for name in CRATES:
        identity, = re.findall(rf"^\d+ ({name}-\S+) hash ", header, re.MULTILINE)
        direct[name], = release.glob(f"*/*/out/lib{identity}.rmeta")
    patterns, = (release / "semio-framework-repo-mcp").glob("*/out/build-patterns.rs")
    env = dict(os.environ, OUT_DIR=str(patterns.parent))
    with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated", prefix="plan-wire-") as directory:
        stage = Path(directory)
        for out in release.glob("*/*/out"):
            for artifact in out.iterdir():
                if artifact.suffix not in {".rmeta", ".rlib", ".dylib", ".so", ".dll"}:
                    continue
                link = stage / artifact.name
                if not link.exists():
                    try:
                        link.symlink_to(artifact)
                    except OSError:
                        shutil.copyfile(artifact, link)
        compile_mcp = [
            *RUSTC, "--edition=2021", "-L", f"dependency={stage}", "--crate-name", "semio_framework_repo_mcp",
            *(part for name, metadata in direct.items() for part in extern(name, metadata)), modules / "🦀️.rs",
        ]
        tests = stage / "mcp-tests"
        subprocess.run([*compile_mcp, "--test", "-o", tests], env=env, check=True)
        subprocess.run([tests, "build_surface::", "--nocapture"], check=True)
        library = stage / "libsemio_framework_repo_mcp.rlib"
        subprocess.run([*compile_mcp, "--crate-type=rlib", "-o", library], env=env, check=True)
        binary = stage / "mcp-plan"
        subprocess.run([
            *RUSTC, "--edition=2021", "-L", f"dependency={stage}",
            "--extern", f"semio_framework_repo_mcp={library}",
            ticket / "build-plan-mcp-probe.rs", "-o", binary,
        ], check=True)
        subprocess.run([
            sys.executable, ticket / "build-plan-mcp-e2e.py", binary, "--fixture-runner",
        ], check=True)


if __name__ == "__main__":
    main()
