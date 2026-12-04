import hashlib
import os
from pathlib import Path
import signal
import struct
import subprocess
import sys
import tempfile
import time


native, retained, generated = map(Path, sys.argv[1:4])
size = int(sys.argv[4]) if len(sys.argv) > 4 else 500
owned = "--issued-handler" in sys.argv[5:]
environment = dict(os.environ, SEMIO_LANGUAGE="de", SEMIO_REPO_PROFILE="1")

with tempfile.TemporaryDirectory(prefix="wit-emit-", dir=generated) as scratch:
    area = Path(scratch)
    root = area / "source"
    git = root / ".git"
    (git / "objects").mkdir(parents=True)
    (git / "refs" / "heads").mkdir(parents=True)
    (git / "HEAD").write_text("ref: refs/heads/main\n")
    index = b"DIRC" + struct.pack(">II", 2, 0)
    (git / "index").write_bytes(index + hashlib.sha1(index).digest())
    for row in range(size):
        dependency = f"import fixture:p{row-1:04}/iface@1.0.0;" if row else ""
        package = root / f"p{row:04}"
        package.mkdir()
        (package / "world.wit").write_text(
            f"package fixture:p{row:04}@1.0.0; interface iface {{}} world value {{ {dependency} }}\n"
        )

    products = []
    for name, binary in (("native", native), ("issued" if owned else "retained", retained)):
        output = area / name
        start = time.monotonic()
        command = ([binary, "tools", "exec", "--light", "bun", "--",
                    Path(__file__).with_name("verify-retained-unit-emission.ts"), root, output]
                   if name == "issued" else
                   [binary, "units", "emit", "bazel", "--for=wit", "--root", root, "--out", output])
        with subprocess.Popen(command, env=environment, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as child:
            try:
                stdout, stderr = child.communicate(timeout=120)
            except subprocess.TimeoutExpired:
                child.send_signal(signal.SIGINT)
                try:
                    stdout, stderr = child.communicate(timeout=15)
                except subprocess.TimeoutExpired:
                    child.kill()
                    stdout, stderr = child.communicate()
        elapsed = time.monotonic() - start
        log = stderr.decode()
        (generated / f"wit-unit-emission-{name}.log").write_text(log)
        assert child.returncode == 0, log
        assert ("units.native-coordinator.served" in log) == (name == "native"), log
        files = {path.relative_to(output).as_posix(): path.read_bytes()
                 for path in output.rglob("*") if path.is_file()}
        text = files["BUILD.bazel"]
        assert len(files) == size + 2
        assert text.count(b"repo_unit(\n") == size
        assert text.count(b"iface_deps = [") == size - 1
        products.append(files)
        print(f"{name} {elapsed:.3f}s {len(files)} files {len(text)} build bytes {hashlib.sha256(text).hexdigest()}",flush=True)

    assert products[0] == products[1]
