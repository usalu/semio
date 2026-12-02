"""🧪 Compile the current editor fixtures against one identified Cargo dependency capture."""

import hashlib
import os
from pathlib import Path
import shlex
import subprocess
import sys


UNIT = "semio_s_artifact_draw_drawing_editor_tests"
TOOLCHAIN = "9f36de775bc636c8e88c31a173c2bcb6995956a0"
SUITE = Path("🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests")
SOURCES = {
    SUITE / "🔬️archive-load/🦀️.rs": "eb887e96f62743518d8ecf10f6b65b8e7935b47a6c6064214077fd0fc1551efd",
    SUITE / "🔬️unit/🖼️canvas-laws/🦀️.rs": "2be7c4e17ba7e1a2b99a350f104400d9a2d0fe6c6073a86e53b867cc9da9419d",
    SUITE / "🔬️unit/🪟️window-laws/🦀️.rs": "41c85fb9d9dc6f2071b6f92ee7521798365d8c62c6d5f3a802449afc376e8c86",
}
RELOCATED = {
    Path("prototype/build/serde/1548c177c0144f93/out"),
    Path("prototype/build/serde_core/db37172450b87b6c/out"),
    Path("prototype/build/serde_json/7f7d76634ddeef78/out"),
    Path("prototype/build/serde_json/7f7d76634ddeef78/out/libserde_json-7f7d76634ddeef78.rlib"),
    Path("prototype/build/serde_json/7f7d76634ddeef78/out/libserde_json-7f7d76634ddeef78.rmeta"),
}


def invocation(log):
    """📋 Recover the exact failed test unit's compiler argument list."""
    with log.open() as stream:
        line = next(line for line in stream if "process didn't exit successfully:" in line and f"--crate-name {UNIT} " in line)
    command = shlex.split(line[line.index("`") + 1:line.rindex("`")])
    if command[1:4] != ["rustc", "--crate-name", UNIT] or "--test" not in command:
        raise ValueError("unexpected Cargo test unit")
    return command[2:]


def observe(paths):
    """📍 Reject vanished inputs and keep their identities across compilation."""
    records = {}
    for path in paths:
        stat = path.stat()
        records[path] = (stat.st_dev, stat.st_ino, stat.st_size, stat.st_mtime_ns)
    return records


def verify_sources():
    """🔎 Require the three corrected fixture sources."""
    for path, digest in SOURCES.items():
        if hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            raise ValueError(f"fixture changed: {path}")


def main():
    """🧾 Execute the matching registered rustc with independent output custody."""
    log, output = (Path(arg).resolve() for arg in sys.argv[1:])
    args = invocation(log)
    lane = Path(args[args.index("--out-dir") + 1]).parents[4]
    if lane.name != "p7aa1f3" or not all(path.exists() for path in SOURCES):
        raise ValueError("unexpected captured lane or working directory")
    inputs = set()
    for index, flag in enumerate(args[:-1]):
        if flag not in ("--extern", "-L"):
            continue
        name, raw = args[index + 1].split("=", 1)
        path = Path(raw)
        relative = path.relative_to(lane)
        if not path.exists() and relative in RELOCATED:
            path = lane.with_name("p905281") / relative
            args[index + 1] = f"{name}={path}"
        inputs.add(path)
    verify_sources()
    before = observe(inputs)
    manifest = (SUITE / "🥣️companion/📦️packages/🦀️rust").resolve()
    env = {**os.environ, "CARGO_MANIFEST_DIR": str(manifest), "CARGO_PKG_NAME": UNIT.replace("_", "-"), "CARGO_PKG_VERSION": "0.1.0"}
    repo = ["repo", "tools", "exec", "rustc", "--"]
    version = subprocess.run([*repo, "-vV"], env=env, check=True, text=True, capture_output=True)
    if f"commit-hash: {TOOLCHAIN}" not in version.stdout:
        raise ValueError("the registered rustc differs from Cargo's capture")
    out = args.index("--out-dir")
    args[out:out + 2] = ["-o", str(output)]
    replacements = {"--emit=dep-info,link": "--emit=link", "threads=0": "threads=1"}
    args = [replacements.get(arg, arg) for arg in args if not arg.startswith(("--error-format=", "--json="))]
    response = output.with_suffix(".args")
    if any("\n" in arg or "\r" in arg for arg in args):
        raise ValueError("response file requires one compiler argument per line")
    response.write_text("\n".join(args) + "\n")
    print(f"compiler {TOOLCHAIN}; {len(before)} captured input paths", flush=True)
    subprocess.run([*repo, f"@{response}"], env=env, check=True)
    verify_sources()
    if observe(inputs) != before:
        raise ValueError("a captured compiler input changed during replay")


if __name__ == "__main__":
    main()
