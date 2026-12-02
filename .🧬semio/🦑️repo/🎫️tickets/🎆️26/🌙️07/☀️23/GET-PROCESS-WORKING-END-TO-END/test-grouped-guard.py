#!/usr/bin/env python3
"""🚦 Check stopped guarded wait and grouped stage admission without browsers."""

import os
from pathlib import Path
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
generated = ticket / '🗑️generated'
generated.mkdir(exist_ok=True)
script = ticket / 'run-grouped-browser-acceptance.sh'
subprocess.run(['zsh', '-n', str(script)], check=True)
env = dict(os.environ)
env.pop('SEMIO_HOST_CAPACITY_GRANT', None)
for stage, code in [('light', 1), ('heavy', 1), ('invalid', 2)]:
    result = subprocess.run(['zsh', str(script), '--inner', stage], env=env, capture_output=True)
    assert result.returncode == code, (stage, result.returncode, result.stderr)

with tempfile.TemporaryDirectory(prefix='guard-test-', dir=generated) as temp:
    status = Path(temp) / 'status'
    command = '''
source "$1/wait-for-terminal.zsh"
SEMIO_ADMISSION_STATUS_FILE="$2" python3 "$1/guard-admitted-command.py" python3 -c 'import time; time.sleep(0.5); raise SystemExit(7)' &
pid=$!
kill -STOP "$pid"
sleep 0.1
kill -CONT "$pid"
wait_for_terminal "$pid" "$2"
exit $?
'''
    result = subprocess.run(['zsh', '-c', command, 'guard-test', str(ticket), str(status)], capture_output=True, timeout=10)
    assert result.returncode == 7 and status.read_text().strip() == '7', (result.returncode, result.stderr)

with tempfile.TemporaryDirectory(prefix='grouped-preview-test-', dir=generated) as temp:
    root = Path(temp)
    (root / script.name).write_text(script.read_text())
    (root / 'wait-for-terminal.zsh').write_text('')
    commands = {
        'ps': 'printf "zsh /tmp/serve-6022.sh\\n"',
        'curl': 'if [ ! -f "$PROBE" ]; then touch "$PROBE"; exit 1; fi',
        'sleep': 'exit 0',
        'serve-6022.sh': 'touch "$BOOTED"; exit 1',
        'bun': 'touch "$VERIFIED"; exit 1',
    }
    for name, body in commands.items():
        path = root / name
        path.write_text(f'#!/bin/sh\n{body}\n')
        path.chmod(0o755)
    served = dict(env, PATH=f'{root}{os.pathsep}{os.environ["PATH"]}', V='provided-preview', BUN_BINARY=str(root / 'bun'), BROWSER_PREVIEW_PID=str(os.getpid()), EXPECTED_PROCESS_IDENTITY=f'{"1" * 64} {"2" * 64}', EXPECTED_ROBOTIC_IDENTITY=f'{"3" * 64} {"4" * 64}', PROBE=str(root / 'probe'), BOOTED=str(root / 'booted'), VERIFIED=str(root / 'verified'))
    result = subprocess.run(['zsh', str(root / script.name)], env=served, capture_output=True, timeout=10)
    assert result.returncode == 1 and (root / 'verified').exists() and (root / 'probe').exists() and not (root / 'booted').exists(), (result.returncode, result.stderr)
print('shell syntax, stage admission, and stopped guarded terminal status passed')
