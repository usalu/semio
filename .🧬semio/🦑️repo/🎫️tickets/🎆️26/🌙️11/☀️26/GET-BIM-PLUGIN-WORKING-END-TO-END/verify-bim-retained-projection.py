"""🪞 Check that an authenticated BIM projection removed only generated build outputs."""
import argparse
import hashlib
import itertools
import json
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("workspace", type=Path)
parser.add_argument("parent", type=Path)
parser.add_argument("parent_digest")
parser.add_argument("result", type=Path)
parser.add_argument("result_digest")
args = parser.parse_args()
schema = (
    args.workspace
    / "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json"
)
policy = json.loads(schema.read_text(encoding="utf-8"))["definitions"]["Protocol"]["const"]
directory_shapes = policy["generatedOutputDirectories"]
link_directories = set(policy["generatedOutputLinkDirectories"])
global_links = set(policy["linkEverywhere"])


def ledger(root, expected):
    """🔐 Check a retained ledger against the named digest and workspace."""
    receipt = json.loads((root / policy["receiptName"]).read_text(encoding="utf-8"))
    row_file = root / policy["rowsName"]
    with row_file.open("rb") as stream:
        measured = hashlib.file_digest(stream, "sha256").hexdigest()
    if measured != expected or receipt["digest"] != expected or root.name != expected[:policy["idCharacters"]]:
        raise SystemExit(f"Receipt does not bind the exact row ledger: {root}")
    if Path(receipt["origin"]) != args.workspace.resolve():
        raise SystemExit(f"Receipt does not bind the original workspace: {root}")
    return row_file


def generated(row):
    """🧹 Match directory ancestors and generated symbolic-link paths from policy."""
    kind, path, *_ = row.split("\t")
    parts = path.split("/")
    for size in range(1, len(parts)):
        for shape in directory_shapes:
            if len(shape) <= size and all(
                rule == "*" or rule == entry
                for rule, entry in zip(shape, parts[size - len(shape):size], strict=True)
            ):
                return True
    return kind == "l" and parts[-1] not in global_links and bool(link_directories.intersection(parts))


parent = ledger(args.parent, args.parent_digest)
result = ledger(args.result, args.result_digest)
kept = 0
with parent.open(encoding="utf-8", newline="") as original, result.open(encoding="utf-8", newline="") as projected:
    expected_rows = (line for line in original if not generated(line.rstrip("\n")))
    for expected, actual in itertools.zip_longest(expected_rows, projected):
        if expected != actual:
            raise SystemExit(f"Projection differs after {kept} retained rows")
        kept += 1
with parent.open(encoding="utf-8") as original:
    removed = sum(1 for _ in original) - kept
if removed == 0:
    raise SystemExit("The parent and projection contain the same rows")
print(f"Verified {kept:,} unchanged rows and {removed:,} removed generated rows")
