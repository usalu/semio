from argparse import ArgumentParser
import os
from pathlib import Path
import re
import subprocess


parser = ArgumentParser()
parser.add_argument("build_log", type=Path)
arguments = parser.parse_args()
build = Path("/private/tmp/rx18/b/debug/build").resolve()
tests = (
    "bucket_click",
    "a_streamed_stroke",
    "flatten_retained_publication",
    "merge_down_retained_publication",
    "history_edits_end_to_end",
    "raster_import_media_appends_layer",
)
matches = []
with arguments.build_log.open(errors="replace") as log:
    for line in log:
        if line.lstrip().startswith("Executable unittests "):
            path = re.search(r"\((/[^\n]+)\)\s*$", line)
            if path and "/semio-s-artifact-raster-raster-editor-tests/" in path[1]:
                matches.append(Path(path[1]).resolve())
[binary] = matches
binary.relative_to(build)
assert binary.is_file() and os.access(binary, os.X_OK)
fixture = Path("✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🥣️companion/📦️packages/🦀️rust")
environment = {**os.environ, "SEMIO_RUNTIME_DIAGNOSTICS": "1", "RUST_MIN_STACK": "67108864"}
result = subprocess.run(
    [binary, *tests, "--nocapture", "--test-threads=2"],
    cwd=fixture,
    env=environment,
    check=False,
)
raise SystemExit(result.returncode)
