import json
import os
import stat
import tempfile
from pathlib import Path
import sys

law = json.loads(Path(sys.argv[1]).read_text())
size = law["size"]
opened = []
next_source = 0
descriptor = None
open_error = False
verifier = False
with tempfile.TemporaryDirectory(dir=sys.argv[2]) as work:
    paths = [Path(work) / str(index) for index in range(len(law["sources"]))]
    expected = bytes([21]) * size
    for kind, path in zip(law["sources"], paths, strict=True):
        if kind == "short":
            path.write_bytes(expected[:1])
        elif kind == "exact":
            path.write_bytes(expected)
    for event in law["events"]:
        action = event["action"]
        if action == "open" and descriptor is None and not verifier and next_source < len(paths):
            index = next_source
            next_source += 1
            opened.append(index)
            try:
                candidate = os.open(paths[index], os.O_RDONLY)
            except FileNotFoundError:
                pass
            else:
                metadata = os.fstat(candidate)
                if metadata.st_size != size or not stat.S_ISREG(metadata.st_mode):
                    os.close(candidate)
                    open_error = True
                else:
                    descriptor = candidate
        if action == "admit":
            assert descriptor is not None
            try:
                received = bytearray()
                while fragment := os.read(descriptor, 256):
                    received.extend(fragment)
                assert received == expected
            finally:
                os.close(descriptor)
                descriptor = None
            verifier = True
        state = "HandedOff" if verifier else (
            "Admit" if descriptor is not None else (
                "Probe" if next_source < len(paths) else "Exhausted"
            )
        )
        assert (opened, state, open_error, verifier) == (
            event["opened"], event["state"], event["openError"], event["verifier"]
        )
print(f"{len(law['events'])} scoped lookup actions, {len(opened)} OS opens, {size} exact bytes")
