import os
import pty
import subprocess

master, slave = pty.openpty()
try:
    child = subprocess.Popen(
        ["repo", "commit", "check"],
        stdin=subprocess.PIPE,
        stdout=slave,
        stderr=subprocess.PIPE,
        env={**os.environ, "SEMIO_LANGUAGE": "en", "NO_COLOR": ""},
    )
    os.close(slave)
    _, stderr = child.communicate("📊️metric\n".encode(), timeout=30)
    output = os.read(master, 65536).decode()
    assert child.returncode == 1, (child.returncode, output, stderr.decode())
    assert "stdin must not include" in output + stderr.decode(), (output, stderr.decode())
finally:
    os.close(master)
