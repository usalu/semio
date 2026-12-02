import argparse
import hashlib
from pathlib import Path

FILES = (
    "🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs",
    "🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs",
    "🧰️framework/🔨️modules/🧵️job/🛬️receiving/🎟️state/🦀️.rs",
    "🧰️framework/🔨️modules/🧵️job/🏭️construction/🧪️tests/🦀️.rs",
)
parser = argparse.ArgumentParser()
parser.add_argument("live", type=Path)
parser.add_argument("prepared", type=Path)
args = parser.parse_args()
valid = True
for name in FILES:
    hashes = [hashlib.sha256((root / name).read_bytes()).hexdigest() for root in (args.live, args.prepared)]
    matches = hashes[0] == hashes[1]
    print(f"{name} live={hashes[0]} prepared={hashes[1]} match={matches}")
    valid &= matches
raise SystemExit(0 if valid else 1)
