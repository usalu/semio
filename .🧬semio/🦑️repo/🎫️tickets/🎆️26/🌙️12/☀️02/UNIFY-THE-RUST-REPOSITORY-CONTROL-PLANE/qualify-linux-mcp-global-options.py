"""🐧 Verify a source-bound Linux release with the public MCP global option corpus."""
import hashlib
import json
import os
from pathlib import Path
import stat
import subprocess
import sys

sys.dont_write_bytecode = True
from verify_platform_source import verify_platform_source


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def verify_elf(path, subject):
    identity = path.lstat()
    assert stat.S_ISREG(identity.st_mode) and identity.st_nlink == 1
    assert stat.S_IMODE(identity.st_mode) == 0o555 and identity.st_size == subject["bytes"]
    with path.open("rb") as stream:
        header = stream.read(20)
    assert header[:7] == b"\x7fELF\x02\x01\x01" and int.from_bytes(header[18:20], "little") == 183
    assert digest(path) == subject["sha256"]
    return {"format": "ELF64 little endian", "machine": "AArch64", "links": identity.st_nlink, "mode": "0555"}


def main():
    ticket = Path(__file__).resolve().parent
    paths = ticket / "🗑️generated" / "routes"
    assert sys.argv[4:] in ([], ["--observer"], ["--integrated"], ["--fleet"])
    seal, linux_receipt, go_receipt = map(Path, sys.argv[1:4])
    linux = json.loads(linux_receipt.read_bytes())
    go = json.loads(go_receipt.read_bytes())
    root = Path(linux["root"])
    assert linux["target"] == "aarch64-unknown-linux-musl"
    assert linux["source"] == verify_platform_source(root, seal)
    binary = Path(linux["binary"])
    probe = Path(go["binary"])
    elf = verify_elf(binary, linux)
    verify_elf(probe, go)
    verified = paths / (root.name + "-linux-verified-subject.json")
    verified.write_text(json.dumps({"linux": linux, "elf": elf, "independentProbe": go}, indent=2) + "\n")
    plan = json.loads(os.environ["SEMIO_HOST_CAPACITY_PLAN"])
    assert plan["id"] == os.environ["SEMIO_HOST_CAPACITY_GRANT"] and plan["memoryMegabytes"] >= 3584
    print(json.dumps({"capacityGrant": plan["id"], "memoryMiB": plan["memoryMegabytes"], "subject": linux["sha256"], "source": linux["cut"]}), flush=True)
    environment = dict(os.environ,
        SEMIO_GUEST_RELEASE_CHECKOUT="1", SEMIO_GUEST_RELEASE_SUBJECT=str(linux_receipt),
        SEMIO_GUEST_OCI="1", SEMIO_GUEST_UPDATE="1", SEMIO_GUEST_SCHEDULER="1",
        SEMIO_GUEST_MCP_STAGE_PROBE=str(probe), SEMIO_GUEST_MCP_STAGE_PROBE_SHA256=go["sha256"],
        SEMIO_GUEST_MCP_GLOBAL_OPTIONS=str(seal))
    if sys.argv[4:]:
        environment["SEMIO_GUEST_MCP_OBSERVER"] = "1"
    if sys.argv[4:] and sys.argv[4] in ("--integrated", "--fleet"):
        environment["SEMIO_GUEST_INTEGRATED_CONTROL_PLANE"] = "1"
    if sys.argv[4:] == ["--fleet"]:
        environment["SEMIO_GUEST_FLEET_OUTPUT_PROOF"] = "1"
    return subprocess.run([sys.executable, ticket / "run-linux-guest.py", binary], env=environment).returncode


if __name__ == "__main__":
    sys.exit(main())
