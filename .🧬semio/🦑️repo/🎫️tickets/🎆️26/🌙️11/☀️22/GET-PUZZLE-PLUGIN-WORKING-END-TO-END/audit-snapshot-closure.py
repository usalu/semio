"""🧾 Prove a linked artifact compiled only snapshot bytes: every Cargo closure path lies in the snapshot tree and still hashes to the blob it links."""

from argparse import ArgumentParser
from hashlib import sha256
import os
from pathlib import Path
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from puzzle_source_witness import depfile_sources

parser = ArgumentParser()
parser.add_argument("snapshot", type=Path)
parser.add_argument("depfile", type=Path)
options = parser.parse_args()
tree = (options.snapshot / "tree").resolve()
cas = (options.snapshot / "cas").resolve()
sources = depfile_sources(tree, options.depfile.resolve())
mismatched = []
for source in sorted(sources):
    digest = sha256(source.read_bytes()).hexdigest()
    blob = cas / digest[:2] / digest
    if not blob.is_file() or not os.path.samefile(blob, source):
        mismatched.append(source.relative_to(tree).as_posix())
print(f"{len(sources)} closure sources, {len(mismatched)} not matching their snapshot blob")
for name in mismatched[:10]:
    print("  " + name)
raise SystemExit(1 if mismatched else 0)
