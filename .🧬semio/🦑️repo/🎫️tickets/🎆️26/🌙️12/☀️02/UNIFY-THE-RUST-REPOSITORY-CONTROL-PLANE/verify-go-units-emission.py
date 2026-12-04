import hashlib
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time


native, retained, generated = map(Path, sys.argv[1:4])
size = int(sys.argv[4]) if len(sys.argv) > 4 else 120
environment = dict(os.environ, SEMIO_LANGUAGE="en", SEMIO_REPO_PROFILE="1",
                   GOWORK="off", GOTOOLCHAIN="local", GOPROXY="off")

with tempfile.TemporaryDirectory(prefix="go-emit-", dir=generated) as scratch:
    area = Path(scratch)
    root = area / "source"
    root.mkdir()
    (root / "go.mod").write_text("module example.com/emit\n\ngo 1.25\n")
    (root / "go.sum").write_text("")
    for index in range(size):
        package = root / f"p{index:04}"
        package.mkdir()
        imports = "".join(f'import _ "example.com/emit/p{target:04}"\n'
                          for target in range(max(0, index - 2), index))
        (package / "source.go").write_text("package fixtures\n" + imports)
        (package / "helper.h").write_text("/* included package header */\n")

    products = []
    for name, binary in (("native", native), ("retained", retained)):
        output = area / name
        start = time.monotonic()
        command = [binary, "units", "emit", "bazel", "--for=go", "--root", root, "--out", output]
        with subprocess.Popen(command, env=environment, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as child:
            try:
                stdout, stderr = child.communicate(timeout=360)
            except subprocess.TimeoutExpired:
                child.send_signal(signal.SIGINT)
                try:
                    stdout, stderr = child.communicate(timeout=15)
                except subprocess.TimeoutExpired:
                    child.kill()
                    stdout, stderr = child.communicate()
        elapsed = time.monotonic() - start
        log = stderr.decode()
        (generated / f"go-unit-emission-{name}.log").write_text(log)
        assert child.returncode == 0, log
        assert ("units.native-bazel-emit.served" in log) == (name == "native"), log
        files = {path.relative_to(output).as_posix(): path.read_bytes()
                 for path in output.rglob("*") if path.is_file()}
        text = files["BUILD.bazel"]
        assert len(files) == size + 2
        assert text.count(b"repo_unit(\n") == size
        assert text.count(b"dep_srcs = [") == size - 1
        products.append(files)
        print(f"{name} {elapsed:.3f}s {len(files)} files {len(text)} build bytes {hashlib.sha256(text).hexdigest()}",flush=True)

    assert products[0] == products[1]
