"""Compose the reviewed ordinal delta on the exact coordinator preimage."""
from difflib import SequenceMatcher, unified_diff
from hashlib import sha256
from pathlib import Path
import json
import sys
import tarfile

ticket = Path(sys.argv[1])
stage = ticket / "🗑️generated" / "ordinal-address"
bases = json.loads((stage / "bases.json").read_text())
address, identity = tuple(bases)

def verify(path, expected):
    content = Path(path).read_bytes()
    assert sha256(content).hexdigest() == expected, f"source changed: {path}"
    return content.decode().splitlines(keepends=True)

local_address = verify(address, bases[address])
local_identity = verify(identity, bases[identity])
local_candidate = (stage / "address.rs").read_text().splitlines(keepends=True)
identity_candidate = (stage / "identity.rs").read_text().splitlines(keepends=True)
peer_fold = json.loads((stage / "peer-fold.json").read_text())
with tarfile.open(stage / "peer-variants.tar.gz") as archive:
    member, = archive.getmembers()
    payload = archive.extractfile(member).read()
    assert sha256(payload).hexdigest() == member.name
peer_address = payload.decode().splitlines(keepends=True)

def transplant(base, candidate, peer):
    edits = []
    for operation, first, last, start, end in SequenceMatcher(None, base, candidate, autojunk=False).get_opcodes():
        if operation == "equal":
            continue
        for radius in range(5, 0, -1):
            anchor = base[first - radius:last + radius]
            at = [i + radius for i in range(len(peer) - len(anchor) + 1) if peer[i:i + len(anchor)] == anchor]
            if len(at) == 1:
                position, = at
                edits.append((position, position + last - first, candidate[start:end]))
                break
        else:
            raise RuntimeError(f"no unique peer context for {operation} {first}:{last}")
    assert all(previous[1] <= following[0] for previous, following in zip(edits, edits[1:]))
    result = list(peer)
    for first, last, replacement in reversed(edits):
        result[first:last] = replacement
    return result, len(edits)

peer_candidate, edits = transplant(local_address, local_candidate, peer_address)
delta = "".join(unified_diff(peer_address, peer_candidate, f"a/{address}", f"b/{address}"))
delta += "".join(unified_diff(local_identity, identity_candidate, f"a/{identity}", f"b/{identity}"))
destination = stage / "peer-stage"
destination.mkdir(exist_ok=True)
(destination / "address.rs").write_text("".join(peer_candidate))
(destination / "identity.rs").write_text("".join(identity_candidate))
(destination / "ordinal-peer.patch").write_text(delta)
(destination / "receipt.json").write_text(json.dumps({
    "address_base": member.name,
    "identity_base": bases[identity],
    "address_candidate": sha256("".join(peer_candidate).encode()).hexdigest(),
    "identity_candidate": sha256("".join(identity_candidate).encode()).hexdigest(),
    "patch": sha256(delta.encode()).hexdigest(),
    "address_edits": edits,
}, indent=2) + "\n")
print((destination / "receipt.json").read_text())
