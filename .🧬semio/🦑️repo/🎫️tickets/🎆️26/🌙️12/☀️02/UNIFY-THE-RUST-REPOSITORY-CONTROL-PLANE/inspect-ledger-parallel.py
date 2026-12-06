"""🧪 Exercise one frozen ledger test executable with serial and parallel Rust libtest."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
root = next(parent for parent in ticket.parents if (parent / "Cargo.toml").is_file())
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("binary", type=Path)
parser.add_argument("--trials", type=int, default=20)
parser.add_argument("--threads", type=int, default=16)
parser.add_argument("--output", type=Path, required=True)
args = parser.parse_args()
binary = args.binary.resolve(strict=True)

def sha256():
    with binary.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

def one(artifact, threads):
    env = dict(os.environ, SEMIO_TEST_ARTIFACT_DIR=str(artifact), RUST_BACKTRACE="0")
    result = subprocess.run([binary, "--test-threads", str(threads)], cwd=root, env=env,
                            capture_output=True, text=True, timeout=30)
    text = result.stdout + result.stderr
    failures = re.findall(r"^test (.+?) \.\.\. FAILED$", text, flags=re.MULTILINE)
    message = [line.strip() for line in text.splitlines() if
               "panicked at " in line or "called `Option::unwrap()`" in line or "assertion failed:" in line]
    return {"threads": threads, "exit": result.returncode, "failures": failures, "messages": message}

identity = sha256()
results = []
with tempfile.TemporaryDirectory(prefix="lpt-", dir=generated) as scratch:
    for trial in range(1, args.trials + 1):
        results.append({"trial": trial, **one(Path(scratch), args.threads)})
    results.append({"trial": 1, **one(Path(scratch), 1)})
assert sha256() == identity
args.output.write_text(json.dumps({"binary": str(binary), "sha256": identity, "runs": results}, indent=2) + "\n")
print(json.dumps({"sha256": identity,
                  "parallelFailures": sum(bool(row["exit"]) for row in results[:-1]),
                  "parallelTrials": args.trials,
                  "failedTests": sorted({failure for row in results for failure in row["failures"]}),
                  "serialExit": results[-1]["exit"]}))
