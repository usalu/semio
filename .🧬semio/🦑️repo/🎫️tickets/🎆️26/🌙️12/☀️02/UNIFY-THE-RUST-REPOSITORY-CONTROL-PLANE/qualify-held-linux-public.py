"""🐧 Qualify the exact held Linux release ELF through public and OCI sessions."""
from pathlib import Path
import hashlib
import json
import os
import sys

sys.dont_write_bytecode=True
from verify_platform_source import verify_platform_source

ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
subject_path,seal_path=(Path(path).resolve(strict=True) for path in sys.argv[1:3])
subject=json.loads(subject_path.read_bytes())
seal=json.loads(seal_path.read_bytes())
root=Path(subject["root"])
assert subject["source"]==verify_platform_source(root,seal_path)
assert subject["cut"]==seal["receipt"]["digest"] and subject["target"]=="aarch64-unknown-linux-musl"
binary=Path(subject["binary"])
probe=generated/"linux-guest/probe-2e781-758292f4eb72"
def sha(path):
    with path.open("rb") as stream:return hashlib.file_digest(stream,"sha256").hexdigest()
probe_sha="758292f4eb728b97c110f429f0c4bce2249f2fd47a1ef37014326c822b2179ad"
if "--install" in sys.argv[3:]:
    probe=generated/"linux-guest/probe-oci-release-3295"
    probe_sha="9e3741b5a99cb5b3b85989662b16cc699312c810aaf0b373c1bc839ab8660e3d"
assert not binary.is_symlink() and sha(binary)==subject["sha256"] and sha(probe)==probe_sha
plan=json.loads(os.environ["SEMIO_HOST_CAPACITY_PLAN"])
assert plan["id"]==os.environ["SEMIO_HOST_CAPACITY_GRANT"] and plan["memoryMegabytes"]>=3584
flags=dict(SEMIO_GUEST_RELEASE_CHECKOUT="1",SEMIO_GUEST_RELEASE_SUBJECT=str(subject_path),SEMIO_GUEST_MCP_STAGE_PROBE=str(probe),
           SEMIO_GUEST_MCP_STAGE_PROBE_SHA256=probe_sha,SEMIO_GUEST_MCP_GLOBAL_OPTIONS=str(seal_path),SEMIO_GUEST_MCP_OBSERVER="1",
           SEMIO_GUEST_MCP_HELD="1",SEMIO_GUEST_INTEGRATED_CONTROL_PLANE="1",SEMIO_GUEST_FLEET_OUTPUT_PROOF="1",
           SEMIO_GUEST_GRAPH_REQUESTS="1",SEMIO_GUEST_OCI="1",SEMIO_GUEST_SCHEDULER="1",
           SEMIO_GUEST_INSTALL="1" if "--install" in sys.argv[3:] else "0")
print(json.dumps({"capacityGrant":plan["id"],"memoryMiB":plan["memoryMegabytes"],"subject":subject["sha256"],"source":subject["cut"]}),flush=True)
script=ticket/"run-linux-guest.py"
os.execve(sys.executable,[sys.executable,str(script),str(binary)],dict(os.environ,**flags))
