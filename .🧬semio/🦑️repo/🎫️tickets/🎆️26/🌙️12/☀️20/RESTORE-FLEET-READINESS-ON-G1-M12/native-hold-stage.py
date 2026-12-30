"""🔧 Prepare only the ignored native hold test stage using exact patch contexts."""

from pathlib import Path
import hashlib
import re
import subprocess
import sys

TICKET = Path(__file__).parent.resolve()
GENERATED = TICKET / "🗑️generated"
STAGE = GENERATED / "n5"
PATCHES = ("native-owner-turn.patch", "native-owner-turn-tests.patch")
ROOT = Path.cwd().resolve()
REPLICA = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica")
HUNK = re.compile(r"@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@")


def patches():
    """📜 Parse the exact existing and new files from both native review inputs."""
    result = {}
    for filename in PATCHES:
        content = (GENERATED / filename).read_text()
        for section in re.split(r"(?m)(?=^--- (?:a/|/dev/null$))", content):
            if not section:
                continue
            before, after, *lines = section.splitlines(keepends=True)
            new = before == "--- /dev/null\n"
            if not after.startswith("+++ b/"):
                raise ValueError("invalid native patch target")
            name = Path(after[6:].rstrip("\n"))
            if not name.is_relative_to(REPLICA) or ".." in name.parts:
                raise ValueError("patch path outside replica")
            if name in result or (not new and before != "--- a/" + name.as_posix() + "\n"):
                raise ValueError("inconsistent native patch targets")
            item = STAGE / "tree" / name
            if len(str(item)) > 256:
                raise ValueError("native stage path is too long")
            result[name] = (new, lines)
    return result


def apply(source, lines):
    """🧩 Apply exact hunks to an in-memory copy, refusing displaced contexts."""
    old = source.splitlines(keepends=True)
    replacement = []
    end = 0
    position = 0
    while position < len(lines):
        match = HUNK.match(lines[position])
        if match is None:
            raise ValueError("missing native patch hunk")
        position += 1
        line, expected_old, _, expected_new = match.groups()
        start = max(0, int(line) - 1)
        if start < end:
            raise ValueError("overlapping or displaced native patch hunk")
        removed = []
        inserted = []
        while position < len(lines) and not HUNK.match(lines[position]):
            row = lines[position]
            position += 1
            if row[0] not in " +-":
                raise ValueError("invalid native hunk row")
            if row[0] != "+":
                removed.append(row[1:])
            if row[0] != "-":
                inserted.append(row[1:])
        if len(removed) != int(expected_old or 1) or len(inserted) != int(expected_new or 1):
            raise ValueError("invalid native hunk length")
        if old[start:start + len(removed)] != removed:
            raise ValueError("native patch base changed")
        replacement.extend(old[end:start])
        replacement.extend(inserted)
        end = start + len(removed)
    replacement.extend(old[end:])
    return "".join(replacement)


def main():
    """🧪 Keep source untouched while preparing a managed, local test overlay."""
    if not (ROOT / ".git").exists() or STAGE.exists():
        raise ValueError("run from the existing checkout with no prior n5 stage")
    inputs = patches()
    for name in inputs:
        path = STAGE / "tree" / name
        subprocess.run(["repo", "tools", "exec", "--light", "git", "--", "check-ignore", "--no-index", "--", str(path)], capture_output=True, check=True, timeout=15)
    existing = [str(name) for name, (new, _) in inputs.items() if not new]
    subprocess.run(["repo", "land", "checkout", str(STAGE), *existing], check=True, timeout=90)
    result = []
    for name, (new, lines) in inputs.items():
        path = STAGE / "tree" / name
        before = "" if new else path.read_text()
        after = apply(before, lines)
        result.append((path, new, after))
    for path, new, after in result:
        if path.is_symlink() or not path.parent.resolve().is_relative_to(STAGE):
            raise ValueError("stage destination escapes its root")
        if new:
            path.parent.mkdir(parents=True, exist_ok=True)
        with path.open("x" if new else "w") as stream:
            stream.write(after)
        print(path.relative_to(STAGE), hashlib.sha256(after.encode()).hexdigest())


if __name__ == "__main__":
    main()
