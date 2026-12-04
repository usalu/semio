"""🪟 Verify a linked Windows dashboard, its public Repo frontend, and its PTY driver."""

import hashlib
import json
from pathlib import Path
import re
import struct
import subprocess
import sys


def inspect(path):
    data = path.read_bytes()

    def read(template, start):
        return struct.unpack_from("<" + template, data, start)

    def number(template, start):
        return read(template, start)[0]

    assert data[:2] == b"MZ"
    pe = number("I", 0x3C)
    assert data[pe:pe + 4] == b"PE\0\0"
    machine, count, _, symbols, symbol_count, optional_size, flags = read("HHIIIHH", pe + 4)
    opt = pe + 24
    assert machine == 0x8664 and number("H", opt) == 0x20B
    assert flags & 2 and not flags & 0x2000 and number("H", opt + 68) == 3
    assert number("I", opt + 108) >= 2 and symbols and symbol_count
    code_rva = number("I", opt + 16)
    sections = []
    for index in range(count):
        start = opt + optional_size + index * 40
        virtual, rva, size, offset = read("IIII", start + 8)
        sections.append((rva, offset, virtual, size, number("I", start + 36)))
    assert any(rva <= code_rva < rva + min(virtual, size) and flags & 0x60000000 == 0x60000000
               for rva, _, virtual, size, flags in sections)

    def physical(rva):
        return next(offset + rva - base for base, offset, _, size, _ in sections if base <= rva < base + size)

    def name(rva):
        start = physical(rva)
        return data[start:data.index(0, start)].decode("ascii")

    imports_rva, directory_size = read("II", opt + 120)
    assert imports_rva and directory_size >= 20
    imports = {}
    for descriptor in range(physical(imports_rva), physical(imports_rva) + directory_size, 20):
        original, _, _, library, first = read("IIIII", descriptor)
        if not library:
            break
        entries = []
        position = physical(original or first)
        while address := number("Q", position):
            if not (address >> 63):
                entries.append(name(address + 2))
            position += 8
        imports[name(library)] = set(entries)
    assert imports
    return data, code_rva, number("Q", opt + 24), imports


readobj = Path(sys.argv[1])
if sys.argv[2] == "--repo-only":
    roles = [("repo", Path(sys.argv[3]))]
    flags = sys.argv[4:]
else:
    dashboard, frontend, driver = map(Path, sys.argv[2:5])
    roles = [("dashboard", dashboard), ("repo", frontend), ("ptyDriver", driver)]
    flags = sys.argv[5:]
assert flags in ([], ["--static-runtime"])
static_runtime = flags == ["--static-runtime"]
system_libraries = {"advapi32.dll", "bcryptprimitives.dll", "kernel32.dll", "ntdll.dll", "user32.dll", "userenv.dll", "ws2_32.dll"}
for role, path in roles:
    data, entry, image_base, imports = inspect(path)
    native = subprocess.check_output([readobj, "--file-headers", "--coff-imports", path], text=True, timeout=30)
    assert "Machine: IMAGE_FILE_MACHINE_AMD64" in native and "IMAGE_SUBSYSTEM_WINDOWS_CUI" in native
    assert entry == int(re.search(r"AddressOfEntryPoint: (0x[0-9A-Fa-f]+)", native)[1], 16)
    assert set(imports) == set(re.findall(r"^\s*Name: ([^\r\n]+\.dll)\s*$", native, re.MULTILINE | re.IGNORECASE)), (role, imports)
    if static_runtime:
        external = {library.lower() for library in imports if not library.lower().startswith("api-ms-win-")} - system_libraries
        assert not external, (role, external)
    names = set().union(*imports.values())
    llvm_names = set(re.findall(r"^\s*Symbol: (\w+) \([^)]+\)\s*$", native, re.MULTILINE))
    assert names == llvm_names, (role, names ^ llvm_names)
    text = subprocess.check_output([readobj.with_name("llvm-nm"), "--defined-only", "--demangle", path], text=True, timeout=30)
    code = {symbol: int(address, 16) for address, symbol in re.findall(r"^([a-fA-F0-9]+) [Tt] (.+)$", text, re.MULTILINE)}
    assert code["mainCRTStartup"] == image_base + entry
    owner = "semio_framework_repo_dashboard::run_selected"
    if role in {"dashboard", "repo"}:
        needed = {"CreatePseudoConsole", "ResizePseudoConsole", "ClosePseudoConsole", "GetExitCodeProcess", "WaitForSingleObject", "CreateProcessW"}
        assert needed <= names, (role, needed - names)
        assert owner in code and "<semio_framework_repo_dashboard_wire::ipc::SpawnGroup>::from_host_launch" in code
        assert b"repo-view" in data
    if role == "repo":
        assert "semio_framework_repo_cli::repo_cli::test_file_plan::try_run" in code
        assert b"cli.native.served" in data
    if role == "ptyDriver":
        assert b"a_person_can_preview_a_file_through_the_actual_native_repo_gate" in data
        assert b"a_cancelled_task_replays_its_exact_terminal_receipt_after_reattaching" in data
    print(json.dumps({"role": role, "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest(),
                      "entryRva": hex(entry), "libraries": sorted(imports), "namedImports": len(names)}))
