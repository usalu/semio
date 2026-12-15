from pathlib import Path
import hashlib
import json
import os
import subprocess
import tempfile

base = Path(__file__).parent
log = base / "🗑️generated/latest-folded-survey.log"
survey = [json.loads(line) for line in log.read_text().splitlines() if line.startswith('{"counts"')][-1]
environment = dict(os.environ, GIT_OPTIONAL_LOCKS="0")
rows = []
for decision in survey["decisions"]:
    if decision["category"] != "conflict":
        continue
    name = decision["path"]
    local_path = Path(name)
    remote_sha = decision["fleetSha256"]
    if remote_sha is None:
        rows.append((name, "fleet deletion requires reconciliation"))
        continue
    try:
        local = local_path.read_bytes()
        remote = (Path("/Volumes/semio-store/v1/blobs") / remote_sha[:2] / remote_sha).read_bytes()
    except OSError:
        rows.append((name, "content unavailable"))
        continue
    if hashlib.sha256(local).hexdigest() != decision["localSha256"] or hashlib.sha256(remote).hexdigest() != remote_sha:
        rows.append((name, "changed since survey"))
        continue
    ancestor = subprocess.run(["git", "show", "HEAD:" + name], env=environment, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    if ancestor.returncode:
        rows.append((name, "no local base"))
        continue
    if max(map(len, (local, ancestor.stdout, remote))) > 5_000_000 or any(b"\0" in item for item in (local, ancestor.stdout, remote)):
        rows.append((name, "binary or too large"))
        continue
    with tempfile.TemporaryFile(dir=base / "🗑️generated") as left, tempfile.TemporaryFile(dir=base / "🗑️generated") as common, tempfile.TemporaryFile(dir=base / "🗑️generated") as right:
        for stream, data in zip((left, common, right), (local, ancestor.stdout, remote)):
            stream.write(data)
            stream.flush()
            stream.seek(0)
        fds = [stream.fileno() for stream in (left, common, right)]
        process = subprocess.run(["git", "merge-file", "-p", *["/dev/fd/" + str(fd) for fd in fds]], pass_fds=fds, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=environment)
    verdict = "clean three-way merge" if process.returncode == 0 else "overlapping changes" if 0 < process.returncode < 128 else "merge could not be assessed"
    if verdict == "merge could not be assessed":
        print("merge error", process.returncode, "stderr", process.stderr.decode("utf8", "replace")[:200])
    rows.append((name, verdict))

report = base / "📓️merge-survey-3.md"
assert not report.exists()
report.write_text("# Read-Only Conflict Merge Survey\n\nThe fleet hashes and local hashes come from the preceding full-history survey. Each local file was checked against that survey before analysis. Inputs were held in anonymous temporary files; the Git merge output was held only in memory and was not applied or saved. The fleet and local files may have advanced since the observations. A clean merge is not a concurrency guarantee.\n\n" + "\n".join("- `" + name + "`: " + verdict for name, verdict in rows) + "\n")
print("assessed", len(rows), "clean", sum(verdict == "clean three-way merge" for _, verdict in rows), "overlap", sum(verdict == "overlapping changes" for _, verdict in rows))
