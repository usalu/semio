"""🔐 Resolves the compiler for an authenticated retained installer archive."""

from os import X_OK, access
from pathlib import Path
from re import fullmatch
from subprocess import check_output, run


def physical_file(path):
    return path.is_file() and path.resolve(strict=True) == path


def executable_identity(path):
    if not physical_file(path) or not access(path, X_OK):
        raise RuntimeError("Physical executable required in the pinned Rust toolchain")
    state = path.stat()
    return state.st_dev, state.st_ino, state.st_size, state.st_ctime_ns, state.st_mtime_ns


def pinned_driver_compiler(retained, environment):
    library = Path(retained["toolchain"])
    if str(library) != retained["toolchain"] or not library.is_absolute() or len(library.parents) < 5 or library.resolve(strict=True) != library or not library.is_dir():
        raise RuntimeError("Physical Rust target library directory required")
    target, rustlib, lib, toolchain, owner = tuple(library.parents)[:5]
    host = target.name
    channel = toolchain.name.removesuffix("-" + host)
    if (
        library.name != "lib" or (lib.name, rustlib.name, owner.name) != ("lib", "rustlib", "toolchains")
        or not fullmatch(r"(?:aarch64|x86_64)-apple-darwin", host)
        or toolchain.name != f"{channel}-{host}" or not fullmatch(r"nightly-[0-9]{4}-[0-9]{2}-[0-9]{2}", channel)
    ):
        raise RuntimeError("Pinned host Rust toolchain layout required")
    units = retained["system"]
    if not isinstance(units, list) or not units or not all(isinstance(unit, str) for unit in units):
        raise RuntimeError("Closed Rust target library dependency set required")
    if len(set(units)) != len(units) or any(
        not fullmatch(r"[a-zA-Z0-9_]+-[a-f0-9]{16}", unit)
        or not any(physical_file(library / ("lib" + unit + extension))
                   for extension in (".rmeta", ".rlib", ".dylib", ".so", ".dll"))
        for unit in units
    ):
        raise RuntimeError("The exact Rust target library closure changed")
    rustc, linker = toolchain / "bin/rustc", target / "bin/rust-lld"
    identities = tuple(executable_identity(path) for path in (rustc, linker))
    expected = check_output([rustc, "--print", "target-libdir"], text=True, env=environment, timeout=15)
    version = check_output([rustc, "--version", "--verbose"], text=True, env=environment, timeout=15)
    fields = dict(line.split(": ", 1) for line in version.splitlines() if ": " in line)
    if expected.splitlines() != [str(library)] or fields.get("host") != host or not fields.get("release", "").endswith("-nightly"):
        raise RuntimeError("The pinned compiler does not report the authenticated Rust target")

    def compile_driver(command, **options):
        prefix = ["repo", "tools", "exec", "--light", "rustc", "--"]
        if command[:len(prefix)] != prefix:
            raise RuntimeError("The authenticated installer driver requires the pinned Rust compiler")
        if tuple(executable_identity(path) for path in (rustc, linker)) != identities:
            raise RuntimeError("The pinned compiler or linker changed")
        result = run([rustc, "--sysroot", toolchain, *command[len(prefix):]], env=environment, **options)
        if tuple(executable_identity(path) for path in (rustc, linker)) != identities:
            raise RuntimeError("The pinned compiler or linker changed")
        return result

    return linker, compile_driver
