import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time


native, retained, fixture, generated = map(Path, sys.argv[1:])
inputs = json.loads(fixture.read_text())
environment = dict(os.environ, SEMIO_LANGUAGE="en", SEMIO_REPO_PROFILE="1",
                   GOWORK="off", GOTOOLCHAIN="local", GOPROXY="off")

with tempfile.TemporaryDirectory(prefix="go-plan-", dir=generated) as scratch:
    root = Path(scratch)
    for path, text in inputs["files"].items():
        file = root / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text)

    products = []
    for name, binary in (("native", native), ("retained", retained)):
        file = root / f"{name}.json"
        start = time.monotonic()
        completed = subprocess.run(
            [binary, "units", "plan", "--for=go", "--root", root, "--json", "--file", file],
            env=environment, capture_output=True, timeout=100, check=False,
        )
        elapsed = time.monotonic() - start
        log = completed.stderr.decode()
        (generated / f"go-plan-{name}.log").write_text(log)
        assert completed.returncode == 0, log
        assert ("units.native-go-plan.served" in log) == (name == "native"), log
        graph = json.loads(completed.stdout)
        assert [unit["id"] for unit in graph["units"]] == inputs["units"]
        products.append((completed.stdout, file.read_bytes()))
        print(f"{name} {elapsed:.3f}s {hashlib.sha256(products[-1][1]).hexdigest()}")

    assert products[0] == products[1]
