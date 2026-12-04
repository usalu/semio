"""📖 Compare native help selection, rendering and process wall time under a neutral shell locale."""
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys
import time

old, candidate = map(Path, sys.argv[1:3])
source = Path.cwd()
base = dict(os.environ, LC_ALL='C.UTF-8', LANG='C.UTF-8')
for key in ('SEMIO_LANGUAGE', 'LANGUAGE', 'LC_MESSAGES', 'SEMIO_REPO_PROFILE'):
    base.pop(key, None)
def invoke(binary, args, profile=None):
    env = dict(base, SEMIO_REPO_PROFILE=profile) if profile else base
    return subprocess.run([binary, '--repo', source, *args], env=env, stdout=subprocess.PIPE,
                          stderr=subprocess.PIPE, timeout=10, check=True)
selected = invoke(candidate, ['--help'], '1')
assert b'cli.fast.served' in selected.stderr and b'door.runtime' not in selected.stderr
assert any(invoke(candidate, ['--lang='+tag, '--help']).stdout == selected.stdout for tag in ('en','de'))
before = invoke(old, ['--help'], '1')
assert b'door.runtime' in before.stderr
times = {'previous':[], 'candidate':[]}
for step in range(26):
    runs = [('previous',old),('candidate',candidate)]
    for name,binary in (runs if step%2==0 else reversed(runs)):
        started=time.perf_counter_ns()
        invoke(binary, ['--help'])
        if step: times[name].append((time.perf_counter_ns()-started)/1e6)
print(json.dumps({name: {'samples':len(values),'medianMs':round(statistics.median(values),2),
                         'p95Ms':round(sorted(values)[23],2)} for name,values in times.items()}))
