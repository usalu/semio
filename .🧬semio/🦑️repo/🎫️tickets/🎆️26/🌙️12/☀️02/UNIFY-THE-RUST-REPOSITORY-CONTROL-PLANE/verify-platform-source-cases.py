"""🧷 Reconcile each platform release input with its snapshot row."""
from hashlib import sha256
import json
import os
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

sys.dont_write_bytecode = True
from verify_platform_source import verify_platform_source


def digest(body):
    return sha256(body).hexdigest()


def verify_case(root, case):
    contents = b"anchored"
    expected_member = digest(contents)
    expected_row = digest(b"other") if case == "conflicting-row" else expected_member
    rows = f"f\tCargo.lock\t{expected_row}\t-\n".encode()
    if case == "duplicate-row":
        rows += rows
    expected_cut = digest(rows)
    checkout = root / ".cache/s" / expected_cut[:12]
    if case.startswith("short-"):
        checkout=root/"base/o"/sha256(str(root).encode()).hexdigest()[:4]/"c"/expected_cut[:12]
        if case=="short-foreign":checkout=checkout.parent.parent/"foreign"/checkout.name
    checkout.mkdir(parents=True)
    (checkout / "extra").write_bytes(contents)
    if case == "symlink":
        (checkout / "Cargo.lock").symlink_to("extra")
    else:
        (checkout / "Cargo.lock").write_bytes(contents)
    (checkout / ".snapshot.rows").write_bytes(rows)
    receipt = {"origin": str(root), "digest": expected_cut}
    (checkout / ".snapshot.json").write_text(json.dumps(receipt))
    selected = {"Cargo.lock": expected_member}
    if case == "absent-row":
        selected["extra"] = expected_member
    seal = root / "source.json"
    seal.write_text(json.dumps({"cut": str(checkout), "receipt": receipt, "materials": selected}))
    try:
        result = verify_platform_source(checkout, seal)
    except ValueError:
        if case in ("sealed","short-sealed"):
            raise
    else:
        assert case in ("sealed","short-sealed"), case
        assert result["lock"] == expected_member and result["sourceDigest"] == expected_cut
    print("PASS", case)


if __name__ == "__main__":
    generated = Path(__file__).resolve().parent / "🗑️generated"
    for case in ("sealed", "absent-row", "conflicting-row", "duplicate-row", "symlink","short-sealed","short-foreign"):
        with TemporaryDirectory(prefix="source-proof-", dir=generated) as scratch:
            if case.startswith("short-"):os.environ["SEMIO_LAND_CACHE"]=str(Path(scratch)/"base")
            verify_case(Path(scratch), case)
