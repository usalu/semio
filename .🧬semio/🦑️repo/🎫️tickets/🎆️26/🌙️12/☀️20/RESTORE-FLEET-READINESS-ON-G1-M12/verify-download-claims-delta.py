"""🧷 Escrow a verified candidate delta against an independently observed Git base."""

import hashlib
import os
from pathlib import Path
import re
import subprocess
import sys


def git(arguments, data=b""):
    """📚 Use Git's read-only object and patch commands."""
    return subprocess.run(
        ["repo", "tools", "exec", "--light", "git", "--", *arguments],
        input=data, capture_output=True, check=True, timeout=30,
        env=dict(os.environ, GIT_OPTIONAL_LOCKS="0"),
    ).stdout


def apply_hunks(base, patch):
    """🧩 Reconstruct the target bytes from the old bytes and unified hunks."""
    source = base.splitlines(keepends=True)
    lines = patch.splitlines(keepends=True)
    headers = [i for i, line in enumerate(lines) if line.startswith(b"@@ ")]
    assert headers
    result = []
    offset = 0
    for begin, end in zip(headers, [*headers[1:], len(lines)]):
        ranges = re.fullmatch(rb"@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@[^\n]*\n", lines[begin])
        assert ranges
        old_count = int(ranges[2] or 1)
        new_count = int(ranges[4] or 1)
        previous = int(ranges[1]) - (old_count != 0)
        assert previous >= offset
        result.extend(source[offset:previous])
        assert len(result) == int(ranges[3]) - (new_count != 0)
        consumed = []
        added = []
        for line in lines[begin + 1:end]:
            assert line[:1] in (b" ", b"-", b"+")
            if line[:1] != b"+":
                consumed.append(line[1:])
            if line[:1] != b"-":
                added.append(line[1:])
        offset = previous + old_count
        assert consumed == source[previous:offset] and len(added) == new_count
        result.extend(added)
    return b"".join([*result, *source[offset:]])


source = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects/download-claims.ts")
reference = "f7277870b18d964408cebef473913eea67e1f6ed"
old = git(["cat-file", "blob", f"{reference}:{source}"])
new = source.read_bytes()
assert hashlib.sha256(old).hexdigest() == "0706f4563a48302b935b631aa2d85f479fc33466abc688c2b5475e1e1f826204"
assert hashlib.sha256(new).hexdigest() == "e57d22e01fb0b4555bb3c270d84704f6113db71f2d169de43c57a69461c1aa4a"
assert old.endswith(b"\n") and new.endswith(b"\n")
patch = git(["diff", "--binary", "--full-index", "--no-ext-diff", "--no-textconv", reference, "--", str(source)])
stats = git(["apply", "--numstat", "-"], patch).decode().split("\t", 2)
assert len(stats) == 3 and all(value.isdecimal() for value in stats[:2])
assert apply_hunks(old, patch) == new == source.read_bytes()
destination = Path(sys.argv[1]).resolve()
assert destination.parent == (Path.home() / ".local/share/semio/replica-recovery").resolve()
assert destination.name.startswith("g1-m12-20261227-")
destination.mkdir(mode=0o700)
path = destination / "download-claims.patch"
with os.fdopen(os.open(path, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600), "wb") as output:
    output.write(patch)
print(f"Verified {len(patch)} patch bytes, SHA-256 {hashlib.sha256(patch).hexdigest()}, Git numstat {stats[:2]}")
