"""🔍 Check the two remaining held hashes against retained local source and capsules."""

import hashlib
import json
import mmap
import os
from pathlib import Path
import runpy
import shutil

HERE = Path(__file__).parent
PREFIX = runpy.run_path(str(HERE / "held-edit-prefix-custody.py"))
RECOVERY = PREFIX["RECOVERY"]
PRE = PREFIX["CUSTODY"]
MOUNT = Path.home() / ".l/3f08"
OUT = RECOVERY / "g1-m12-20261227-held-ledger-last-0622"
SCHEMA = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json"


def archive(data, value):
    """🔐 Store and independently rehash the exact bytes under the private recovery root."""
    PREFIX["archive"](data, value, OUT)


def retained_rows(paths):
    """📂 Inspect a bounded set of old source-capture indexes for only two named files."""
    patterns = {json.dumps(path).encode(): path for path in paths}
    for suffix in ("source", "partial", "git"):
        directory = RECOVERY / f"g1-m12-20261227-{suffix}"
        with (directory / "manifest.jsonl").open("rb") as stream:
            for record in stream:
                start = record.find(b'"path": "')
                if start < 0:
                    continue
                start += 8
                end = record.find(b'"', start + 1)
                name = patterns.get(record[start:end + 1])
                if name is None:
                    continue
                row = json.loads(record)
                token = row.get("id")
                if isinstance(token, str) and PRE["TOKEN"].fullmatch(token):
                    for location in (directory / "b" / token, directory / "b" / token[:2] / token):
                        if location.is_file():
                            yield name, suffix, location
                            break


def embedded_exact(binary, wanted):
    """🧩 Recover only a fully parsed source JSON whose physical bytes match the ledger."""
    prefix = b'{\n  "$schema": "http://json-schema.org/draft-07/schema#",\n  "$id": "https://semio.tech/schema/remote-operation/v1"'
    with binary.open("rb") as stream:
        signature = PRE["signature"]
        before = signature(os.fstat(stream.fileno()))
        with mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as data:
            cursor = 0
            while (location := data.find(prefix, cursor)) >= 0:
                cursor = location + len(prefix)
                text = data[location:location + 160 * 1024].decode(errors="replace")
                try:
                    document, end = json.JSONDecoder().raw_decode(text)
                except ValueError:
                    continue
                if document.get("$id") != "https://semio.tech/schema/remote-operation/v1":
                    continue
                length = len(text[:end].encode())
                raw = data[location:location + length]
                if raw.decode(errors="replace") != text[:end]:
                    continue
                for extra in range(9):
                    trial = data[location:location + length + extra]
                    if trial[length:].strip():
                        break
                    digest = hashlib.sha256(trial).hexdigest()
                    if digest in wanted and before == signature(os.fstat(stream.fileno())) == signature(binary.stat()):
                        yield digest, trial


def main():
    """🧾 Compare exact bytes, retaining findings without changing the source checkout."""
    base = json.loads((HERE / "🗑️generated" / "held-edit-custody-0618.json").read_bytes())
    previous_dirs = ("g1-m12-20261227-held-ledger-exact-0618", "g1-m12-20261227-held-ledger-prefix-0621")
    previous = {digest for name in previous_dirs for digest in json.loads((RECOVERY / name / "receipt.json").read_bytes())["found"]}
    remaining = {row["path"]: row["sha256"] for row in base["rows"] if row["status"] == "unverified" and row["sha256"] not in previous}
    if set(remaining) != {"Cargo.lock", SCHEMA}:
        raise ValueError("the observed scope changed")
    os.umask(0o077)
    if shutil.disk_usage(RECOVERY).free < 14_495_514_624 + 64 * 1024**2:
        raise OSError("insufficient space above the native disk floor")
    OUT.mkdir(mode=0o700)
    found = {}
    observed = 0
    paths = (MOUNT / "w4", MOUNT / "s/main", MOUNT / "s/repo-2", MOUNT / "st-agent-bf6605", MOUNT / "st-agent-4aa0f4")
    candidates = [(path, parent.name, parent / path) for parent in paths for path in remaining]
    candidates += list(retained_rows(remaining))
    budget = [64 * 1024**2]
    for name, origin, path in candidates:
        value = remaining[name]
        if value in found:
            continue
        data = PREFIX["stable_bytes"](path, budget)
        if data is None:
            continue
        observed += 1
        if hashlib.sha256(data).hexdigest() == value:
            archive(data, value)
            found[value] = {"path": name, "bytes": len(data), "source": origin}
    binaries = sorted((Path.home() / ".local/share/semio/repo/g").glob("*/repo"))
    for binary in binaries:
        value = remaining[SCHEMA]
        if value in found:
            break
        for digest, data in embedded_exact(binary, {value}):
            archive(data, digest)
            found[digest] = {"path": SCHEMA, "bytes": len(data), "source": f"installed:{binary.parent.name}"}
            break
    current = Path(".cache/f/unpublished-edits.jsonl").read_bytes()
    if hashlib.sha256(current).hexdigest() != base["ledgerSha256"]:
        raise ValueError("ledger changed during observation")
    receipt = {"version":1,"ledgerSha256":base["ledgerSha256"],"observedStableFiles":observed,
               "binariesChecked":len(binaries),"found":found,
               "unverifiedPathVariants":len(set(remaining.values())-set(found))}
    with (OUT/"receipt.json").open("x", encoding="utf-8") as file:
        json.dump(receipt,file,ensure_ascii=False,indent=1)
        file.flush()
        os.fsync(file.fileno())
    PREFIX["CAS"]["sync_directory"](OUT)
    PREFIX["CAS"]["sync_directory"](RECOVERY)
    print(json.dumps({key: value for key, value in receipt.items() if key != "found"} | {"recoveredPathVariants": len(found)}))


if __name__ == "__main__":
    main()
