from pathlib import Path
import os
import subprocess
import sys

ticket = Path(__file__).resolve().parent
output = ticket / '🗑️generated/vdi-playwright'
play = Path('🏢️semio-tech/🎡️play')
node = ['repo', 'tools', 'exec', '--light', 'node', '--']
resolver = (
    'const {createRequire}=require("module");'
    'const {resolve,dirname,join}=require("path");'
    'const r=createRequire(resolve(process.argv[1]));'
    'console.log(join(dirname(r.resolve("playwright/package.json")),"cli.js"));'
)
result = subprocess.run(node + ['-e', resolver, str(play / 'package.json')], capture_output=True, check=True, text=True)
cli = next(line for line in result.stdout.splitlines() if Path(line).name == 'cli.js' and Path(line).parent.name == 'playwright')
environment = {**os.environ, 'PLAYWRIGHT_BASE_URL': 'http://127.0.0.1:6033', 'SEMIO_TECH_PLAY_SCOPE': 'standards'}
browser_cache = Path('.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright').resolve()
environment.setdefault('PLAYWRIGHT_BROWSERS_PATH', str(browser_cache))
config = play / '🔨️modules/🧪️e2e/🎚️config/🟦️.ts'
command = node + [cli, 'test', '--config', str(config), '--output', str(output),
                  '--grep', 'VDI source correction is retained by the hosted editor', '--workers', '1', '--retries', '0']
if '--list' in sys.argv[1:]:
    command.append('--list')
else:
    while True:
        wait = subprocess.run(['repo', 'serve', 'wait', os.environ.get('NORM_PLAY_SERVICE', 'norms-standards'), '--timeout=45', '--json'])
        if wait.returncode == 0:
            break
        if wait.returncode != 3:
            sys.exit(wait.returncode)
subprocess.run(command, env=environment, check=True)
