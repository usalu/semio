"""🧪 Materialize the exact convergence crate in a compiler-only ticket overlay."""

import hashlib
import json
from pathlib import Path
import re
import runpy

TICKET = Path(__file__).parent
GENERATED = TICKET / "🗑️generated"
PATCH = "666d88e229823e896abe8cf11cfd2db8f23f64a1927f741c56d2a71e7f40165d"


def sha(data):
    """🔏 Identify exact reviewed inputs."""
    return hashlib.sha256(data).hexdigest()


def main():
    """📦 Select the crate core, schema, Rust tests and fixture."""
    raw = (GENERATED / "converge-wired.patch").read_bytes()
    if sha(raw) != PATCH:
        raise ValueError("reviewed convergence patch changed")
    bases = json.loads((GENERATED / "converge-wired-base.json").read_bytes())
    apply = runpy.run_path(str(TICKET / "native-hold-stage.py"))["apply"]
    stage = GENERATED / "cv2"
    files = {}
    selected_bases = {}
    for part in re.split(r"(?m)(?=^--- (?:a/|/dev/null$))", raw.decode()):
        if not part:
            continue
        before, after, *hunks = part.splitlines(keepends=True)
        name = after.removeprefix("+++ b/").rstrip("\n")
        if "🧩️converge/" not in name or name.endswith(".ts"):
            continue
        path = Path(name)
        if path.is_absolute() or ".." in path.parts or len(str((stage / "tree" / path).absolute())) > 256:
            raise ValueError(f"unsafe stage path {name}")
        if before == "--- /dev/null\n":
            if path.exists() or path.is_symlink() or not name.endswith("/held-observation.json"):
                raise ValueError(f"unexpected fixture target {name}")
            source = b""
        else:
            if before != f"--- a/{name}\n":
                raise ValueError(f"mismatched patch target {name}")
            source = path.read_bytes()
            if sha(source) != bases[name]:
                raise ValueError(f"reviewed convergence base moved {name}")
            selected_bases[name] = sha(source)
        files[name] = apply(source.decode(), hunks).encode()
    if len(files) != 4:
        raise ValueError("incomplete convergence crate stage")
    stage.mkdir()
    for name, content in files.items():
        dest = stage / "tree" / name
        dest.parent.mkdir(parents=True, exist_ok=True)
        with dest.open("xb") as file:
            file.write(content)
    metadata = dict(version=1, id="cv2", lane="agent", title="", bases=selected_bases, deletes=[])
    (stage / "stage.json").write_text(json.dumps(metadata, ensure_ascii=False))
    print(json.dumps({name: sha(content) for name, content in files.items()}, ensure_ascii=False))


if __name__ == "__main__":
    main()
