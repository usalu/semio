"""⌨️ Send the queued cancellation keys to the standalone in a native Unix PTY."""
import fcntl
import os
from pathlib import Path
import pty
import re
import select
import signal
import struct
import sys
import termios
import time

dashboard, directory, locale = sys.argv[1:]
artifact = Path(os.environ["SEMIO_TEST_ARTIFACT_DIR"])
controls = re.compile(rb"\x1b\[[0-?]*[ -/]*[@-~]|\x1b\][^\x07]*(?:\x07|\x1b\\)")
capture = bytearray()
pid, terminal = pty.fork()
if pid == 0:
    os.chdir(directory)
    os.environ.update(TERM="xterm-256color", COLORTERM="truecolor")
    os.environ.pop("NO_COLOR", None)
    os.execl(dashboard, dashboard, "--language", locale)
fcntl.ioctl(terminal, termios.TIOCSWINSZ, struct.pack("HHHH", 32, 110, 0, 0))


def expect(english, german=None, seconds=15, since=None):
    """🔎 Wait for text emitted after the most recent keyboard action."""
    marker = (english if locale == "en" or german is None else german).encode()
    start = len(capture) if since is None else since
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        if select.select([terminal], [], [], 0.1)[0]:
            output = os.read(terminal, 65536)
            assert output, marker
            capture.extend(output)
            if b"\x1b[c" in output:
                os.write(terminal, b"\x1b[?62;c")
            if b"\x1b[6n" in output:
                os.write(terminal, b"\x1b[1;1R")
        if marker in controls.sub(b"", capture[start:]):
            return
    raise AssertionError(f"Terminal did not emit {marker!r}")


def chord(key):
    """🎹 Send the prefix and command as separate terminal key events."""
    os.write(terminal, b"\x02")
    time.sleep(0.06)
    os.write(terminal, key)


try:
    expect("New task", "Neue Aufgabe")
    chord(b"n")
    expect("commands", "Befehle")
    for key in b"captured-run":
        os.write(terminal, bytes([key]))
        time.sleep(0.015)
    expect("aptured-run")
    os.write(terminal, b"\r")
    expect("Start", "Starten")
    os.write(terminal, b"\r")
    expect(os.environ["SEMIO_PROOF_QUEUE_OUTPUT"], seconds=45)
    overview = len(capture)
    chord(b"h")
    expect("captured-run")
    os.write(terminal, b"\x1b[F")
    expect("c stop", "c anhalten", since=overview)
    chord(b"c")
    expect("exited", "beendet")
finally:
    (artifact / (locale + "-native-terminal.bin")).write_bytes(capture)
    os.close(terminal)
    try:
        os.kill(pid, signal.SIGTERM)
    except ProcessLookupError:
        pass
    os.waitpid(pid, 0)
