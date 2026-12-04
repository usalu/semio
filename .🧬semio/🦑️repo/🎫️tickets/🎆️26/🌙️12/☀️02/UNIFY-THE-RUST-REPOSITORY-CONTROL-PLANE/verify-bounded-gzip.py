"""🗜️ Compare the bounded Gzip reader with CPython's zlib on the maintained corpus."""

import argparse
import json
import subprocess
import tempfile
import zlib
from pathlib import Path


HARNESS = '''
use bounded_deflate::{DecodeError, gzip_decode_bounded};
use std::io::{Read, Write};

fn main() {
    let mut args = std::env::args().skip(1);
    let maximum = args.next().unwrap().parse::<usize>().unwrap();
    let stop_after = args.next().unwrap().parse::<u64>().unwrap();
    let polls = std::cell::Cell::new(0);
    let mut source = Vec::new();
    std::io::stdin().read_to_end(&mut source).unwrap();
    let result = gzip_decode_bounded(&source, maximum, &|| {
        polls.set(polls.get() + 1);
        polls.get() > stop_after
    });
    match result {
        Ok(bytes) => std::io::stdout().write_all(&bytes).unwrap(),
        Err(DecodeError::Limit) => std::process::exit(75),
        Err(DecodeError::Cancelled) => std::process::exit(130),
        Err(DecodeError::Invalid(_)) => std::process::exit(2),
    }
}
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("rustc", type=Path)
    parser.add_argument("codec", type=Path)
    parser.add_argument("fixture", type=Path)
    parser.add_argument("scratch", type=Path)
    args = parser.parse_args()
    vectors = json.loads(args.fixture.read_bytes())["gzip"]
    with tempfile.TemporaryDirectory(prefix="bounded-gzip-", dir=args.scratch) as root:
        root = Path(root)
        library, executable, source = (root / name for name in ("libbounded_deflate.rlib", "check", "check.rs"))
        subprocess.run(
            [args.rustc, "--edition=2021", "--crate-name", "bounded_deflate", "--crate-type", "lib", args.codec, "-o", library],
            check=True,
        )
        source.write_text(HARNESS, encoding="utf-8")
        subprocess.run(
            [args.rustc, "--edition=2021", "--extern", f"bounded_deflate={library}", source, "-o", executable],
            check=True,
        )

        def decode(data, maximum, polls=1 << 60):
            return subprocess.run([executable, str(maximum), str(polls)], input=data, capture_output=True, timeout=5)

        members = 0
        malformed = 0
        for row in vectors:
            for member in row["members"]:
                packed = bytes.fromhex(member["hex"])
                expected = zlib.decompress(packed, wbits=31)
                assert len(expected) == row["length"]
                result = decode(packed, len(expected))
                assert (result.returncode, result.stdout) == (0, expected), member["how"]
                if expected:
                    limited = decode(packed, len(expected) - 1)
                    assert (limited.returncode, limited.stdout) == (75, b""), member["how"]
                cancelled = decode(packed, len(expected), polls=0)
                assert (cancelled.returncode, cancelled.stdout) == (130, b""), member["how"]
                broken = bytearray(packed)
                broken[-8] ^= 0x80
                try:
                    zlib.decompress(broken, wbits=31)
                except zlib.error:
                    refused = decode(broken, len(expected))
                    assert (refused.returncode, refused.stdout) == (2, b""), member["how"]
                    malformed += 1
                else:
                    raise AssertionError("independent decoder accepted corrupt CRC")
                members += 1

        store = zlib.compressobj(level=0, wbits=31)
        stored = store.compress(b"x" * 1_000_000) + store.flush()
        mid_member = decode(stored, 1_000_000, polls=5)
        assert (mid_member.returncode, mid_member.stdout) == (130, b"")
    print(json.dumps({"members": members, "corruptCrcRefusals": malformed, "midMemberCancelled": True}))


if __name__ == "__main__":
    main()
