from difflib import SequenceMatcher
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory
import argparse
import json
import re

parser = argparse.ArgumentParser()
parser.add_argument("base")
parser.add_argument("base_sha256")
parser.add_argument("left")
parser.add_argument("left_sha256")
parser.add_argument("right")
parser.add_argument("right_sha256")
parser.add_argument("output")
parser.add_argument("--rebase", action="store_true")
parser.add_argument("--base-updates", action="store_true")
args = parser.parse_args()
stages = Path(__file__).parent / "🗑️generated"
for name in (args.base, args.left, args.right, args.output):
    if not re.fullmatch(r"[a-z][a-z0-9-]*", name):
        raise ValueError(f"Invalid stage name {name}")
destination = stages / args.output
if destination.exists():
    raise FileExistsError(destination)

def digest(data):
    return sha256(data).hexdigest()

def verified(path, expected):
    if not path.is_file() or path.is_symlink():
        raise ValueError(f"Expected regular stage input {path}")
    data = path.read_bytes()
    if digest(data) != expected:
        raise ValueError(f"Source digest changed for {path}")
    return data

def files(stage, name, expected):
    rows = json.loads(verified(stages / stage / name, expected))
    result = {}
    for path, *values in rows:
        if path in result or Path(path).drive or chr(92) in path or any(piece in ("", ".", "..") for piece in path.split("/")):
            raise ValueError(f"Invalid stage entry {path}")
        result[path] = values
    return result

if args.base_updates:
    base = {
        path: [live, postimage, args.base]
        for path, (live, _, postimage) in files(args.base, "updates.json", args.base_sha256).items()
    }
else:
    base = files(args.base, "inventory.json", args.base_sha256)
left = files(args.left, "updates.json", args.left_sha256)
if args.rebase:
    onto = files(args.right, "inventory.json", args.right_sha256)
    right = {}
    for path in left:
        live, predecessor, _ = left[path]
        if path not in onto:
            if predecessor != live:
                raise ValueError(f"Unstaged target lacks the patch predecessor for {path}")
            continue
        if onto[path][0] != live:
            raise ValueError(f"Rebase target lacks matching live preimage for {path}")
        right[path] = [live, predecessor, onto[path][1]]
else:
    right = files(args.right, "updates.json", args.right_sha256)

def patch(base_lines, data):
    lines = data.splitlines(keepends=True)
    ops = SequenceMatcher(None, base_lines, lines, autojunk=False).get_opcodes()
    return [(start, end, lines[first:last]) for op, start, end, first, last in ops if op != "equal"]

def intersects(a, b):
    start, end, _ = a
    other_start, other_end, _ = b
    if start == end:
        return other_start <= start <= other_end
    if other_start == other_end:
        return start <= other_start <= end
    return max(start, other_start) < min(end, other_end)

def apply(base_lines, edits):
    result = list(base_lines)
    for start, end, replacement in sorted(edits, key=lambda edit: edit[:2], reverse=True):
        result[start:end] = replacement
    return b"".join(result)

outputs = []
for path in sorted(left.keys() | right.keys()):
    prior = base.get(path)
    deltas = [(stage, rows[path]) for stage, rows in ((args.left, left), (args.right, right)) if path in rows]
    live, parent, _ = deltas[0][1]
    staged_predecessor = prior is not None and prior[:2] == [live, parent]
    target_predecessor = args.rebase and path in onto and onto[path][:2] == [live, parent]
    if not staged_predecessor and not target_predecessor and (parent != live or (prior is not None and prior[0] != live)):
        raise ValueError(f"Candidate predecessor changed for {path}")
    if live is None:
        if Path(path).exists() or Path(path).is_symlink():
            raise ValueError(f"New live path now exists {path}")
    else:
        verified(Path(path), live)
    versions = []
    for stage, (source, old, new) in deltas:
        if (source, old) != (live, parent):
            raise ValueError(f"Conflicting source identities for {path}")
        versions.append(verified(stages / stage / "tree" / path, new))
    data = versions[0]
    if len(versions) == 2 and versions[0] != versions[1]:
        if parent is None:
            raise ValueError(f"Concurrent creation of {path}")
        predecessor_stage = args.base if staged_predecessor else args.right if target_predecessor else None
        predecessor = stages / predecessor_stage / "tree" / path if predecessor_stage else Path(path)
        base_lines = verified(predecessor, parent).splitlines(keepends=True)
        a, b = [patch(base_lines, data) for data in versions]
        if [apply(base_lines, edits) for edits in (a, b)] != versions:
            raise ValueError(f"Cannot reconstruct preimages for {path}")
        if any(intersects(first, second) for first in a for second in b):
            raise ValueError(f"Overlapping source hunks for {path}")
        data = apply(base_lines, a + b)
        print(f"Merged {len(a)} and {len(b)} disjoint hunks in {path}")
    output_parent = onto[path][1] if args.rebase and path in onto else parent
    if digest(data) != output_parent:
        outputs.append(([path, live, output_parent, digest(data)], data))

with TemporaryDirectory(dir=stages, prefix=args.output + ".pending-") as temp:
    pending = Path(temp)
    candidate = pending / "ready"
    candidate.mkdir()
    for (path, _, _, _), body in outputs:
        file = candidate / "tree" / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_bytes(body)
    (candidate / "updates.json").write_text(json.dumps([row for row, _ in outputs], ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    candidate.rename(destination)
print(f"Verified {len(outputs)} output paths")
