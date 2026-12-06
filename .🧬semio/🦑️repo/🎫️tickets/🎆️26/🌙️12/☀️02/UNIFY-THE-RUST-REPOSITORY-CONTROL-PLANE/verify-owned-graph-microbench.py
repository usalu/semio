"""🧪 Build one bounded benchmark against the exact tested workspace native library."""

import hashlib
import json
from pathlib import Path
import subprocess
import sys


ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
compiler, library = [Path(arg).resolve(strict=True) for arg in sys.argv[1:]]
binary = generated / "owned-graph-read-bench"
subprocess.run([compiler, "--edition=2021", "--crate-name", "measure_owned_graph_bytes", "-Copt-level=3",
                "-L", f"dependency={library.parent}", "--extern", f"semio_framework_filesystem_workspace={library}",
                str(ticket / "measure-owned-graph-bytes.rs"), "-o", binary], check=True, timeout=30)
for rows in (256, 768):
    report = subprocess.check_output([sys.executable, ticket / "run-owned-graph-read-bench.py", binary,
                                      generated / "art", str(rows)], timeout=30, text=True)
    observed = json.loads(report)
    observed.update(workspaceDigest=hashlib.sha256(library.read_bytes()).hexdigest(),
                    benchmarkDigest=hashlib.sha256(binary.read_bytes()).hexdigest())
    (generated / "routes" / f"graph-owned-microbench-{rows}.json").write_text(json.dumps(observed, indent=2) + "\n")
