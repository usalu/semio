"""🛑 Signal a POSIX worker after the kernel confirms it consumed its first input."""
from array import array
import fcntl
import json
import os
import signal
import subprocess
import sys
import termios
import time

executable, argument, prefix, milliseconds = sys.argv[1:]
read_fd, write_fd = os.pipe()
with os.fdopen(read_fd, "rb", buffering=0) as source, os.fdopen(write_fd, "wb", buffering=0) as writer:
    with subprocess.Popen([executable, argument], stdin=source, stdout=subprocess.PIPE) as child:
        try:
            writer.write(prefix.encode())
            pending = array("i", [0])
            deadline = time.monotonic() + int(milliseconds) / 1000
            while True:
                fcntl.ioctl(source, termios.FIONREAD, pending, True)
                if pending[0] == 0:
                    break
                if time.monotonic() >= deadline or child.poll() is not None:
                    raise RuntimeError("Worker did not consume the request prefix")
                time.sleep(.005)
            child.send_signal(signal.SIGINT)
            output, _ = child.communicate(timeout=2)
            print(json.dumps({"exit": child.returncode, "bytes": len(output)}))
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()
