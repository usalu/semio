"""🧪 Exercise both public profiles with the client pipe held open during dry-run."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

parser = argparse.ArgumentParser()
parser.add_argument("binary", type=Path)
parser.add_argument("root", type=Path)
parser.add_argument("digest")
parser.add_argument("--historical", action="store_true")
args = parser.parse_args()
binary = args.binary.resolve(strict=True)
root = args.root.resolve(strict=True)
fixture = next(root.glob("🧰*/🛍*/🦑*/🔨*/⌨️cli/🧪*/🚪*public-process/mcp-dry-run.json"), None)
if fixture is None and args.historical:
    fixture = next(Path.cwd().glob("🧰*/🛍*/🦑*/🔨*/⌨️cli/🧪*/🚪*public-process/mcp-dry-run.json"))
vector = json.loads(fixture.read_bytes())
ticket = Path(__file__).resolve().parent
env = dict(os.environ, SEMIO_REPO_PROFILE="json", SEMIO_WORKSPACE_ROOT=str(root))

def digest():
    with binary.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

assert digest() == args.digest
prefixes = [[]] if args.historical else vector.get("prefixes", [[]])
cases = ((prefix, profile) for prefix in prefixes for profile in vector["profiles"])
for prefix, profile in cases:
    with tempfile.TemporaryFile(dir=ticket/"🗑️generated") as out, tempfile.TemporaryFile(dir=ticket/"🗑️generated") as err:
        with subprocess.Popen([binary, *prefix, "mcp", profile, "--repo", root, "--dry-run"], cwd=root,
                              env=env, stdin=subprocess.PIPE, stdout=out, stderr=err) as child:
            try:
                status = child.wait(timeout=15)
            finally:
                child.kill()
                child.wait()
        out.seek(0)
        err.seek(0)
        assert status == 0 and not out.read()
        reports = [json.loads(line) for line in err if line.startswith(b"{")]
        initialized = any(row.get("phase") == vector["phase"] for report in reports for row in report.get("rows", []))
        assert initialized == (not args.historical), (profile, reports)
    if args.historical:
        actual = subprocess.run([binary, *prefix, "mcp", profile, "--repo", root],cwd=root, env=env,
                                input=b"", capture_output=True, timeout=15)
        assert actual.returncode == 1 and b"stage lock, stage cargo" in actual.stderr
    print(json.dumps({"prefix": prefix, "profile": profile, "digest": args.digest, "initialized": initialized,
                      "exitedWithOpenClientPipe": True, "historicalControl": args.historical}))
assert digest() == args.digest
