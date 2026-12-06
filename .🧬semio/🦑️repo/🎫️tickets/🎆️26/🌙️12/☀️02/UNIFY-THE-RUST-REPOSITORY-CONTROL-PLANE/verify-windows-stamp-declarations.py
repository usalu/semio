"""🪟 Compile the physical lease and sealed stamp with strict Windows ABI diagnostics."""
from pathlib import Path
import json
import subprocess

ticket = Path(__file__).resolve().parent
workspace = Path.cwd()
generated = ticket / "🗑️generated" / "windows-stamp"
generated.mkdir(parents=True, exist_ok=True)
lease = next(workspace.glob("🧰*/🔨*/🏃*process/🔒*leases/📁*physical/🦀*.rs"))
stamp = next(workspace.glob("🧰*/🛍*/🦑*/🔨*/📚*library/🏗*build/🏛*sealed/🌳*drift/🪟*stamp/🦀*.rs"))
source = generated / "probe.rs"
source.write_text("""#![feature(windows_by_handle)]
#![allow(dead_code)]
use std::{fs::Metadata, path::Path};
struct Stamp {dev:u64, ino:u64, size:u64, links:u64, modified:i128, changed:i128}
""" + f"#[path={json.dumps(str(lease),ensure_ascii=False)}] mod lease;\n#[path={json.dumps(str(stamp),ensure_ascii=False)}] mod stamp;\n")
capacity = next(workspace.glob("🧰*/🔨*/🏃*process/🏗*build/🌡*host-capacity"))
profile = next(capacity.glob("🪞*profile/🦀*.rs"))
sampler = next(capacity.glob("📡*sampling/🪟*windows/🦀*.rs"))
with source.open("a") as out:
    out.write(f"mod repo_cli {{ #[path={json.dumps(str(profile),ensure_ascii=False)}] pub(crate) mod host_profile; }}\n")
    out.write("""#[derive(Default)] struct Counters { available:Option<u64> }
struct Facts { physical:u64, cores:u64, load:Option<f64>, counters:Counters, platform:&'static str }
struct Probe<'a>(&'a ());
""")
    out.write(f"#[path={json.dumps(str(sampler),ensure_ascii=False)}] mod sampler;\n")
fields = [("total","ullTotalPhys",8), ("available","ullAvailPhys",16), ("commit_available","ullAvailPageFile",32)]
with source.open("a") as out:
    out.write("use repo_cli::host_profile::WindowsMemory;\nconst _: () = assert!(size_of::<WindowsMemory>() == 64);\n")
    for field, _, offset in fields:
        out.write(f"const _: () = assert!(std::mem::offset_of!(WindowsMemory,{field}) == {offset});\n")
sdk_checks = ["#include <windows.h>", "#include <stddef.h>", '_Static_assert(sizeof(MEMORYSTATUSEX)==64, "size");']
for _, field, offset in fields:
    sdk_checks.append(f'_Static_assert(offsetof(MEMORYSTATUSEX,{field})=={offset}, "{field}");')
clang = ticket / "🗑️generated/windows-link/llvm-mingw-20261202-ucrt-macos-universal/bin/x86_64-w64-mingw32-clang"
subprocess.run([clang, "-x", "c", "-fsyntax-only", "-"], input="\n".join(sdk_checks), text=True, check=True)
rustc = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
subprocess.run([rustc, source, "--crate-type=lib", "--edition=2024", "--target=x86_64-pc-windows-gnullvm", "--emit=metadata", "-Dclashing_extern_declarations", "-o", generated/"probe.rmeta"], check=True)
