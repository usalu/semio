from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import runpy
import signal
import subprocess

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
observations = json.loads((generated / "live-cut-gap-0657.json").read_text())["rows"]
cohort = json.loads((generated / "live-cut-retention-0658.json").read_text())
helper = runpy.run_path(str(ticket / "journal-tail-audit.py"))
identity = helper["identity"]
store = Path("/Volumes/semio-store/v1/origins")
index = Path.home() / ".local/share/semio/replica-recovery/g1-m12-20261227-index-f283e3ad3fbe16c1"
git = ["repo", "tools", "exec", "--light", "git", "--"]
env = {**os.environ,"GIT_INDEX_FILE":str(index),"GIT_OPTIONAL_LOCKS":"0","GIT_NO_LAZY_FETCH":"1"}
head = "f7277870b18d964408cebef473913eea67e1f6ed"
diff = subprocess.run(git + ["diff","--cached","--raw","--no-renames","-z",head], env=env, check=True, stdout=subprocess.PIPE).stdout
entries = iter(diff.split(b"\0"))
targets = {os.fsdecode(next(entries)): row.rsplit(b" ",1)[1].decode() for row in entries if row}
assert len(targets) == 6573

signal.signal(signal.SIGALRM, helper["expire"])
signal.alarm(35)
matches, counters, pairs = [], Counter(), Counter()
events = bytes_seen = segments = 0
try:
    for origin in sorted(cohort):
        before = observations[origin]
        first, lower = before["cursor"]
        last, limit = before["head"]
        assert 0 <= first <= last and 0 <= lower and 0 <= limit
        assert last - first + 1 == cohort[origin]["segments"]
        segments += last-first+1
        assert segments <= 36
        for number in range(first,last+1):
            path = store / origin / "segments" / f"{number:012}.jsonl"
            start = lower if number == first else 0
            with path.open("rb") as file:
                opened = identity(os.fstat(file.fileno()))
                assert opened == identity(path.stat())
                upper = limit if number == last else opened[2]
                assert start <= upper <= opened[2]
                bytes_seen += upper-start
                assert bytes_seen <= 33_554_432
                if start:
                    file.seek(start-1)
                    assert file.read(1) == b"\n"
                offset = start
                while offset < upper:
                    line = file.readline(min(upper-offset, helper["LINE_LIMIT"]+1))
                    assert line.endswith(b"\n") and len(line) <= helper["LINE_LIMIT"]
                    if line != b"\n":
                        row = json.loads(line)
                        events += 1
                        assert row["version"] == 1 and helper["STAMP"].fullmatch(row["hlc"])
                        if row["path"] in targets:
                            state = targets[row["path"]]
                            op = row["operation"]
                            counters[origin] += 1
                            pairs[(state,op)] += 1
                            assert len(matches) < 4096
                            matches.append({"origin":origin,"segment":number,"offset":offset,"lineSha256":hashlib.sha256(line).hexdigest(),"path":row["path"],"staged":state,"operation":op,"eventSha256":row.get("sha256")})
                    offset += len(line)
                assert opened == identity(os.fstat(file.fileno())) == identity(path.stat()), path
finally:
    signal.alarm(0)
summary = {"segments":segments,"bytes":bytes_seen,"events":events,"overlapEvents":len(matches),"overlapPaths":len({row["path"] for row in matches}),"origins":counters,"pairs":{"/".join(key):n for key,n in pairs.items()}}
destination = generated / "staged-peer-overlap-0807.json"
with destination.open("x") as output:
    json.dump({"summary":summary,"matches":matches},output,ensure_ascii=False)
print(json.dumps(summary,ensure_ascii=False))
