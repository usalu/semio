"""⏱️ Compare the native owned-file read with the prior Graph Store read sequence."""

import json
from pathlib import Path
from statistics import median
import subprocess
import sys
from tempfile import TemporaryDirectory


def main():
    binary = Path(sys.argv[1]).resolve(strict=True)
    scratch = Path(sys.argv[2]).resolve(strict=True)
    count = int(sys.argv[3])
    paths = []
    bytes_expected = checksum = 0
    with TemporaryDirectory(prefix="owned-read-bench-", dir=scratch) as root:
        for number in range(count):
            name = f"graph/generations/fragments/shard-{number % 24:02d}/{number:06d}.json"
            file = Path(root) / name
            file.parent.mkdir(parents=True, exist_ok=True)
            row = (json.dumps({"row": number, "content": "fixture" * (1 + number % 128)}) + "\n").encode()
            file.write_bytes(row)
            paths.append(name)
            bytes_expected += len(row)
            for byte in row:
                checksum = ((checksum * 1099511628211) & ((1 << 64) - 1)) ^ byte
        output = subprocess.run([binary, root], input="\n".join(paths) + "\n", text=True, capture_output=True, check=True)
    samples = {"prior": [], "owned": []}
    for line in output.stdout.splitlines():
        turn, method, byte_count, digest, micros = line.split()
        assert int(turn) == len(samples[method])
        assert (int(byte_count), int(digest)) == (bytes_expected, checksum)
        samples[method].append(int(micros))
    assert all(len(times) == 8 for times in samples.values())
    print(json.dumps({"files": count, "bytes": bytes_expected, "checksum": checksum, "microseconds": samples,
                      "warmMedianMicroseconds": {method: median(times[1:]) for method, times in samples.items()}}, indent=2))


if __name__ == "__main__":
    main()
