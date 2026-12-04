"""🧮 Measure native and Wasm layouts of the actual composition projection owners."""

from pathlib import Path
import hashlib
import os
import re
import subprocess
import tomllib

TICKET = Path(__file__).resolve().parent
SCHEMA = Path("🧰️framework/🔨️modules/🧬️schema")
PACKAGES = (
    SCHEMA / "🗿️artifact-reference/🔗️borrow",
    SCHEMA / "🧩️composition",
    SCHEMA / "🧩️composition/📥️admission",
)
OUTPUT = TICKET / "🗑️generated/projection-layout"
SUFFIX = ".exe" if os.name == "nt" else ""
RUST, = (Path.home() / ".rustup/toolchains").glob("nightly-2026-07-20-*/bin/rustc" + SUFFIX)

PROBE = """
use std::mem::{MaybeUninit, size_of};
use semio_framework_composition_admission::{ChildRestoreProjection, PagedChildRestoreProjection};

#[unsafe(no_mangle)]
pub extern "C" fn inline_layout() -> usize {
    size_of::<ChildRestoreProjection<'static>>()
}

#[unsafe(no_mangle)]
pub extern "C" fn paged_layout() -> usize {
    size_of::<PagedChildRestoreProjection<'static>>()
}

#[unsafe(no_mangle)]
pub fn init_inline(out: &mut MaybeUninit<ChildRestoreProjection<'static>>) {
    out.write(ChildRestoreProjection::empty_recipient());
}

#[unsafe(no_mangle)]
pub fn init_paged(out: &mut MaybeUninit<PagedChildRestoreProjection<'static>>) {
    out.write(PagedChildRestoreProjection::empty());
}
"""


def observed_sources():
    paths = {
        *PACKAGES[0].rglob("*.rs"),
        *PACKAGES[1].rglob("*.rs"),
        *(directory / "📦️packages/🦀️rust/Cargo.toml" for directory in PACKAGES),
    }
    return {path: hashlib.sha256(path.read_bytes()).hexdigest() for path in sorted(paths)}


def function_body(assembly, function):
    body = re.search(rf"^{function}:\n(.*?)(?=\s+end_function|\Z)", assembly, re.MULTILINE | re.DOTALL)
    assert body, function
    return body.group(1)


def stack_frame(body):
    frame = re.search(r"global.get\s+__stack_pointer\s+i32.const\s+(\d+)\s+i32.sub", body)
    assert frame or "__stack_pointer" not in body, "unrecognized stack-frame instruction sequence"
    return int(frame.group(1)) if frame else 0


def compile_measurement(target):
    name = target or "host"
    for level in ("0", "2"):
        output = OUTPUT / name / level
        output.mkdir(parents=True, exist_ok=True)
        rustc = [str(RUST), "--edition=2024", "-C", "debuginfo=0", "-Z", "threads=1", "-C", f"opt-level={level}"]
        if target:
            rustc.extend(("--target", target))
        linkage = ["-L", f"dependency={output}"]
        owner_assembly = output / "owner.s"
        for directory in PACKAGES:
            manifest = directory / "📦️packages/🦀️rust/Cargo.toml"
            spec = tomllib.loads(manifest.read_text())
            pkg = spec["package"]["name"].replace("-", "_")
            binary = output / f"lib{pkg}.rlib"
            emit = ["--emit=link", f"--emit=asm={owner_assembly}"] if target and directory == PACKAGES[-1] else []
            subprocess.run(
                [*rustc, "--crate-name", pkg, "--crate-type=rlib", *linkage, *emit,
                 str(manifest.parent / spec["lib"]["path"]), "-o", str(binary)], check=True,
            )
            linkage.extend(("--extern", f"{pkg}={binary}"))
        source = output / "probe.rs"
        source.write_text(PROBE, encoding="utf-8")
        ir = output / "probe.ll"
        assembly = output / "probe.s"
        subprocess.run(
            [*rustc, "--crate-name", "probe", "--crate-type=rlib", *linkage,
             f"--emit=llvm-ir={ir},asm={assembly}", str(source)], check=True,
        )
        text = ir.read_text()
        sizes = {}
        for layout in ("inline_layout", "paged_layout"):
            body = re.search(rf"define [^\n]*@{layout}\([^\n]*\).*?^}}", text, re.MULTILINE | re.DOTALL)
            assert body, layout
            size = re.search(r"ret i(?:32|64) (\d+)", body.group())
            assert size, body.group()
            sizes[layout] = int(size.group(1))
        assert sizes["paged_layout"] < sizes["inline_layout"]
        print(name, "opt", level, sizes)
        if target:
            wrappers = assembly.read_text()
            owner = owner_assembly.read_text()
            constructors = {}
            for variant, suffix in (("inline", "ChildRestoreProjection15empty_recipient"), ("paged", "PagedChildRestoreProjection5empty")):
                exported = re.findall(rf"^([^ .\n]*{suffix}):", owner, re.MULTILINE)
                wrapper = function_body(wrappers, f"init_{variant}")
                assert len(exported) <= 1 and (exported or suffix not in wrapper), (suffix, exported)
                constructors[variant] = {
                    "probe_frame": stack_frame(wrapper),
                    "owner_frame": stack_frame(function_body(owner, exported[0])) if exported else "inlined",
                }
            print("  Wasm function-local frames", constructors)


if __name__ == "__main__":
    before = observed_sources()
    compile_measurement(None)
    compile_measurement("wasm32-wasip2")
    assert observed_sources() == before, "projection sources changed during layout measurement"
    for path, digest in before.items():
        print(digest, path)
