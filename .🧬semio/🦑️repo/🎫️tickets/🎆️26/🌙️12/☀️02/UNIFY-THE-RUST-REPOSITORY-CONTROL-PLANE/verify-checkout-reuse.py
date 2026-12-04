"""🧪 Run checkout tests and benchmark the registered release capture boundary."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
checkout = Path(os.environ["SEMIO_QUALIFICATION_SOURCE_CUT"]) if "SEMIO_QUALIFICATION_SOURCE_CUT" in os.environ else next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
owner = Path("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot")
repo, tool_root, volume, dependencies = map(Path, sys.argv[1:5])
mode = sys.argv[5]
entry = owner / "🧪️tests/🟦️.ts" if mode == "test" else Path("measure-warm-checkout.ts")
pattern = re.compile(r"""(?:\bfrom\s*|\bimport\s*(?:\(\s*)?|\brequire\(\s*|\bnew URL\(\s*)["'](\.{1,2}/[^"'\r\n]+)["']""")
starts = [owner / "🟦️.ts"]
if mode == "test":
    starts += [entry, *[path.relative_to(checkout) for path in (checkout / entry.parent).glob("*.py")]]
else:
    starts += [Path(name) for name in (
        "🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts",
        "🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/checkout.ts",
        "🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️schema/🧬️generation.json",
        "🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️schema/🔣️.json",
    )]

with tempfile.TemporaryDirectory(prefix="wr-", dir=volume) as scratch:
    physical = Path(scratch)
    (physical / "node_modules").symlink_to(dependencies.resolve(strict=True), target_is_directory=True)
    starts += [Path(name) for name in ("package.json", "📋️project.json", "MODULE.bazel",
        "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json") if (checkout / name).is_file()]
    remaining = [checkout / path for path in starts]
    witness = {}
    while remaining:
        source = remaining.pop().resolve(strict=True)
        name = source.relative_to(checkout)
        if name in witness:
            continue
        data = source.read_bytes()
        destination = physical / name
        assert len(str(destination)) <= 256, destination
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_bytes(data)
        witness[name] = hashlib.sha256(data).hexdigest()
        if source.suffix in (".ts", ".mjs", ".js"):
            remaining.extend(child for path in pattern.findall(data.decode())
                             if (child := source.parent / path).is_file())
    assert all(hashlib.sha256((checkout / name).read_bytes()).hexdigest() == digest for name, digest in witness.items())
    environment = dict(os.environ, SEMIO_TOOL_PYTHON=sys.executable)
    if mode == "test":
        args = ["test", "--timeout", "120000", physical / entry, *sys.argv[6:]]
    else:
        shutil.copyfile(ticket / entry, physical / entry)
        if mode in ("small", "worker", "small-verified"):
            live, state = physical / "live", physical / "state"
            source = live / "🧰️framework" / "src"
            source.mkdir(parents=True)
            (source / "main.rs").write_text("fn main() {}\n")
            (source / "alias").symlink_to("main.rs")
        else:
            live, state = map(Path, sys.argv[6:8])
            if mode != "existing" or sys.platform != "darwin":
                assert os.statvfs(state.parent).f_bavail * os.statvfs(state.parent).f_frsize >= 12*1024**3
        args = [physical / entry, live, state, "unsupported" if mode == "small" else mode,
                *(sys.argv[6:8] if mode == "worker" else sys.argv[8:] if mode in ("existing", "install") else ())]
        if private_home := os.environ.get("SEMIO_QUALIFICATION_HOME"):
            environment.update(HOME=private_home, USERPROFILE=private_home)
    print(json.dumps({"materialFiles": len(witness), "ownerSha256": witness[owner / "🟦️.ts"], "physical": str(physical)}), flush=True)
    argv = [repo, "--repo", tool_root, "--lang=en", "tools", "exec", "--light", "bun", "--", *args]
    if mode == "existing" and sys.platform == "darwin":
        base = (state / "s").resolve(strict=True)
        path = str(base).replace(".", r"\.")
        rules = "(version 1) (allow default) " + (
            f'(deny file-write* (regex #"^{path}/\\.t[0-9]+-" '
            f'#"^{path}/[0-9a-f]{{12}}(/|$)"))')
        sandbox = ["/usr/bin/sandbox-exec", "-p", rules]
        check = (
            "import errno,os,sys; p=sys.argv[1];\n"
            "try: os.mkdir(p)\n"
            "except PermissionError as e: assert e.errno in (errno.EPERM, errno.EACCES)\n"
            "else: os.rmdir(p); raise RuntimeError('stage creation permitted')"
        )
        subprocess.run([*sandbox, sys.executable, "-c", check, base / f".t{os.getpid()}-proof"], check=True, timeout=5)
        print(json.dumps({"custody": "sandbox read-only published roots; new copy stages denied", "root": str(base)}), flush=True)
        argv = [*sandbox, *argv]
    result = subprocess.run(argv, cwd=physical, env=environment, timeout=900)
    sys.exit(result.returncode)
