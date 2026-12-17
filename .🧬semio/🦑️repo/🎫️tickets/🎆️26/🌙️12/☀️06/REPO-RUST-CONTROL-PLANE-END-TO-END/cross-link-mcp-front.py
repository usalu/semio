"""🧪️ Link the exact retained dependency-free MCP front test binary for two targets."""

from argparse import ArgumentParser
from hashlib import file_digest
from json import dumps
from pathlib import Path
from struct import unpack_from
from subprocess import run
from tempfile import TemporaryDirectory

targets = ("aarch64-unknown-linux-musl", "x86_64-pc-windows-gnullvm")
parser = ArgumentParser()
parser.add_argument("source", type=lambda p: Path(p).resolve(strict=True))
parser.add_argument("compiler", type=lambda p: Path(p).resolve(strict=True))
parser.add_argument("--target", choices=targets, action="append")
args = parser.parse_args()
module = args.source / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🛡️front/🦀️.rs"
runtime = args.compiler.parent.parent / "lib/rustlib/aarch64-apple-darwin/bin"
linker = (runtime / "rust-lld").resolve(strict=True)
failed = False
with TemporaryDirectory(prefix="platform-", dir=Path(__file__).parent / "🗑️generated") as scratch:
    for target in args.target or targets:
        output = Path(scratch) / ("front.exe" if "windows" in target else "front")
        result = run([
            args.compiler, "--target", target, "--edition=2021", "--crate-name", "repo_mcp_front",
            "--test", "-Z", "unstable-options", "-C", "linker=" + str(linker), "-C", "linker-flavor=gnu-lld",
            "-C", "link-self-contained=yes", "-o", output, module,
        ], check=False)
        if result.returncode:
            failed = True
            print(dumps({"target": target, "status": result.returncode}), flush=True)
            continue
        with output.open("rb") as binary:
            headers = binary.read(4096)
            binary.seek(0)
            digest = file_digest(binary, "sha256").hexdigest()
        if "windows" in target:
            offset, = unpack_from("<I", headers, 0x3c)
            assert headers[:2] == b"MZ" and headers[offset:offset+4] == b"PE\0\0"
            assert unpack_from("<H", headers, offset+4) == (0x8664,)
            assert unpack_from("<H", headers, offset+24) == (0x20b,)
        else:
            assert headers[:6] == b"\x7fELF\x02\x01"
            assert unpack_from("<H", headers, 18) == (183,)
            assert unpack_from("<H", headers, 16)[0] in (2, 3)
        print(dumps({"target": target, "status": result.returncode, "sha256": digest,
                     "bytes": output.stat().st_size}), flush=True)
raise SystemExit(int(failed))
