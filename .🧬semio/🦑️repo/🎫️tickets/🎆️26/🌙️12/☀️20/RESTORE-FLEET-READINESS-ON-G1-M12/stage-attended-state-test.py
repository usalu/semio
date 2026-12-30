"""🧪 Run the reviewed attended-state filesystem test in the isolated n5 stage."""

import difflib
import hashlib
from pathlib import Path
import tempfile

TICKET = Path(__file__).parent
GENERATED = TICKET / "🗑️generated"
ROOT = GENERATED / "n5" / "tree"
REL = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon")
BASE = "ae9631fe4fbbb48973b5bc750e59756617e92439d9fda554039d07729ace2266"
MODULE = "f0324323f5f66a87fdb75d0b7dad9a480e4a45cbb5db56471397c459bdcc431e"


def sha(data):
    """🔏 Pin reviewed stage source and receipt module."""
    return hashlib.sha256(data).hexdigest()


def main():
    """🧩 Add only a #[cfg(test)] module, with no runtime observer or release hook."""
    daemon = ROOT / REL / "🦀️.rs"
    module = ROOT / REL / "🧾️attended" / "🦀️.rs"
    before = daemon.read_bytes()
    proposed = (TICKET / "attended-state.rs.txt").read_bytes()
    if sha(before) != BASE or sha(proposed) != MODULE or module.exists() or module.is_symlink():
        raise ValueError("reviewed attended-state fixture inputs changed")
    if len(str(module.absolute())) > 256 or not daemon.parent.resolve().is_relative_to(ROOT.resolve()):
        raise ValueError("unsafe stage module path")
    anchor = "#[path = \"🌿️git-glue/🦀️.rs\"]\n"
    source = before.decode()
    if source.count(anchor) != 1:
        raise ValueError("unexpected n5 module layout")
    after = source.replace(anchor, "#[cfg(test)]\n#[path = \"🧾️attended/🦀️.rs\"]\nmod attended;\n" + anchor)
    patch = "".join(difflib.unified_diff(source.splitlines(keepends=True), after.splitlines(keepends=True), f"a/{REL}/🦀️.rs", f"b/{REL}/🦀️.rs"))
    patch += "".join(difflib.unified_diff([], proposed.decode().splitlines(keepends=True), "/dev/null", f"b/{REL}/🧾️attended/🦀️.rs"))
    with (GENERATED / "attended-state-n5-tests.patch").open("x", encoding="utf-8") as file:
        file.write(patch)
    if daemon.read_bytes() != before:
        raise ValueError("n5 changed during fixture preparation")
    module.parent.mkdir()
    with module.open("xb") as file:
        file.write(proposed)
    with tempfile.NamedTemporaryFile(dir=daemon.parent, prefix=".n5-", delete=False) as file:
        temporary = Path(file.name)
        file.write(after.encode())
    temporary.replace(daemon)
    print("daemon", sha(after.encode()), "module", sha(proposed), "patch", sha(patch.encode()))


if __name__ == "__main__":
    main()
