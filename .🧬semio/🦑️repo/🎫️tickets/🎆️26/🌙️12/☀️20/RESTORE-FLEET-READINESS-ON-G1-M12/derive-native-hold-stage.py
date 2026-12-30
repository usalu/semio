"""🔧 Prepare the next native test stage without changing the existing stage or checkout."""

import hashlib
import json
from pathlib import Path
import re
import runpy
import subprocess
import sys

TICKET = Path(__file__).parent.resolve()
GENERATED = TICKET / "🗑️generated"
PRIOR = GENERATED / "n5"
NEXT = GENERATED / "n6"
ROOT = Path.cwd().resolve()
helpers = runpy.run_path(str(TICKET / "native-hold-stage.py"))
REPLICA = helpers["REPLICA"]
apply = helpers["apply"]


def sha(data):
    """🔏 Hash exactly the source bytes used for each validation and checkout."""
    return hashlib.sha256(data).hexdigest()


def read_stage():
    """📚 Inherit reviewed generated inputs only if their original live bases still match."""
    manifest = json.loads((PRIOR / "stage.json").read_bytes())
    changed = [
        name for name, old in manifest["bases"].items()
        if sha((ROOT / name).read_bytes()) != old
    ]
    if changed:
        raise ValueError(f"{len(changed)} prior stage bases moved")
    files = {}
    bases = dict(manifest["bases"])
    for path in (PRIOR / "tree").rglob("*"):
        if not path.is_file():
            continue
        name = path.relative_to(PRIOR / "tree").as_posix()
        if path.is_symlink() or (name != "Cargo.lock" and not Path(name).is_relative_to(REPLICA)):
            raise ValueError(f"unapproved inherited stage member {name}")
        files[name] = path.read_text()
    if not set(bases) <= files.keys():
        raise ValueError("the prior stage is incomplete")
    return files, bases


def apply_input(files, bases, path, digest):
    """🧩 Apply one pinned review input without using fuzzy or three-way matching."""
    content = Path(path).read_bytes()
    if sha(content) != digest:
        raise ValueError("review input digest changed")
    for section in re.split(r"(?m)(?=^--- (?:a/|/dev/null$))", content.decode()):
        if not section:
            continue
        before, after, *hunks = section.splitlines(keepends=True)
        if not after.startswith("+++ b/"):
            raise ValueError("invalid review patch target")
        name = after[6:].rstrip("\n")
        member = Path(name)
        fresh = before == "--- /dev/null\n"
        retained_lock = name == "Cargo.lock" and not fresh and name in files and name in bases
        if (not member.is_relative_to(REPLICA) and not retained_lock) or ".." in member.parts or (not fresh and before != "--- a/" + name + "\n"):
            raise ValueError(f"review patch outside the native replica {name}")
        live = ROOT / member
        if fresh:
            if name in files or live.exists() or live.is_symlink():
                raise ValueError(f"review addition already exists {name}")
            original = ""
        elif name not in files:
            if live.is_symlink() or not live.is_file():
                raise ValueError(f"unexpected live native base {name}")
            source = live.read_bytes()
            bases[name] = sha(source)
            original = source.decode()
        else:
            original = files[name]
        files[name] = apply(original, hunks)


def main(arguments):
    """🧪 Materialize the approved inputs only in the ignored n6 stage."""
    if len(arguments) % 2 or not arguments or NEXT.exists():
        raise ValueError("supply patch/digest pairs for a fresh n6 stage")
    sources, bases = read_stage()
    for path, digest in zip(arguments[::2], arguments[1::2]):
        proposed = Path(path).resolve(strict=True)
        if not proposed.is_relative_to(TICKET):
            raise ValueError("native stage patch must live in the ticket")
        apply_input(sources, bases, proposed, digest)
    for name in sources:
        target = NEXT / "tree" / name
        if len(str(target)) > 256:
            raise ValueError("native stage path is too long")
        subprocess.run(["repo", "tools", "exec", "--light", "git", "--", "check-ignore", "--no-index", "--", str(target)], capture_output=True, check=True, timeout=15)
    subprocess.run(["repo", "land", "checkout", str(NEXT), *sorted(bases)], check=True, timeout=90)
    observed = json.loads((NEXT / "stage.json").read_bytes())["bases"]
    if observed != bases:
        raise ValueError("one or more source files moved during stage checkout")
    for name, text in sources.items():
        path = NEXT / "tree" / name
        if path.is_symlink() or not path.parent.resolve().is_relative_to(NEXT):
            raise ValueError("native stage destination escaped")
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open("w" if name in bases else "x") as stream:
            stream.write(text)
        print(name, sha(text.encode()))


if __name__ == "__main__":
    main(sys.argv[1:])
