"""🪪 Validate the exact two authored readiness policies in a candidate executable."""

import hashlib
import json
import mmap
import os
from pathlib import Path
import runpy
import sys

HERE = Path(__file__).parent
OBSERVATION = runpy.run_path(str(HERE / "fleet-cli-embedded-readiness.py"))
PAIR = OBSERVATION["PAIR"]
KEYS = OBSERVATION["READY_KEYS"]


def read_candidate(path, policies, expected_digest):
    """🔗 Require exact source JSON, complete numeric policy and stable candidate identity."""
    def validated(name, value):
        if name == "roster":
            rows = value.get("policy", {}).get("roster", {})
            keys = ("deadlineMilliseconds",)
        else:
            rows = value.get("definitions", {}).get("WorkerReadPolicy", {}).get("const", {})
            keys = KEYS
        return all(type(rows.get(key)) is int and rows[key] > 0 for key in keys)

    with path.open("rb") as stream:
        first = os.fstat(stream.fileno())
        if not 4096 <= first.st_size <= 384 * 1024**2:
            raise ValueError("candidate size is outside the observation bound")
        with mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as data:
            digest = hashlib.sha256(data).hexdigest()
            if digest != expected_digest:
                raise ValueError("binary digest differs from its receipt")
            failures = {}
            count = {}
            for name, source in policies.items():
                actual = list(OBSERVATION["documents"](data, source))
                authored = json.loads(source)
                wanted = hashlib.sha256(source.rstrip()).hexdigest()
                count[name] = len(actual)
                if not validated(name, authored):
                    failures[name] = "invalid-authored-policy"
                elif not actual:
                    failures[name] = "no-embedded-policy"
                elif any(embedded_sha != wanted or not validated(name, value) for _, value, embedded_sha in actual):
                    failures[name] = "embedded-policy-mismatch"
        last = os.fstat(stream.fileno())
    signature = lambda info: (info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns)
    if signature(first) != signature(last) or signature(first) != signature(path.stat()):
        raise ValueError("candidate changed during the scan")
    return {"binarySha256": digest, "counts": count, "failures": failures, "pass": not failures}


def main():
    """📦 Check a candidate against a separately specified binary digest."""
    path = Path(sys.argv[1])
    policies = {name: file.read_bytes() for name, file in PAIR["POLICIES"].items()}
    output = read_candidate(path, policies, sys.argv[2])
    print(json.dumps(output), flush=True)
    return 0 if output["pass"] else 2


if __name__ == "__main__":
    raise SystemExit(main())
