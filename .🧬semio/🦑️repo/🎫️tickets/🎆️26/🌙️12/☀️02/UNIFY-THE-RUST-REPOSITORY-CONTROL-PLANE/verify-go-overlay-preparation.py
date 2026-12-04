import hashlib
import json
import os
from pathlib import Path
import signal
import struct
import subprocess
import sys
import tempfile
import time


native, retained, generated = map(Path, sys.argv[1:4])
modules = int(sys.argv[4]) if len(sys.argv) > 4 else 20
directories = int(sys.argv[5]) if len(sys.argv) > 5 else 1000
environment = dict(os.environ, SEMIO_LANGUAGE="en", SEMIO_REPO_PROFILE="1",
                   GOWORK="off", GOTOOLCHAIN="local", GOPROXY="off")

with tempfile.TemporaryDirectory(prefix="go-prep-", dir=generated) as scratch:
    area = Path(scratch)
    root = area / "source"
    git = root / ".git"
    (git / "objects").mkdir(parents=True)
    (git / "refs" / "heads").mkdir(parents=True)
    (git / "HEAD").write_text("ref: refs/heads/main\n")
    index = b"DIRC" + struct.pack(">II", 2, 0)
    (git / "index").write_bytes(index + hashlib.sha1(index).digest())
    shared = root / "shared"
    shared.mkdir()
    (shared / "go.mod").write_text("module example.com/shared\n\ngo 1.25\n")
    member = shared / "⚡️effects"
    member.mkdir()
    (member / "🐹️.go").write_text("package shared\nfunc Value() int { return 42 }\n")
    for row in range(directories):
        (shared / f"data{row:04}").mkdir()
    for row in range(modules):
        name = f"project{row:02}"
        package = root / name
        package.mkdir()
        (package / "go.mod").write_text(f"module example.com/{name}\n\ngo 1.25\n\n"
                                      "require example.com/shared v0.0.0\nreplace example.com/shared => ../shared\n")
        (package / "main.go").write_text("package fixture\nimport \"example.com/shared\"\nvar Public = shared.Value\n")

    products = []
    candidates = [("native", native), ("retained", retained)]
    if "--retained-first" in sys.argv[6:]:
        candidates.reverse()
    for name, binary in candidates:
        file = area / f"{name}.json"
        timer = time.monotonic()
        command = [binary, "units", "plan", "--for=go", "--root", root, "--json", "--file", file]
        with subprocess.Popen(command, env=environment, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as child:
            try:
                stdout, stderr = child.communicate(timeout=180)
            except subprocess.TimeoutExpired:
                child.send_signal(signal.SIGINT)
                try:
                    stdout, stderr = child.communicate(timeout=15)
                except subprocess.TimeoutExpired:
                    child.kill()
                    stdout, stderr = child.communicate()
        elapsed = time.monotonic() - timer
        log = stderr.decode()
        (generated / f"go-overlay-{name}.log").write_text(log)
        assert child.returncode == 0, log
        assert ("units.native-go-overlay.served" in log) == (name == "native"), log
        assert ("units.go-overlay.retained" in log) == (name == "retained"), log
        graph = json.loads(stdout)
        assert len(graph["units"]) == modules + 1
        shared_unit = next(unit for unit in graph["units"] if unit["id"] == "go:example.com/shared")
        assert shared_unit["sources"] == ["shared/⚡️effects/🐹️.go"]
        products.append((stdout, file.read_bytes()))
        print(f"{name} {elapsed:.3f}s {len(graph['units'])} units {hashlib.sha256(products[-1][1]).hexdigest()}",flush=True)

    assert products[0] == products[1]
