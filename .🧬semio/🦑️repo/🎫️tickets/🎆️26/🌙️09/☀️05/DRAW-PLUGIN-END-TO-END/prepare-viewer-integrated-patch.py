from pathlib import Path
import argparse
import hashlib
import re

parser = argparse.ArgumentParser()
parser.add_argument("patches", nargs="+", type=Path)
parser.add_argument("--apply-sha")
args = parser.parse_args()
root = Path.cwd().resolve()
hunk = re.compile(r"@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@(?: .*)?\n")
changes = {}
digest = hashlib.sha256()

def source_path(line, marker):
    assert line.startswith(marker), line
    relative = line[len(marker):].rstrip("\n")
    assert relative and not any(segment in ("", ".", "..", "AGENTS.md", ".git") for segment in relative.split("/"))
    path = root / relative
    assert path.is_relative_to(root) and path.resolve() == path
    assert len(str(path)) <= 256, path
    return path

for patch in args.patches:
    data = patch.read_bytes()
    digest.update(data)
    lines = data.decode("utf-8").splitlines(keepends=True)
    at = 0
    while at < len(lines):
        old_name, new_name = lines[at:at + 2]
        new_file = old_name == "--- /dev/null\n"
        path = source_path(new_name, "+++ b/")
        assert new_file or source_path(old_name, "--- a/") == path
        earlier = changes.get(path)
        assert not new_file or (earlier is None and not path.exists()), path
        original = earlier[1] if earlier else None if new_file else path.read_bytes()
        baseline = earlier[0] if earlier else original
        digest.update(b"\0")
        digest.update(original or b"")
        eol = b"\r\n" if original and b"\r\n" in original else b"\n"
        source = [] if original is None else original.decode("utf-8").replace("\r\n", "\n").splitlines(keepends=True)
        result = []
        cursor = 0
        at += 2
        while at < len(lines) and not lines[at].startswith("--- "):
            bounds = hunk.fullmatch(lines[at])
            assert bounds, (path, lines[at])
            before_at, before_len, after_at, after_len = (int(value or 1) for value in bounds.groups())
            before_at = before_at - 1 if before_len else before_at
            after_at = after_at - 1 if after_len else after_at
            assert cursor <= before_at <= len(source), path
            result.extend(source[cursor:before_at])
            assert len(result) == after_at, (path, len(result), after_at)
            cursor = before_at
            at += 1
            added = 0
            while at < len(lines) and (cursor - before_at < before_len or added < after_len):
                prefix, line = lines[at][0], lines[at][1:]
                assert prefix in " +-", (path, lines[at])
                if prefix in " -":
                    assert cursor < before_at + before_len and source[cursor] == line, (path, cursor + 1)
                    cursor += 1
                if prefix in " +":
                    assert added < after_len, (path, lines[at])
                    result.append(line)
                    added += 1
                at += 1
            assert cursor - before_at == before_len and added == after_len, path
        result.extend(source[cursor:])
        updated = "".join(result).encode("utf-8").replace(b"\n", eol)
        assert original != updated, path
        changes[path] = (baseline, updated)

sha = digest.hexdigest()
print(f"{len(changes)} files, current anchors {sha}")
if args.apply_sha is not None:
    assert args.apply_sha == sha
    for path, (original, _) in changes.items():
        assert (path.read_bytes() if path.exists() else None) == original
    for path, (original, updated) in changes.items():
        if original is None:
            path.parent.mkdir(parents=True, exist_ok=True)
            with path.open("xb") as destination:
                destination.write(updated)
        else:
            assert path.read_bytes() == original
            path.write_bytes(updated)
