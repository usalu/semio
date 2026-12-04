"""🐧 Cross-build the maintained queued lease witness for the Linux guest."""
import os, subprocess, sys
from pathlib import Path
ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
toolchain=Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
env=dict(os.environ,SEMIO_CROSS_CARGO=str(toolchain/"bin/cargo"),SEMIO_TICKET_TARGET="linux-queue-interop",CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=str(generated/"linux-lease-cc"),RUSTFLAGS="-C link-arg=-fuse-ld="+str(toolchain/"lib/rustlib/aarch64-apple-darwin/bin/gcc-ld/ld.lld"),CC_aarch64_unknown_linux_musl=str(generated/"linux-lease-cc"),AR_aarch64_unknown_linux_musl=str(toolchain/"lib/rustlib/aarch64-apple-darwin/bin/llvm-ar"))
raise SystemExit(subprocess.call([sys.executable,str(ticket/"verify-native.py"),"linux-queue-interop","build","--locked","--target","aarch64-unknown-linux-musl","-p","semio-framework-process-lease-transaction","--example","lease-reader-interop"],env=env))
