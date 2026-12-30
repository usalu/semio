"""🧊️ Freezes `~/raster-integrated` into one patch, `NAME.patch`, with `NAME.reverse.patch` to back it out and `NAME.sha256` (base and landed digest of every file). `verify NAME live|base` checks a tree."""
import gzip, hashlib, io, json, pathlib, subprocess, sys, tarfile

TICKET = pathlib.Path(__file__).resolve().parent
REPO = TICKET.parents[6]
OUT = pathlib.Path.home() / "raster-integrated"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() else "-"


def table(name):
    rows = [line.split(" ", 2) for line in (TICKET / f"{name}.sha256").read_text(encoding="utf-8").splitlines()]
    return {path: (base, landed) for base, landed, path in rows}


def tree_digest(entries):
    total = hashlib.sha256()
    for path, value in sorted(entries.items()):
        total.update(f"{value} {path}\n".encode())
    return total.hexdigest()


def difference(path, old, new):
    removed = "b/" + path + "\t1970-01-01 00:00:00 +0000"
    result = subprocess.run(
        ["diff", "-u", "--label", "a/" + path if old.is_file() else "/dev/null", "--label", "b/" + path if new.is_file() else removed,
         str(old if old.is_file() else "/dev/null"), str(new if new.is_file() else "/dev/null")],
        capture_output=True,
    )
    assert result.returncode == 1, (path, result.stderr)
    return result.stdout


def archive(target, paths):
    """🗜️ The base and landed contents `land.py` merges from, byte-stable for equal input."""
    with target.open("wb") as raw, gzip.GzipFile(filename="", mode="wb", fileobj=raw, mtime=0) as packed, tarfile.open(mode="w", fileobj=packed, format=tarfile.PAX_FORMAT) as tar:
        for path in paths:
            for side in ("base", "new"):
                source = OUT / side / path
                if source.is_file():
                    content = source.read_bytes()
                    member = tarfile.TarInfo(f"{side}/{path}")
                    member.size = len(content)
                    tar.addfile(member, io.BytesIO(content))


def freeze(name):
    files = json.loads((OUT / "manifest.json").read_text(encoding="utf-8"))["files"]
    text, back, rows = b"", b"", {}
    for path in files:
        old, new = OUT / "base" / path, OUT / "new" / path
        rows[path] = (digest(old), digest(new))
        if rows[path][0] != rows[path][1]:
            text += difference(path, old, new)
            back += difference(path, new, old)
    (TICKET / f"{name}.patch").write_bytes(text)
    (TICKET / f"{name}.reverse.patch").write_bytes(back)
    archive(TICKET / f"{name}.trees.tar.gz", [path for path, (before, after) in sorted(rows.items()) if before != after])
    (TICKET / f"{name}.sha256").write_text("".join(f"{base} {landed} {path}\n" for path, (base, landed) in sorted(rows.items())), encoding="utf-8")
    print(f"patch {digest(TICKET / (name + '.patch'))} files {sum(a != b for a, b in rows.values())}")
    print(f"reverse {digest(TICKET / (name + '.reverse.patch'))}")
    print(f"base tree {tree_digest({p: a for p, (a, _) in rows.items()})}")
    print(f"landed tree {tree_digest({p: b for p, (_, b) in rows.items()})}")
    print(f"trees {digest(TICKET / (name + '.trees.tar.gz'))}")


def verify(name, side, root):
    rows = table(name)
    actual = {path: digest(root / path) for path in rows}
    wrong = [path for path, values in rows.items() if actual[path] != values[0 if side == "base" else 1]]
    print(f"{side} tree {tree_digest(actual)}: {len(rows) - len(wrong)}/{len(rows)} files match")
    for path in wrong:
        print("differs", path)
    sys.exit(1 if wrong else 0)


if __name__ == "__main__":
    if sys.argv[1] == "verify":
        verify(sys.argv[2], sys.argv[3], pathlib.Path(sys.argv[4]) if len(sys.argv) > 4 else REPO)
    freeze(sys.argv[1])
