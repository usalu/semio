"""📋 Check byte-exact output and consumer closure through two public CLIs."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import statistics
import time
import sys

ticket = Path(__file__).resolve().parent
root = next(p for p in ticket.parents if (p / "Cargo.toml").is_file())
current, previous = map(Path, sys.argv[1:])
env = {k: v for k, v in os.environ.items() if not k.startswith("SEMIO_") and k != "REPO_ROOT"}
rows = []
for language in ("en", "de"):
    for json_mode in (False, True):
        flags = ["--repo", str(root), "--lang=" + language, "tools", "list"] + (["--json"] if json_mode else [])
        before, after = [subprocess.check_output([actor, *flags], cwd=root, env=env, timeout=30) for actor in (previous, current)]
        assert after == before and after.endswith(b"\n")
        if json_mode:
            assert json.loads(after)
        timings = {"current": [], "prior": []}
        actors = [("current", current), ("prior", previous)]
        for index in range(7):
            for label, actor in actors[::1 if index % 2 == 0 else -1]:
                read_end, write_end = os.pipe()
                os.close(read_end)
                try:
                    started = time.perf_counter_ns()
                    closed = subprocess.run([actor, *flags], cwd=root, env=env, stdout=write_end, stderr=subprocess.PIPE, timeout=30)
                    timings[label].append((time.perf_counter_ns() - started) / 1e6)
                finally:
                    os.close(write_end)
                assert closed.returncode == 0 and not closed.stderr, (closed.returncode, closed.stderr)
        first_byte = {"current": [], "prior": []}
        for index in range(5):
            for label, actor in actors[::1 if index % 2 == 0 else -1]:
                start = time.perf_counter_ns()
                with subprocess.Popen([actor, *flags], cwd=root, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, bufsize=0) as child:
                    first = child.stdout.read(1)
                    first_byte[label].append((time.perf_counter_ns() - start) / 1e6)
                    rest, errors = child.communicate(timeout=30)
                    assert child.returncode == 0 and not errors and first + rest == before
        rows.append(dict(firstByteMs=first_byte, firstByteMedianMs={label: statistics.median(values) for label, values in first_byte.items()},
                         language=language, json=json_mode, bytes=len(after), sha256=hashlib.sha256(after).hexdigest(),
                         closedPipe=0, closedMs=timings, medianMs={label: statistics.median(values) for label, values in timings.items()}))
with current.open("rb") as handle:
    digest = hashlib.file_digest(handle, "sha256").hexdigest()
(ticket / "🗑️generated/routes" / ("inventory-output-" + digest[:12] + ".json")).write_text(json.dumps(dict(actor=digest, cases=rows), indent=2))
print(rows)
