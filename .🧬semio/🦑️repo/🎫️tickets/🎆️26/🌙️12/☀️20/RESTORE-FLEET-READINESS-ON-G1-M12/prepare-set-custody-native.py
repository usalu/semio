"""🧷 Reconcile the custody-preserving transaction against an exact native base."""

import difflib
import hashlib
from pathlib import Path
import runpy

TICKET = Path(__file__).parent
OUTPUT = TICKET / "🗑️generated"
BASE = runpy.run_path(str(TICKET / "prepare-set-exchange-probe.py"))
SOURCE = BASE["SOURCE"]
PIN = BASE["PIN"]


def main():
    """📦 Prepare one review patch and a runnable scratch source without landing."""
    raw = SOURCE.read_bytes()
    if hashlib.sha256(raw).hexdigest() != PIN:
        raise ValueError("reviewed engine-set source has changed")
    old = raw.decode()
    start = old.index("/// 🧱️ Applies all files")
    end = old.index("#[cfg(test)]", start)
    replacement = (TICKET / "set-custody-native.rs.txt").read_text()
    new = old[:start] + replacement + "\n" + old[end:]
    patch = "".join(difflib.unified_diff(old.splitlines(keepends=True), new.splitlines(keepends=True), f"a/{SOURCE}", f"b/{SOURCE}"))
    with (OUTPUT / "set-custody-native.patch").open("x") as stream:
        stream.write(patch)
    declarations = old[old.index("pub struct File {"):old.index("fn log(")]
    kernel = old[old.index('#[cfg(target_os = "macos")]'):start]
    fixture = (TICKET / "set-custody-native-probe.rs.txt").read_text()
    with (OUTPUT / "sc.rs").open("x") as stream:
        stream.write(fixture + declarations + kernel + replacement)
    print("patchSha256", hashlib.sha256(patch.encode()).hexdigest())
    print("scratchSha256", hashlib.sha256((OUTPUT / "sc.rs").read_bytes()).hexdigest())


if __name__ == "__main__":
    main()
