import contextlib
import io
import re
import runpy
import shlex
from pathlib import Path
from unittest.mock import Mock, patch


root = next(parent for parent in Path(__file__).resolve().parents if (parent / "🧰️framework").is_dir())
architecture = root / "🎓️teaching/🏛️architecture"
renderer = architecture / "⚡️energy/🏗️authoring/🎬️clip/🖌️render/🐍️.py"
entry = runpy.run_path(str(renderer))
main = entry["main"]
subjects = ("🏗️bim", "🎯️optimization", "📊️excel", "🦗️grasshopper")
examples = [
    example
    for subject in subjects
    for example in re.findall(
        r"^repo \S+ render (.*)$",
        (architecture / subject / "🎬️clip/README.md").read_text(encoding="utf-8"),
        flags=re.M,
    )
]
assert len(examples) == 27
with (
    patch.dict(main.__globals__, compose_videos=Mock()) as scope,
    contextlib.redirect_stdout(io.StringIO()),
    contextlib.redirect_stderr(io.StringIO()),
):
    for example in examples:
        args = shlex.split(example)
        assert main(args) == 0
        videos, options = scope["compose_videos"].call_args
        assert videos == ([args[i + 1] for i, value in enumerate(args) if value == "--video"],)
        for flag in ("language", "audience", "profile"):
            assert options[flag] == args[args.index(f"--{flag}") + 1]
    assert scope["compose_videos"].call_count == len(examples)
print(f"Verified {len(examples)} documented render invocations against the production parser")
