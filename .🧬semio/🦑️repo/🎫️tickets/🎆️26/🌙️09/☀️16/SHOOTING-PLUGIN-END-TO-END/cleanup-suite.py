"""🧪 Runs the line-cleanup kernel tests of both languages in isolation, without a workspace build."""

from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
root = next(parent for parent in ticket.parents if (parent / "Cargo.toml").exists())
projection = next(root.glob("*framework/*products/*os/*modules/*renderer/*engine/*elements/*IconRenderHost/*projection"))
typescript = next(root.glob("*framework/*modules/*ui/*targets/*react/*host-ports/*tests/*line-cleanup/🟦️.ts"))
output = ticket / "🗑️generated" / "cleanup-suite"
output.mkdir(parents=True, exist_ok=True)


def run(*arguments):
    result = subprocess.run([str(argument) for argument in arguments], cwd=root, check=False)
    if result.returncode:
        sys.exit(result.returncode)


def library(name):
    return next(
        (metadata, metadata.with_suffix(".rlib"))
        for metadata in sorted(root.glob(f".cache/b/**/build/{name}/*/out/lib{name}-*.rmeta"))
        if metadata.with_suffix(".rlib").is_file() and usable(name, metadata)
    )


def usable(name, metadata):
    probe = output / "probe.rs"
    probe.write_text(f"extern crate {name};\n", encoding="utf-8")
    return subprocess.run(
        ["rustc", "--edition=2021", "--crate-type=rlib", *links(metadata), f"--extern={name}={metadata}",
         f"--extern={name}={metadata.with_suffix('.rlib')}", str(probe), "-o", str(output / "probe.rlib")],
        capture_output=True, check=False).returncode == 0


def links(metadata):
    return [f"-Ldependency={directory}" for directory in metadata.parents[3].glob("*/*/out")]


metadata, archive = library("serde_json")
harness = output / "harness.rs"
harness.write_text(f'#![allow(dead_code)]\n#[path = "{(projection / "🧹️cleanup" / "🦀️.rs").as_posix()}"]\nmod cleanup;\n', encoding="utf-8")
binary = output / ("cleanup-tests.exe" if sys.platform == "win32" else "cleanup-tests")
run("rustc", "--edition=2021", "--test", "-O", *links(metadata), f"--extern=serde_json={metadata}", f"--extern=serde_json={archive}", harness, "-o", binary)
run(binary, "--test-threads=1", "--nocapture")
run("repo", "--language=en", "tools", "exec", "--light", "bun", "--", "test", "./" + typescript.relative_to(root).as_posix())
