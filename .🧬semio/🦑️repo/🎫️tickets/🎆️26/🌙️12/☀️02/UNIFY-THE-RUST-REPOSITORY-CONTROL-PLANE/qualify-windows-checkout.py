"""🪟 Cross-link the full Windows x64 Repo release from the exact held checkout."""
from pathlib import Path
import hashlib
import json
import os
import subprocess
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
from release_subject import identify
if len(sys.argv)!=3:
    raise SystemExit("Pass the sealed checkout and accepted macOS executable")
cut=Path(sys.argv[1]).resolve(strict=True)
candidate=Path(sys.argv[2]).resolve(strict=True)
subject=identify(candidate)
receipt=json.loads((cut/".snapshot.json").read_bytes())
digest=hashlib.sha256((cut/".snapshot.rows").read_bytes()).hexdigest()
assert cut.name==digest[:12] and digest==receipt["digest"]==subject["sourceDigest"]
lock=hashlib.sha256((cut/"Cargo.lock").read_bytes()).hexdigest()
assert lock==json.loads(candidate.with_name("release-source.json").read_bytes())["lock"]
workspace = Path(receipt["origin"]).resolve(strict=True)
assert cut.parent == workspace / ".cache/s"
work = workspace / ".cache/qualification" / cut.name / "windows"
work.mkdir(parents=True, exist_ok=True)
target = "x86_64-pc-windows-gnullvm"
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
llvm = generated / "windows-link/llvm-mingw-20261202-ucrt-macos-universal/bin"
linker = llvm / "x86_64-w64-mingw32-clang"
manifest = next(cut.glob("🧰*/🛍*/🦑*/🔨*/⌨️cli/📦*/🦀*rust/Cargo.toml"))
bun = next((Path.home() / "Library/Caches/semio/runtimes/bun").glob("*/bun"))
flags = "-C target-feature=+crt-static"
environment = dict(os.environ, CARGO_HOME=str(generated/"cargo-home"), CARGO_TARGET_DIR=str(work/"t"),
                   RUSTC=str(toolchain/"rustc"), CARGO_INCREMENTAL="0", SEMIO_BUILD_MODE="release",
                   SEMIO_WORKSPACE_ROOT=str(cut), SEMIO_TOOL_BUN=str(bun),
                   CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=str(linker),
                   CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_RUSTFLAGS=flags,
                   CC_x86_64_pc_windows_gnullvm=str(linker),
                   AR_x86_64_pc_windows_gnullvm=str(llvm/"llvm-ar"))
for override in ("CARGO_BUILD_BUILD_DIR", "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER"):
    environment.pop(override, None)
command = [toolchain/"cargo", "build", "--manifest-path", manifest, "--bin", "repo", "--target", target,
           "--jobs", "4", "--release", "--frozen", "--message-format", "json-render-diagnostics"]
with (generated/"routes"/(cut.name+"-windows-build.log")).open("wb") as output:
    result = subprocess.run(command, cwd=workspace.parent, env=environment, stdout=output, stderr=subprocess.STDOUT)
if result.returncode:
    sys.exit(result.returncode)
assert hashlib.sha256((cut/".snapshot.rows").read_bytes()).hexdigest() == digest
assert hashlib.sha256((cut/"Cargo.lock").read_bytes()).hexdigest() == lock
binary = work/"t"/target/"release/repo.exe"
record = {"cut": digest, "lock": lock, "target": target, "profile": "release", "binary": str(binary),
          "bytes": binary.stat().st_size, "sha256": hashlib.sha256(binary.read_bytes()).hexdigest()}
(generated/"routes"/(digest[:12]+"-windows-subject.json")).write_text(json.dumps(record)+"\n")
print(json.dumps(record))
