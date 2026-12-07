"""🪟 Verify the installed-source Windows Repo's native dashboard call and ConPTY imports."""
from hashlib import file_digest
import json
from pathlib import Path
import shutil
import struct
import subprocess

ticket = Path(__file__).resolve().parent
routes = ticket / "🗑️generated/routes"
installed = Path(shutil.which("repo")).resolve().with_name("release-source.json")
active = json.loads(installed.read_bytes())
receipt = routes / (active["source"][:12] + "-windows-subject.json")
subject = json.loads(receipt.read_bytes())
binary = Path(subject["binary"])
objdump = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/aarch64-apple-darwin/bin/llvm-objdump"


def digest(path):
    """🔏️ Witness the exact immutable Windows executable and its inspection inputs."""
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()


assert subject["cut"] == active["source"] and subject["lock"] == active["lock"]
assert subject["target"] == "x86_64-pc-windows-gnullvm" and subject["profile"] == "release"
inputs = {binary: subject["sha256"], **{path: digest(path) for path in (installed, receipt, objdump, Path(__file__))}}
assert all(digest(path) == expected for path, expected in inputs.items())
with binary.open("rb") as stream:
    dos = stream.read(64)
    assert dos[:2] == b"MZ"
    stream.seek(struct.unpack_from("<I", dos, 60)[0])
    header = stream.read(26)
assert header[:6] == b"PE\0\0\x64\x86" and struct.unpack_from("<H", header, 24)[0] == 0x20B
symbols = subprocess.check_output([objdump, "--syms", binary], text=True, timeout=30).splitlines()
main, = (line.split()[-1] for line in symbols if line.endswith("_4repo4main"))
entry, = (line.split()[-1] for line in symbols if line.endswith("_30semio_framework_repo_dashboard12run_selected"))
instructions = subprocess.check_output([objdump, "--disassemble-symbols=" + main, binary],
                                       text=True, timeout=30).splitlines()
branch, = (line.strip() for line in instructions if "\tcallq\t" in line and line.endswith(f"<{entry}>"))
private = subprocess.check_output([objdump, "--private-headers", binary], text=True, timeout=30)
imports = ["CreatePseudoConsole", "ResizePseudoConsole", "ClosePseudoConsole"]
assert all(private.count(name) == 1 for name in imports)
assert all(digest(path) == expected for path, expected in inputs.items())
record = {"subject": subject, "main": main, "dashboardEntry": entry, "branch": branch, "conptyImports": imports,
          "inputs": {str(path): expected for path, expected in inputs.items()}}
(routes / "706d-dashboard-entry-windows-branches.json").write_text(json.dumps(record, ensure_ascii=False, indent=2))
print(json.dumps({"sha256": inputs[binary], "branch": branch, "conptyImports": imports}))
