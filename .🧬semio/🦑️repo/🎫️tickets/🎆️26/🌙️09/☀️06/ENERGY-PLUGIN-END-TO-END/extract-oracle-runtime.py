"""📦 Extract the pinned macOS EnergyPlus command-line runtime for tests."""

import shutil
import sys
import tarfile
from pathlib import Path, PurePosixPath
from tempfile import TemporaryDirectory

archive, output = map(Path, sys.argv[1:])
required = {
    "energyplus",
    "energyplus-25.2.0",
    "libenergyplusapi.dylib",
    "libenergyplusapi.25.2.0.dylib",
    "libpython3.12.dylib",
    "libintl.8.dylib",
    "Energy+.idd",
    "Energy+.schema.epJSON",
    "LICENSE.txt",
    "PythonLicense.txt",
}
links = {
    "energyplus": "energyplus-25.2.0",
    "libenergyplusapi.dylib": "libenergyplusapi.25.2.0.dylib",
}
if output.exists():
    raise SystemExit(f"The oracle output already exists: {output}")
with TemporaryDirectory(prefix="extract-", dir=output.parent) as work:
    staging = Path(work) / "runtime"
    staging.mkdir()
    seen = set()
    with tarfile.open(archive, "r|gz") as package:
        for member in package:
            parts = PurePosixPath(member.name).parts
            if len(parts) != 2 or parts[1] not in required:
                continue
            name = parts[1]
            if parts[0] != "EnergyPlus-25.2.0-cf7368216c-Darwin-macOS13-arm64" or name in seen:
                raise ValueError(f"Unexpected archive member: {member.name}")
            seen.add(name)
            target = staging / name
            if name in links:
                if not member.issym() or member.linkname != links[name]:
                    raise ValueError(f"Unexpected archive link: {member.name}")
                target.symlink_to(member.linkname)
            elif member.isfile():
                with package.extractfile(member) as source, target.open("xb") as file:
                    shutil.copyfileobj(source, file, 256 * 1024)
                target.chmod(member.mode & 0o755)
            else:
                raise ValueError(f"Expected a regular file: {member.name}")
    if seen != required:
        raise ValueError(f"The runtime is missing {sorted(required - seen)}")
    staging.rename(output)
print(f"Extracted {len(required)} verified oracle runtime entries")
