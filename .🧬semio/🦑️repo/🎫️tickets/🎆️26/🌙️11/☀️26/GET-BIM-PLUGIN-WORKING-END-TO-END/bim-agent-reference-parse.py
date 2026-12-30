from pathlib import Path
import runpy
import subprocess

scope = runpy.run_path(str(Path(__file__).with_name('bim-agent-reference-stage.py')))
for path, (_, content) in scope['files'].items():
    result = subprocess.run(['repo', 'tools', 'exec', '--light', 'rustup', '--', 'run', 'stable', 'rustfmt', '--edition', '2024', '--config', 'skip_children=true', '--emit', 'stdout'], input=content, text=True, capture_output=True)
    if result.returncode:
        print(path, result.stderr)
        raise SystemExit(result.returncode)
    print('parsed', path)
