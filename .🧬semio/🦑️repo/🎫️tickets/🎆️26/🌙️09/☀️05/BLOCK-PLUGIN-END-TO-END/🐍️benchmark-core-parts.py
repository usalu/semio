"""📏️ Compare genuine core layouts under the same controlled local transport."""

import argparse
from contextlib import ExitStack
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import shutil
import statistics
import subprocess
from threading import Thread
from time import monotonic, sleep
from urllib.parse import urlparse
from uuid import uuid4


class PartTransport(SimpleHTTPRequestHandler):
    """🐢 Apply a declared rate and header delay to part requests alone."""

    protocol_version = "HTTP/1.1"
    byte_rate = 16 * 1024 * 1024
    header_delay = 0.075

    def log_request(self, code="-", size="-"):
        if isinstance(code, int) and code >= 400:
            super().log_request(code, size)

    def send_head(self):
        if urlparse(self.path).path.endswith(".gzpart"):
            sleep(self.header_delay)
        return super().send_head()

    def copyfile(self, source, outputfile):
        if not urlparse(self.path).path.endswith(".gzpart"):
            shutil.copyfileobj(source, outputfile)
            return
        started = monotonic()
        sent = 0
        while chunk := source.read(64 * 1024):
            sent += len(chunk)
            sleep(max(0, sent / self.byte_rate - (monotonic() - started)))
            try:
                outputfile.write(chunk)
            except (BrokenPipeError, ConnectionResetError):
                return


def main():
    """🧪 Run randomized-order cold-context measurements through real Chrome."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("candidate", type=Path)
    args = parser.parse_args()
    root = Path(__file__).parent.resolve()
    output = root / "🗑️generated" / "core-part-benchmark" / uuid4().hex
    output.mkdir(parents=True)
    subprocess.run(
        ["repo", "tools", "exec", "--light", "bun", "--", str(root / "🧪️stage-core-size-benchmark.ts"), str(args.candidate.resolve(strict=True)), str(output)],
        check=True,
    )
    with ExitStack() as stack:
        servers = [
            stack.enter_context(ThreadingHTTPServer(("127.0.0.1", 0), partial(PartTransport, directory=str(output / str(size)))))
            for size in (20, 8, 4)
        ]
        for server in servers:
            Thread(target=server.serve_forever, daemon=True).start()
            stack.callback(server.shutdown)
        addresses = [f"http://127.0.0.1:{server.server_port}/measure.html" for server in servers]
        measurements = output / "measurements.json"
        subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", str(root / "🧪️run-core-size-benchmark.ts"), *addresses, str(measurements)], check=True)
    samples = json.loads(measurements.read_text())
    for size in (20, 8, 4):
        related = [row["compileMs"] for row in samples if row["partMiB"] == size]
        print(f"{size} MiB median {statistics.median(related):.0f} ms, range {min(related):.0f}–{max(related):.0f} ms")
    print(measurements)


if __name__ == "__main__":
    main()
