"""🎛️ Brings the reviewed shared Examples picker into the pinned renderer."""

from hashlib import sha256
from os import chmod, replace
from pathlib import Path
import sys
from tempfile import NamedTemporaryFile


if len(sys.argv) != 4 or sys.argv[3] not in {"--check", "--apply"}:
    raise SystemExit("usage: release-examples-focus.py <workspace> <renderer> --check|--apply")

workspace, renderer = map(Path, sys.argv[1:3])
relative = Path("🧰️framework/🔨️modules/🖱️ui/🧱️elements/🧪️NavbarExampleSelect/🟦️.tsx")
target = renderer / relative
original = "ada66bd264200fbabe8d973e249c992a6816a8e80e7a062b0e2aaa3ecb259619"
reviewed = "a51a8a2425827007b753b7c7b5c7e7406071c3adaabc34e9e0e4bd43f8713033"

if not target.is_file() or target.is_symlink():
    raise SystemExit("Expected a regular pinned Examples picker")
observed = sha256(target.read_bytes()).hexdigest()
if observed == reviewed:
    print(f"Examples picker already matches {reviewed}")
elif observed == original:
    content = (workspace / relative).read_bytes()
    if sha256(content).hexdigest() != reviewed:
        raise SystemExit("The shared Examples picker differs from the reviewed source")
    if sys.argv[3] == "--apply":
        output = Path(__file__).parent / "🗑️generated"
        with NamedTemporaryFile(dir=output, delete=False) as file:
            file.write(content)
            pending = Path(file.name)
        try:
            chmod(pending, target.stat().st_mode & 0o777)
            if sha256(target.read_bytes()).hexdigest() != original:
                raise SystemExit("The pinned Examples picker changed during staging")
            replace(pending, target)
        finally:
            pending.unlink(missing_ok=True)
        print(f"Applied Examples picker {reviewed}")
    else:
        print(f"Reviewed Examples picker {reviewed} is ready")
else:
    raise SystemExit(f"The pinned Examples picker differs from both reviewed states: {observed}")
