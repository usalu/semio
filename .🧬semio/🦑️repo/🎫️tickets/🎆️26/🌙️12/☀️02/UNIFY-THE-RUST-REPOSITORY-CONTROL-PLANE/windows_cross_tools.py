"""🪟 Prepare the ticket’s pinned macOS-to-AMD64 Windows compiler and archiver."""
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

WINDOWS_CROSS_TARGET = "x86_64-pc-windows-gnullvm"


def verify_coff_archive(archiver: Path, archive: Path) -> list[str]:
    """📦 Refuse empty archives and archives with non-AMD64 object members."""
    members = subprocess.check_output([archiver, "t", archive], text=True, timeout=10).splitlines()
    if not members:
        raise ValueError(f"No object members in {archive}")
    headers = subprocess.check_output(
        [archiver.with_name("llvm-readobj"), "--file-headers", archive], text=True, timeout=10
    )
    if headers.count("Machine: IMAGE_FILE_MACHINE_AMD64") != len(members):
        raise ValueError(f"Object members in {archive} must target Windows AMD64")
    return members


def configure_windows_cross_tools(environment: dict, generated: Path) -> None:
    """🛠️ Validate and set the one compiler/archiver pair for native C dependencies."""
    llvm = generated / "windows-link/llvm-mingw-20261202-ucrt-macos-universal/bin"
    compiler = llvm / "x86_64-w64-mingw32-clang"
    archiver = llvm / "llvm-ar"
    with TemporaryDirectory(prefix="wct-", dir=generated) as work:
        obj = Path(work) / "probe.o"
        archive = obj.with_suffix(".a")
        subprocess.run(
            [compiler, "-x", "c", "-", "-c", "-o", obj],
            input="int witness(void) { return 7; }", text=True, check=True, timeout=10
        )
        subprocess.run([archiver, "crs", archive, obj], check=True, timeout=10)
        if verify_coff_archive(archiver, archive) != [obj.name]:
            raise ValueError("LLVM-MinGW archive did not retain the compiled witness")
    for suffix in (WINDOWS_CROSS_TARGET, WINDOWS_CROSS_TARGET.replace("-", "_")):
        environment[f"CC_{suffix}"] = str(compiler)
        environment[f"AR_{suffix}"] = str(archiver)
    environment["CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER"] = str(compiler)
