import sys
from pathlib import Path

output = Path(sys.argv[1])
with output.open("xb") as log:
    for line in sys.stdin.buffer:
        log.write(line)
        log.flush()
        if not (line.startswith(b'{"reason":') and b'"compiler-message"' not in line) and not line.startswith(b'[script] {'):
            sys.stdout.buffer.write(line)
            sys.stdout.buffer.flush()
