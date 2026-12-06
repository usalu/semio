"""🧪 Exercise shared Cargo intermediates and separate Linux artifacts across two source roots."""

import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
workspace=next(path for path in ticket.parents if (path/"Cargo.toml").is_file())
toolchain=Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
cargo=toolchain/"bin/cargo"
target="aarch64-unknown-linux-musl"
linker=generated/"linux-lease-cc"
common=dict(os.environ,CARGO_HOME=str(generated/"cargo-home"),RUSTC=str(toolchain/"bin/rustc"),
    RUSTC_WRAPPER="",RUSTC_WORKSPACE_WRAPPER="",CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=str(linker),
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUSTFLAGS="-Clink-arg=-fuse-ld="+str(toolchain/"lib/rustlib/aarch64-apple-darwin/bin/gcc-ld/ld.lld"))
common.pop("CARGO_ENCODED_RUSTFLAGS",None)
common.pop("RUSTFLAGS",None)
with tempfile.TemporaryDirectory(prefix="lr-cache-",dir=generated) as scratch:
    root=Path(scratch)
    env={**common,"CARGO_TARGET_DIR":str(root/"cargo")}
    observed=[]
    outputs=[]
    for text in ("source-alpha","source-beta"):
        cut=root/text
        cut.mkdir()
        (cut/"src").mkdir()
        (cut/"Cargo.toml").write_text("""[package]
name = "qualification-cache-probe"
version = "0.1.0"
edition = "2021"
[dependencies]
itoa = "=1.0.18"

[workspace]
""")
        (cut/"src/main.rs").write_text(f'fn main() {{ println!("{{}} {{}}", "{text}", itoa::Buffer::new().format(std::process::id())); }}\n')
        manifest=cut/"Cargo.toml"
        subprocess.run([cargo,"generate-lockfile","--offline","--manifest-path",manifest],cwd=workspace.parent,env=env,check=True)
        output=cut/"elf"
        start=time.monotonic()
        result=subprocess.run([cargo,"-Z","unstable-options","build","--manifest-path",manifest,"--target",target,
            "--release","--frozen","--artifact-dir",output,"--jobs","1","--verbose"],
            cwd=workspace.parent,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,check=True)
        binary=output/"qualification-cache-probe"
        body=binary.read_bytes()
        assert body.startswith(b"\x7fELF\x02\x01") and int.from_bytes(body[18:20],"little")==183
        assert text.encode() in body
        outputs.append(binary)
        observed.append({"source":text,"sha256":hashlib.sha256(body).hexdigest(),
            "milliseconds":round((time.monotonic()-start)*1000),
            "compiled": "Compiling itoa v1.0.18" in result.stdout,
            "reused": "Fresh itoa v1.0.18" in result.stdout})
    assert observed[0]["compiled"] and observed[1]["reused"]
    assert observed[0]["sha256"]!=observed[1]["sha256"]
    assert hashlib.sha256(outputs[0].read_bytes()).hexdigest()==observed[0]["sha256"]
    assert (root/"source-alpha/Cargo.lock").read_bytes()==(root/"source-beta/Cargo.lock").read_bytes()
    print(json.dumps(observed))
