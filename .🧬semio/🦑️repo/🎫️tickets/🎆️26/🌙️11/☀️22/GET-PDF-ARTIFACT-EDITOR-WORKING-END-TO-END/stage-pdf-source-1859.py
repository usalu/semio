import difflib
import hashlib
import json
from pathlib import Path
import re
import sys

def checked_path(path):
    if len(str(path.absolute()).encode("utf-16-le")) // 2 > 256:
        raise ValueError(f"stage path exceeds 256 UTF-16 units: {path}")
    return path

def patch_group(data):
    lines = data.splitlines(keepends=True)
    offsets = [i for i, line in enumerate(lines) if line.startswith("--- ") and i + 1 < len(lines) and lines[i + 1].startswith("+++ ")]
    for start, end in zip(offsets, offsets[1:] + [len(lines)]):
        old = lines[start][4:].rstrip("\n")
        new = lines[start + 1][4:].rstrip("\n")
        if old.startswith("a/") and new.startswith("b/"):
            old, new = old[2:], new[2:]
        elif old == "/dev/null" and new.startswith("b/"):
            new = new[2:]
        if old not in (new, "/dev/null"):
            raise ValueError(f"unsupported rename: {old} -> {new}")
        target = Path(new)
        if target.is_absolute() or ".." in target.parts:
            raise ValueError(f"unsafe stage target: {target}")
        yield target, old == "/dev/null", lines[start + 2:end]

def patched_text(original, hunk_lines):
    source = original.splitlines(keepends=True)
    patched, source_offset, i = [], 0, 0
    while i < len(hunk_lines):
        header = re.match(r"@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@", hunk_lines[i])
        if not header:
            raise ValueError(f"invalid hunk: {hunk_lines[i]!r}")
        old_line, old_count, _, new_count = header.groups()
        old_start = int(old_line) - (int(old_count or 1) != 0)
        if old_start < source_offset:
            raise ValueError("out-of-order patch")
        patched.extend(source[source_offset:old_start])
        source_offset, i = old_start, i + 1
        retained, emitted = 0, 0
        while i < len(hunk_lines) and not hunk_lines[i].startswith("@@ "):
            line = hunk_lines[i]
            match line[0]:
                case " " | "-":
                    if source_offset >= len(source) or source[source_offset] != line[1:]:
                        raise ValueError(f"exact preimage mismatch at line {source_offset + 1}")
                    source_offset += 1
                    retained += 1
                case "+":
                    pass
                case _:
                    raise ValueError(f"unrecognized patch line: {line!r}")
            if line[0] != "-":
                patched.append(line[1:])
                emitted += 1
            i += 1
        if retained != int(old_count or 1) or emitted != int(new_count or 1):
            raise ValueError("patch hunk count mismatch")
    patched.extend(source[source_offset:])
    return "".join(patched)

def digest(data):
    return hashlib.sha256(data).hexdigest()

def main(stage, inputs):
    manifest = stage / "stage.json"
    initial = manifest.read_bytes()
    meta = json.loads(initial)
    planned = {}
    for patch in inputs:
        for path, added, hunks in patch_group(patch.read_text(encoding="utf-8")):
            destination = checked_path(stage / "tree" / path)
            preimage = checked_path(stage / "base" / path)
            if path in planned:
                raise ValueError(f"path appears in multiple supplied patches: {path}")
            if path.exists() == added:
                raise ValueError(f"live base unexpectedly {'exists' if added else 'is absent'}: {path}")
            base = b"" if added else path.read_bytes()
            updated = patched_text(base.decode("utf-8"), hunks).encode()
            if destination.exists() and destination.read_bytes() != updated:
                raise ValueError(f"stage already has a different candidate for {path}")
            if not added:
                if preimage.exists() and preimage.read_bytes() != base:
                    raise ValueError(f"stage recorded a different base for {path}")
                if str(path) in meta["bases"] and meta["bases"][str(path)] != digest(base):
                    raise ValueError(f"stage manifest recorded a different base for {path}")
                meta["bases"][str(path)] = digest(base)
            planned[path] = (destination, preimage, added, base, updated)
    for path, (_, _, added, base, _) in planned.items():
        if (path.exists() if added else path.read_bytes() != base):
            raise ValueError(f"live base changed during preparation: {path}")
    if manifest.read_bytes() != initial:
        raise ValueError("stage manifest changed during preparation")
    for path, (destination, preimage, added, base, updated) in planned.items():
        for target, payload in [(destination, updated)] + ([] if added else [(preimage, base)]):
            if target.exists():
                if target.read_bytes() != payload:
                    raise ValueError(f"stage file changed during preparation: {target}")
                continue
            target.parent.mkdir(parents=True, exist_ok=True)
            with target.open("xb") as file:
                file.write(payload)
        print(digest(updated), path)
    atomic = checked_path(stage / ".stage-update")
    with atomic.open("x", encoding="utf-8") as file:
        json.dump(meta, file, ensure_ascii=False, indent=1)
        file.write("\n")
    atomic.replace(manifest)

if __name__ == "__main__":
    main(Path(sys.argv[1]), list(map(Path, sys.argv[2:])))
