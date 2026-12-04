import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

native, retained, area, fixture_path = map(Path, sys.argv[1:5])
fixture = json.loads(fixture_path.read_text())
with tempfile.TemporaryDirectory(prefix="cpp-", dir=area) as directory:
    area = Path(directory)
    source = area / "source"
    for path, text in fixture["files"].items():
        target = source / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text)
    env = dict(os.environ, SEMIO_LANGUAGE="en", SEMIO_REPO_PROFILE="1",
               TMPDIR=directory, TMP=directory, TEMP=directory)
    result = {}
    for kind, launcher in [("native",native),("retained",retained)]:
        started = time.monotonic()
        command = [launcher,"units","plan","--for=cpp","--root",source,"--json","--file",area/f"{kind}.json"]
        outcome = subprocess.run(command, env=env, capture_output=True, timeout=100)
        (Path(sys.argv[3])/f"cpp-public-{kind}.log").write_bytes(outcome.stderr)
        assert outcome.returncode == 0, (kind, outcome.returncode, outcome.stderr.decode()[-8000:])
        result[kind]=(outcome.stdout,(area/f"{kind}.json").read_bytes())
        if kind == "native":
            assert b"units.native-cpp-plan.served" in outcome.stderr
        print(kind, f"{time.monotonic()-started:.2f} s")
    assert result["native"]==result["retained"]
    graph=json.loads(result["native"][0])
    assert sorted(unit["id"] for unit in graph["units"]) == fixture["units"]
    assert {unit["id"]:unit for unit in graph["units"]}["cpp:core"]["inputs"]==fixture["libraryInputs"]
    assert {unit["id"]:unit for unit in graph["units"]}["cpp:front"]["dependencies"]==fixture["executableEdges"]
    print("CMake fixture graphs and output files are byte-identical")
