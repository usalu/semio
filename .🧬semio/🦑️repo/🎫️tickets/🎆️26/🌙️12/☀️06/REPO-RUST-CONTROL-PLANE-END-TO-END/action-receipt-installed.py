"""🔎 Qualify the active installed frontend against the physical Products receipt fixture."""
from argparse import ArgumentParser
from hashlib import sha256
from pathlib import Path
import json
import os
import runpy
import stat

TICKET = Path(__file__).parent
RECEIPT = runpy.run_path(str(TICKET / "action-receipt-public.py"))


def frontend_digest(path):
    stamp = RECEIPT["stamp"]
    require = RECEIPT["require"]
    facts = path.lstat()
    require(stat.S_ISREG(facts.st_mode) and facts.st_size <= 512 * 1048576
            and path.resolve(strict=True) == path, "physical installed frontend expected")
    identity = stamp(facts)
    with os.fdopen(os.open(path, os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0)), "rb") as binary:
        require(stamp(os.fstat(binary.fileno())) == identity, "frontend changed before hashing")
        digest = sha256()
        remaining = facts.st_size
        while remaining:
            chunk = binary.read(min(remaining, 1048576))
            require(bool(chunk), "frontend changed during hashing")
            digest.update(chunk)
            remaining -= len(chunk)
        require(not binary.read(1) and stamp(os.fstat(binary.fileno())) == identity
                and stamp(path.lstat()) == identity, "frontend changed during hashing")
    return digest.hexdigest(), identity


def main():
    parser = ArgumentParser()
    parser.add_argument("--installation", type=Path, default=Path.home() / ".local/share/semio/repo")
    args = parser.parse_args()
    require = RECEIPT["require"]
    physical = RECEIPT["physical"]
    checkout = RECEIPT["ROOT"]
    pointer_path = args.installation.resolve(strict=True) / "current.json"
    pointer_bytes, pointer_stamp = physical(pointer_path, 8192)
    pointer = json.loads(pointer_bytes)
    generation = pointer["generation"]
    require(pointer["version"] == 1 and pointer["mode"] == "release"
            and len(generation) == 64 and set(generation) <= set("0123456789abcdef"),
            "invalid release pointer")
    binary = pointer_path.parent / "g" / generation / "repo"
    frontend, binary_stamp = frontend_digest(binary)
    paths = RECEIPT["fixture_paths"]()
    before = RECEIPT["snapshot"](paths)
    key, task, zero = (RECEIPT[name] for name in ("KEY", "TASK", "ZERO"))
    results = []
    for key, task, status in [(key, task, "matched"), (key, task + "-wrong", "missing"),
                              (zero, "fixture:absent", "missing")]:
        try:
            results.append(RECEIPT["query"](binary, key, task, status, expect_native=True))
        finally:
            require(RECEIPT["snapshot"](paths) == before, f"Products mutated during {status} query")
            require(physical(pointer_path, 8192) == (pointer_bytes, pointer_stamp),
                    "active release pointer changed")
            require(RECEIPT["stamp"](binary.lstat()) == binary_stamp, "active frontend identity changed")
    print(json.dumps({"checkout": str(checkout), "generation": generation, "frontendSha256": frontend,
                      "productsPaths": len(before[0]), "productsChargeBytes": before[-1],
                      "productsUnchanged": True, "checks": results}))


if __name__ == "__main__":
    main()
