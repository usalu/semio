"""🔎 Reconcile the final Linux ELF with its exact held graph and compile log."""

import hashlib
import json
from pathlib import Path
import re
import struct
import sys
from urllib.parse import unquote, urlsplit

sys.dont_write_bytecode = True
from verify_platform_source import verify_platform_source


seal, graph, compiler, frozen = map(Path, sys.argv[1:])
subject = json.loads(frozen.read_bytes())
root = Path(subject["root"])
assert subject["source"] == verify_platform_source(root, seal)
with Path(subject["binary"]).open("rb") as artifact:
    header = artifact.read(64)
    assert len(header) == 64 and header[:7] == b"\x7fELF\x02\x01\x01"
    kind, machine, version = struct.unpack_from("<HHI", header, 16)
    program_offset = struct.unpack_from("<Q", header, 32)[0]
    header_size, program_size, program_count = struct.unpack_from("<HHH", header, 52)
    assert kind in (2, 3) and machine == 183 and version == 1
    assert header_size == 64 and program_size == 56 and 1 <= program_count <= 128
    assert 64 <= program_offset <= subject["bytes"] - program_size * program_count
    artifact.seek(program_offset)
    programs = artifact.read(program_size * program_count)
    assert len(programs) == program_size * program_count
    program_types = [struct.unpack_from("<I", programs, offset)[0] for offset in range(0, len(programs), program_size)]
    assert 1 in program_types and 3 not in program_types
    artifact.seek(0)
    assert hashlib.file_digest(artifact,"sha256").hexdigest() == subject["sha256"]
units = json.loads(graph.read_bytes())["units"]
checkout_packages, registry_packages = set(), set()
for row in units:
    package = row["pkg_id"]
    origin, _, fragment = package.rpartition("#")
    if origin.startswith("path+file:"):
        directory = Path(unquote(urlsplit(origin.removeprefix("path+")).path)).resolve(strict=True)
        assert directory.is_relative_to(root)
        checkout_packages.add(str(directory))
    elif origin.startswith("registry+"):
        registry_packages.add(fragment.replace("@"," v"))
    else:
        raise ValueError(f"Unexpected source type for release unit {package}")
local_started, registry_started = set(), set()
for line in compiler.read_text().splitlines():
    match = re.fullmatch(r"\s*Compiling (?P<name>\S+ v\S+?)(?: \((?P<path>.+)\))?",line)
    if match is None:
        continue
    if match["path"] is None:
        registry_started.add(match["name"])
    else:
        local_started.add(match["path"])
finished = re.search(r"Finished `release` profile .* in ([^\r\n]+)",compiler.read_text())
assert finished and subject["target"] == "aarch64-unknown-linux-musl"
assert local_started == checkout_packages, (sorted(checkout_packages-local_started),sorted(local_started-checkout_packages))
assert registry_started <= registry_packages, sorted(registry_started-registry_packages)
print(json.dumps(dict(source=subject["cut"],binary=subject["sha256"],firstPartyPackageDirectories=len(checkout_packages),
    firstPartyCompileStarts=len(local_started),registryPackageVersions=len(registry_packages),registryCompileStarts=len(registry_started),
    registryVersionsReused=sorted(registry_packages-registry_started),releaseElapsed=finished[1],elfBits=64,elfMachine="aarch64",elfInterpreter=False,allExpectedPackageDirectories=True),indent=2))
