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
    for name in (script.name, 'browser-serial-batch.py', 'browser_preload_provenance.py'):
        (root / name).write_bytes((ticket / name).read_bytes())
    (root / 'wait-for-terminal.zsh').write_text('')
    commands = {
        'ps': 'printf "zsh /tmp/serve-6022.sh\\n"',
        'curl': 'if [ ! -f "$PROBE" ]; then touch "$PROBE"; exit 1; fi',
        'sleep': 'exit 0',
        'repo': '''[ "$1 $2 $3 $5" = 'tools exec --light --' ] || exit 99
case "${6##*/}" in
  validate-process-inventory.py|test-process-machine-matrix.mjs|prepare-process-browser-fixtures.py|validate-process-scenarios.mjs)
    printf '%s\n' "${6##*/}" >> "$PREFLIGHT" ;;
  *) exit 99 ;;
esac''',
        'serve-6022.sh': 'touch "$BOOTED"; exit 1',
        'bun': '''case "${1##*/}:$2:$3:$4" in
  publish-hub.ts:process:--verify:--with-provenance) printf '%s\\n' "$EXPECTED_PROCESS_IDENTITY" ;;
  publish-hub.ts:process-extension-robotic:--verify:--with-provenance) printf '%s\\n' "$EXPECTED_ROBOTIC_IDENTITY" ;;
  activate-published-process.ts:--verify::) printf '%s\\n' "material activation unavailable" > "$VERIFIED"; exit 1 ;;
  *) exit 99 ;;
esac''',
    }
    for name, body in commands.items():
        path = root / name
        path.write_text(f'#!/bin/sh\n{body}\n')
        path.chmod(0o755)
    served = dict(env, PATH=f'{root}{os.pathsep}{os.environ["PATH"]}', V='provided-preview', BUN_BINARY=str(root / 'bun'), BROWSER_PREVIEW_PID=str(os.getpid()), EXPECTED_PROCESS_IDENTITY=f'{"1" * 64} {"2" * 64}', EXPECTED_ROBOTIC_IDENTITY=f'{"3" * 64} {"4" * 64}', PREFLIGHT=str(root / 'preflight'), PROBE=str(root / 'probe'), BOOTED=str(root / 'booted'), VERIFIED=str(root / 'verified'))
    result = subprocess.run(['zsh', str(root / script.name)], env=served, capture_output=True, timeout=10)
    assert result.returncode == 1 and (root / 'verified').read_text().strip() == 'material activation unavailable', (result.returncode, result.stderr)
    assert (root / 'probe').exists() and not (root / 'booted').exists()
    assert not list((root / '🗑️generated').glob('*-grant.log'))
    assert (root / 'preflight').read_text().splitlines() == [
        'validate-process-inventory.py',
        'test-process-machine-matrix.mjs',
        'prepare-process-browser-fixtures.py',
        'validate-process-scenarios.mjs',
    ]
    assert (root / '🗑️generated' / 'provided-preview-group.status').read_text().strip() == 'preview status=1'
with tempfile.TemporaryDirectory(prefix="acceptance-hub-runtime-", dir=generated) as temp:
    root = Path(temp)
    acceptance = root / "acceptance.sh"
    acceptance.write_bytes((ticket / acceptance.name).read_bytes())
    runtime = root / "pinned-bun"
    runtime.write_text('''#!/bin/sh
printf '%s\\n' "$1" >> "$INVOCATIONS"
printf '%064d %064d\\n' 0 0
''')
    curl = root / "curl"
    curl.write_text("#!/bin/sh\nexit 0\n")
    for path in (runtime, curl):
        path.chmod(0o755)
    local = dict(env, PATH=f"{root}{os.pathsep}{os.environ["PATH"]}", BUN_BINARY=str(runtime),
                 BUN_DIR="", ACC_ONLY="hub", ACC_BUILD="", V="pinned-runtime", INVOCATIONS=str(root / "invocations"))
    result = subprocess.run(["zsh", str(acceptance)], env=local, capture_output=True, timeout=10)
    assert result.returncode == 0, (result.returncode, result.stderr)
    assert [Path(entry).name for entry in (root / "invocations").read_text().splitlines()] == [
        "publish-hub.ts", "publish-hub.ts", "activate-published-process.ts"
    ]
print('shell syntax, stage admission, stopped guarded terminal status, and provided Preview reuse passed')
