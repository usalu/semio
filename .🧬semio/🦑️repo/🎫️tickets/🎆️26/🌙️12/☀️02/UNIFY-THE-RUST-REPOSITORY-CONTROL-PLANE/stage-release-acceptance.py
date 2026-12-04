"""Freeze one paired native binary and source receipt for all interface and planner clients."""
from pathlib import Path
import errno
import shutil
import sys
import tempfile

from release_subject import identify


def stage(candidate, store):
    expected = identify(candidate)
    if not expected["receiptDigest"]:
        raise ValueError("Acceptance requires a source-bound release")
    store.mkdir(parents=True, exist_ok=True)
    target = store / (expected["binaryDigest"][:16] + "-" + expected["receiptDigest"][:16])
    if not target.exists():
        with tempfile.TemporaryDirectory(dir=store) as temporary:
            pending = Path(temporary) / "generation"
            pending.mkdir()
            for source in (candidate, candidate.with_name("release-source.json")):
                shutil.copy2(source, pending / source.name)
            if identify(pending / candidate.name) != expected:
                raise ValueError("Release changed during capture")
            try:
                pending.rename(target)
            except OSError as error:
                if error.errno not in (errno.EEXIST, errno.ENOTEMPTY) and not (
                    sys.platform == "win32" and target.is_dir()
                ):
                    raise
    binary = target / candidate.name
    if target.is_symlink() or identify(binary) != expected:
        raise ValueError("Existing acceptance copy differs from the selected release")
    return binary


if __name__ == "__main__":
    print(stage(Path(sys.argv[1]).absolute(), Path(__file__).parent / "🗑️generated" / "accepted"))
