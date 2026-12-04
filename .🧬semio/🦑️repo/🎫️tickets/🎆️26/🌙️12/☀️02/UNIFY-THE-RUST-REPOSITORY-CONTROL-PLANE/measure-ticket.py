"""⏱️ Compare equivalent slug and dated ticket lookups end to end."""
import json
from pathlib import Path
import shutil
import statistics
import subprocess
import time

ticket = Path(__file__).resolve().parent
slug = ticket.name
identifier = '2026/12/02/' + slug
executables = [Path(shutil.which('repo')), ticket / '🗑️generated/entry/debug/repo']
for executable in executables:
    durations = {'--slug': [], 'path': []}
    for _ in range(5):
        for flag, text in [('--slug', slug), ('path', identifier)]:
            start = time.perf_counter()
            result = subprocess.run([executable, 'ticket', 'show', *([flag] if flag == '--slug' else []), text, '--json'], capture_output=True, check=True)
            durations[flag].append((time.perf_counter() - start) * 1000)
            assert slug in json.dumps(json.loads(result.stdout))
    print(executable.name, executable.parent.name, {flag:round(statistics.median(values), 2) for flag,values in durations.items()}, flush=True)
