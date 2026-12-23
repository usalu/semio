#!/usr/bin/env python3
"""📥️ Applies one step of the staged change to the live tree by three-way merging base, live and staged.

apply.py <step> [--check]. A step is written only when all of its files merge; `--check` writes nothing.
Exit code 0 applied or clean, 1 conflicts, 2 usage. Conflicting merges are left in `conflicts/`.
"""
import hashlib
import json
import pathlib
import subprocess
import sys
import tempfile

STAGE = pathlib.Path(__file__).resolve().parent
ROOT = next(parent for parent in STAGE.parents if (parent / "CLAUDE.md").is_file())


def load(name):
    return json.loads((STAGE / name).read_text(encoding="utf-8"))


def merge(live, base, staged):
    with tempfile.TemporaryDirectory() as scratch:
        files = []
        for name, content in (("live", live), ("base", base), ("staged", staged)):
            path = pathlib.Path(scratch) / name
            path.write_bytes(content)
            files.append(str(path))
        done = subprocess.run(["git", "merge-file", "-p", "-L", "live", "-L", "base", "-L", "staged", *files], capture_output=True)
    if done.returncode < 0 or done.returncode > 127:
        raise RuntimeError(done.stderr.decode(errors="replace"))
    return done.returncode, done.stdout


def plan(path, name, digest):
    staged = (STAGE / name).read_bytes()
    target = ROOT / path
    live = target.read_bytes() if target.is_file() else None
    if live == staged:
        return "applied", live, None
    if digest is None:
        return ("new", live, staged) if live is None else ("conflict: the new file already exists", live, staged)
    if live is None:
        return "conflict: the live file is gone", live, staged
    base = (STAGE / "base" / name).read_bytes()
    if hashlib.sha256(base).hexdigest() != digest:
        raise RuntimeError(f"saved base of {path} does not match base.json")
    if live == base:
        return "clean", live, staged
    conflicts, merged = merge(live, base, staged)
    if conflicts:
        return f"conflict: {conflicts} hunk(s)", live, merged
    return ("applied", live, None) if merged == live else ("merged", live, merged)


def main(arguments):
    steps = load("steps.json")
    check = "--check" in arguments
    chosen = [argument for argument in arguments if argument != "--check"]
    if len(chosen) != 1 or chosen[0] not in steps:
        print(f"usage: apply.py <{'|'.join(sorted(steps))}> [--check]", file=sys.stderr)
        return 2
    paths, base = load("paths.json"), load("base.json")
    planned = [(path, *plan(path, paths[path], base[path])) for path in steps[chosen[0]]]
    for path, state, _, _ in planned:
        print(f"{state:12} {path}")
    conflicting = [entry for entry in planned if entry[1].startswith("conflict")]
    if conflicting:
        if not check:
            (STAGE / "conflicts").mkdir(exist_ok=True)
            for path, _, _, content in conflicting:
                (STAGE / "conflicts" / paths[path]).write_bytes(content)
        print(f"{len(conflicting)} conflicting file(s), nothing applied", file=sys.stderr)
        return 1
    if check:
        return 0
    for path, _, live, content in planned:
        if content is None:
            continue
        target = ROOT / path
        if (target.read_bytes() if target.is_file() else None) != live:
            print(f"{path} changed while applying; run the step again", file=sys.stderr)
            return 1
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(content)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
