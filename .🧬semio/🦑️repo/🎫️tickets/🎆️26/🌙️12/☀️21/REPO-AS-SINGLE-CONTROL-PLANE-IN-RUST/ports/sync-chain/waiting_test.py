"""🧪️ waiting_test.py: builds a small saved state and a tree by hand and compares every answer of waiting.py with the written expectation. No real file is used."""
import hashlib, json, os, pathlib, struct, subprocess, sys, tempfile

TOOL = pathlib.Path(__file__).with_name("waiting.py")
CASES = [  # path, common, ours, theirs, expected
    ("same.txt", b"a", b"b", b"b", "same"),
    ("gone-both.txt", b"a", None, None, "same"),
    ("untouched.txt", b"a", b"a", b"b", "untouched"),
    ("untouched-delete.txt", b"a", b"a", None, "untouched"),
    ("new/ä.txt", None, None, b"b", "new"),
    ("both.txt", b"a", b"c", b"b", "both"),
    ("both-size.txt", b"a", b"longer", b"b", "both"),
    ("both-delete.txt", b"a", b"c", None, "both"),
    ("deleted.txt", b"a", None, b"b", "deleted"),
    ("unknown.txt", None, b"c", b"b", "unknown"),
    ("link", "x", "x", "y", "untouched"),
    ("file-became-link", b"a", "x", b"b", "both"),
    ("folder", b"a", "/", b"b", "both"),
    ("env/.env", b"a", b"c", b"b", "skipped"),
    ("env/.env.local", b"a", b"c", b"b", "skipped"),
    (".git/index", b"a", b"c", b"b", "never"),
    ("sub/.git/config", None, None, b"b", "never"),
    ("secrets/key", b"a", b"c", b"b", "skipped"),
]


def state(cases):
    count, page, starts, lengths = len(cases), b"", [], []
    for path, *_ in cases:
        starts.append(float(len(page)))
        lengths.append(len(path.encode()))
        page += path.encode()

    def table(name, contents, gone):
        flags = bytes((1 | (3 if isinstance(row, str) else 1) << 1) if row is not None else gone for row in contents)
        sha = b"".join(hashlib.sha256(row).digest() if isinstance(row, bytes) else bytes(32) for row in contents)
        sizes = struct.pack(f"<{count}d", *(len(row) if isinstance(row, bytes) else 0 for row in contents))
        targets = b"".join(struct.pack("<2I", at, len(row)) + row.encode() for at, row in enumerate(contents) if isinstance(row, str))
        return {f"{name}.flags": flags, f"{name}.bytes": sizes, f"{name}.sha": sha, f"{name}.targets": targets}

    parts = {"origins": b"m1\nm2", "book.starts": struct.pack(f"<{count}d", *starts), "book.lengths": struct.pack(f"<{count}H", *lengths), "book.pages": page}
    parts |= table("files", [case[1] for case in cases], 0) | table("queue", [case[3] for case in cases], 5)
    parts |= {"queue.ids": struct.pack(f"<{count}i", *range(count)), "queue.origin": struct.pack(f"<{count}H", *([1] * count)), "queue.ms": struct.pack(f"<{count}d", *([1e12] * count))}
    payload = b"".join(struct.pack("<24sQ", name.encode(), len(data)) for name, data in parts.items()) + b"".join(parts.values())
    return struct.pack("<8s6IQ", b"SEMIOSNP", 1, 1, count, count, count, len(parts), len(payload)) + hashlib.sha256(payload).digest() + bytes(24) + payload


def run(root, *more):
    return subprocess.run([sys.executable, "-I", TOOL, "--root", root, *more], capture_output=True, text=True)


with tempfile.TemporaryDirectory() as root:
    top = pathlib.Path(root)
    for path, _, ours, *_ in CASES:
        file = top / path
        file.parent.mkdir(parents=True, exist_ok=True)
        if ours == "/":
            file.mkdir()
        elif isinstance(ours, str):
            file.symlink_to(ours)
        elif ours is not None:
            file.write_bytes(ours)
            if path.startswith(("env/", "secrets/")):
                file.chmod(0)
    saved = top / ".cache/f/state.ckp"
    saved.parent.mkdir(parents=True)
    saved.write_bytes(state(CASES))
    names = lambda: sorted(str(one) for one in top.rglob("*"))
    before, answer = names(), run(root, "--json", str(top / "out.json"))
    assert answer.returncode == 0, answer.stderr
    found = {row["path"]: row["kind"] for row in json.loads((top / "out.json").read_text("utf-8"))["rows"]}
    (top / "out.json").unlink()
    wrong = {path: (found.get(path), expected) for path, *_, expected in CASES if found.get(path) != expected}
    assert not wrong, wrong
    assert names() == before, "the tree changed"
    assert "both.txt" in run(root, "--list", "both").stdout and "2 waiting" in run(root, "--under", "untouched").stdout
    data = bytearray(saved.read_bytes())
    data[-1] ^= 1
    saved.write_bytes(data)
    assert run(root).returncode != 0, "a damaged state was accepted"
print(f"{len(CASES)} cases, damaged state refused, nothing written")
