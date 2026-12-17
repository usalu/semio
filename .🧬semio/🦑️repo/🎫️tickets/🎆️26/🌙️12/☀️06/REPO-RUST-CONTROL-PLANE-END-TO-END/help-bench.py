"""⏱️ Compares public CLI help bytes, wall time and fast dispatch phases for repo binaries."""

from argparse import ArgumentParser
from hashlib import sha256
from os import environ
from statistics import median
from subprocess import run
from time import perf_counter_ns


parser = ArgumentParser(description=__doc__)
parser.add_argument("binaries", nargs="+")
parser.add_argument("--runs", type=int, default=30)
options = parser.parse_args()
if options.runs < 1:
    parser.error("--runs must be positive")
environment = {**environ, "SEMIO_REPO_PROFILE": "1"}
commands = [
    ["--language=en", "--help"],
    ["bench", "latency", "--language=en", "--help"],
    ["cache", "clear", "--language=de", "--help"],
]

parity_failed = False
for args in commands:
    print(" ".join(args))
    samples = [[] for binary in options.binaries]
    digests = [None] * len(options.binaries)
    indexes = range(len(options.binaries))
    for repeat in range(options.runs + 2):
        for index in reversed(indexes) if repeat % 2 else indexes:
            binary = options.binaries[index]
            start = perf_counter_ns()
            completed = run([binary, *args], env=environment, capture_output=True, check=True)
            wall_ms = (perf_counter_ns() - start) / 1e6
            digest = sha256(completed.stdout).hexdigest()
            if digests[index] is None:
                digests[index] = digest
            if digest != digests[index]:
                raise ValueError(f"{binary} returned inconsistent help for {args}")
            rows = [line.split(b"\t") for line in completed.stderr.splitlines()]
            fast_ms, = (float(row[4]) for row in rows if len(row) == 7 and row[2] == b"selection.fast")
            if repeat >= 2:
                samples[index].append((wall_ms, fast_ms))
    if len(set(digests)) > 1:
        parity_failed = True
        print("  Help bytes differ between the supplied binaries.")
    for binary, results, digest in zip(options.binaries, samples, digests, strict=True):
        wall_ms, fast_ms = map(median, zip(*results, strict=True))
        print(f"  {wall_ms:.3f} ms wall, {fast_ms:.3f} ms selection.fast, sha256 {digest}  {binary}")

raise SystemExit(int(parity_failed))
