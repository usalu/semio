"""🐧️ Build the full Linux ARM64 release from the same immutable checkout as the macOS qualification."""
from pathlib import Path
import hashlib,json,os,subprocess,sys
ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
if len(sys.argv)!=3:
    raise SystemExit("Pass the sealed checkout and accepted macOS executable")
cut=Path(sys.argv[1]).resolve(strict=True)
from release_subject import identify
subject=identify(Path(sys.argv[2]))
receipt=json.loads((cut/".snapshot.json").read_bytes())
assert receipt["digest"]==subject["sourceDigest"]==hashlib.sha256((cut/".snapshot.rows").read_bytes()).hexdigest()
q=Path(receipt["origin"])
assert cut.parent==q/".cache/s" and cut.name==receipt["digest"][:12]
work=q/".cache/qualification"/cut.name/"linux"
work.mkdir(parents=True,exist_ok=True)
target="aarch64-unknown-linux-musl"
toolchain=Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker=generated/"linux-lease-cc"
manifest=next(cut.glob("🧰*/🛍*/🦑*/🔨*/⌨️cli/📦*/🦀*rust/Cargo.toml"))
bun=next((Path.home()/"Library/Caches/semio/runtimes/bun").glob("*/bun"))
env=dict(os.environ,CARGO_HOME=str(generated/"cargo-home"),CARGO_TARGET_DIR=str(work/"t"),RUSTC=str(toolchain/"bin/rustc"),
    SEMIO_BUILD_MODE="release",SEMIO_WORKSPACE_ROOT=str(cut),SEMIO_TOOL_BUN=str(bun),
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=str(linker),CC_aarch64_unknown_linux_musl=str(linker),
    AR_aarch64_unknown_linux_musl=str(toolchain/"lib/rustlib/aarch64-apple-darwin/bin/llvm-ar"),
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUSTFLAGS="-Clink-arg=-fuse-ld="+str(toolchain/"lib/rustlib/aarch64-apple-darwin/bin/gcc-ld/ld.lld"))
with (generated/"routes"/(cut.name+"-linux-build.log")).open("wb") as out:
    result=subprocess.run([toolchain/"bin/cargo","build","--manifest-path",manifest,"--bin","repo","--target",target,"--jobs",os.environ.get("SEMIO_QUALIFICATION_LINUX_JOBS","4"),"--release","--frozen"],cwd=q.parent,env=env,stdout=out,stderr=subprocess.STDOUT)
if result.returncode:sys.exit(result.returncode)
binary=work/"t"/target/"release/repo"
record=dict(root=str(cut),cut=receipt["digest"],target=target,binary=str(binary),bytes=binary.stat().st_size,sha256=hashlib.sha256(binary.read_bytes()).hexdigest())
(generated/"routes"/(cut.name+"-linux-subject.json")).write_text(json.dumps(record))
print(json.dumps(record))
