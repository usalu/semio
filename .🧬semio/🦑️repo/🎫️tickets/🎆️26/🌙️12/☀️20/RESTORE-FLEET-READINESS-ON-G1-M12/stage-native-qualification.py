"""🛠️ Materialize the reviewed native qualification changes in an ignored Cargo overlay."""

from hashlib import sha256
import json
from pathlib import Path
import re
import runpy
import subprocess

TICKET = Path(__file__).parent.resolve()
GENERATED = TICKET / "🗑️generated"
STAGE = GENERATED / "nq"
PATCH_DIGEST = "d4ecf61e2284ba51dd692c65ac0992ebc167cc87b5576a219e87d7a8f60a37fa"


def digest(data):
    """🔏 Identify exact patch bytes."""
    return sha256(data).hexdigest()


def stage_plan():
    """📐 Bind the immutable patch to its matching live preimages and ignored paths."""
    raw = (GENERATED / "native-qualification-combined.patch").read_bytes()
    if digest(raw) != PATCH_DIGEST:
        raise ValueError("reviewed qualification patch changed")
    bases = json.loads((GENERATED / "native-qualification-combined-base.json").read_bytes())
    apply = runpy.run_path(str(TICKET / "native-hold-stage.py"))["apply"]
    output = {}
    packages = {}
    for part in re.split(r"(?m)(?=^--- a/)", raw.decode()):
        if not part:
            continue
        before, after, *hunks = part.splitlines(keepends=True)
        name = before.removeprefix("--- a/").rstrip("\n")
        path = Path(name)
        dest = STAGE / "tree" / path
        if after != f"+++ b/{name}\n" or path.is_absolute() or ".." in path.parts or len(str(dest)) > 256 or name in output:
            raise ValueError(f"unsafe patch path {name}")
        payload = path.read_bytes()
        if path.is_symlink() or digest(payload) != bases.get(name):
            raise ValueError(f"reviewed worktree preimage changed {name}")
        edited = apply(payload.decode(), hunks).encode()
        output[name] = edited
        if path.name == "Cargo.toml":
            import tomllib
            packages[name] = tomllib.loads(edited.decode())["package"]["name"]
    if len(output) != 11 or output.keys() != bases.keys():
        raise ValueError("stage file inventory disagrees with review")
    for name in output:
        subprocess.run(["repo", "tools", "exec", "--light", "git", "--", "check-ignore", "--no-index", "--", str(STAGE / "tree" / name)], capture_output=True, check=True, timeout=15)
    return bases, output, packages


def main():
    """📦 Write a fresh overlay and independently reread each staged file."""
    bases, output, packages = stage_plan()
    STAGE.mkdir()
    for name, payload in output.items():
        dest = STAGE / "tree" / name
        dest.parent.mkdir(parents=True, exist_ok=True)
        with dest.open("xb") as file:
            file.write(payload)
        if dest.read_bytes() != payload:
            raise ValueError(f"stage readback mismatch {name}")
    metadata = dict(version=1, id="nq", lane="agent", title="Native readiness qualification", bases=bases, deletes=[])
    with (STAGE / "stage.json").open("x") as file:
        json.dump(metadata, file, ensure_ascii=False)
    print(json.dumps({"patch": PATCH_DIGEST, "files": {name: digest(data) for name, data in output.items()}, "packages": packages}, ensure_ascii=False))


if __name__ == "__main__":
    main()
