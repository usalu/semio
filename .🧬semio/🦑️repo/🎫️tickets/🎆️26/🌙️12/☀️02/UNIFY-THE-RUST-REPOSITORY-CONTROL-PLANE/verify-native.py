"""🧪 Run a native build or test against the ticket-local Cargo cache."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True

ticket = Path(__file__).resolve().parent
root = next(parent for parent in ticket.parents if (parent / 'Cargo.toml').exists())
generated = ticket / '🗑️generated'
cargo = Path(os.environ.get('SEMIO_CROSS_CARGO') or shutil.which('cargo')).absolute()
if cargo.resolve().stem == 'rustup':
    cargo = Path(subprocess.check_output([cargo.resolve(), 'which', 'cargo'], cwd=root, text=True).strip())
manifest = root / os.environ.get('SEMIO_TICKET_MANIFEST', 'Cargo.toml')
target = generated / os.environ.get('SEMIO_TICKET_TARGET', 'entry')
snapshot = next((parent for parent in manifest.resolve().parents if (parent / '.snapshot.json').is_file()), None)
if snapshot is not None:
    digest = json.loads((snapshot / '.snapshot.json').read_bytes())['digest']
    if len(digest) != 64 or any(c not in '0123456789abcdef' for c in digest):
        raise ValueError('Invalid source snapshot digest')
    target = target / 'sealed' / digest[:12]
jobs = max(1, int(os.environ.get('SEMIO_TICKET_CARGO_JOBS', '1')))
if 'SEMIO_HOST_CAPACITY_PLAN' in os.environ:
    plan = json.loads(os.environ['SEMIO_HOST_CAPACITY_PLAN'])
    if plan['id'] != os.environ.get('SEMIO_HOST_CAPACITY_GRANT') or plan['jobs'] < 1:
        raise ValueError('Invalid inherited capacity grant')
    jobs = min(jobs, plan['jobs'])
env = dict(os.environ, CARGO_HOME=os.environ.get('SEMIO_TICKET_CARGO_HOME',str(generated/'cargo-home')), CARGO_BUILD_JOBS=str(jobs),
           CARGO_TARGET_DIR=str(target), CARGO_PROFILE_DEV_DEBUG='0',
           SEMIO_TEST_ARTIFACT_DIR=str(generated/'art'), SEMIO_WORKSPACE_ROOT=str(root))
if 'SEMIO_TOOL_BUN' not in env:
    candidates = sorted((root/'.cache/b/t/m/bun').glob('*/bun'))
    if candidates: env['SEMIO_TOOL_BUN'] = str(candidates[0])
if cargo.with_name('rustc').is_file():
    env['RUSTC'] = str(cargo.with_name('rustc'))
if cargo.with_name('rustdoc').is_file():
    env['RUSTDOC'] = str(cargo.with_name('rustdoc'))
if sys.platform == 'darwin':
    from windows_cross_tools import WINDOWS_CROSS_TARGET, configure_windows_cross_tools

    arguments = sys.argv[3:]
    if '--' in arguments:
        arguments = arguments[:arguments.index('--')]
    if f'--target={WINDOWS_CROSS_TARGET}' in arguments or any(
        flag == '--target' and value == WINDOWS_CROSS_TARGET
        for flag, value in zip(arguments, arguments[1:])
    ):
        configure_windows_cross_tools(env, generated)
log = generated / (sys.argv[1] + '.log')
lockfile = generated / os.environ.get("SEMIO_TICKET_LOCK", "lock") / "Cargo.lock"
locked = any(flag in sys.argv[3:] for flag in ("--locked", "--frozen"))
lock_options = [] if locked and "SEMIO_TICKET_LOCK" not in os.environ else ["--config", f"resolver.lockfile-path='{lockfile}'"]
command = [cargo, *lock_options, sys.argv[2], '--offline', '--manifest-path', manifest, *sys.argv[3:]]
for attempt in range(16):
    with log.open('wb') as output:
        status = subprocess.run(command, cwd=tempfile.gettempdir(), env=env, stdout=output, stderr=subprocess.STDOUT).returncode
    print(log.name, attempt + 1, status, flush=True)
    if status not in (-9, -15):
        break
sys.exit(status)
