"""🧪️ Compile and run the real reactor test with its captured Cargo dependencies and bounded code generation."""
from argparse import ArgumentParser
import os
from pathlib import Path
import shlex
import subprocess

ticket = Path(__file__).resolve().parent
generated = ticket / '🗑️generated'
parser = ArgumentParser()
parser.add_argument('compiler_log', type=Path)
parser.add_argument('--plan', action='store_true')
parser.add_argument('--phase', choices=('all', 'codegen', 'link', 'test'), default='all')
options = parser.parse_args()
compiler_log = options.compiler_log.resolve()
if not compiler_log.is_relative_to(generated):
    raise SystemExit('The compiler receipt must be in ticket-generated storage')
record = compiler_log.read_text(errors='replace')
commands = [line.partition('`')[2].rpartition('`')[0] for line in record.splitlines()
            if "process didn't exit successfully: `" in line and '--crate-name semio_plugin_reactor_turn ' in line]
if len(commands) != 1:
    raise SystemExit('Expected one captured reactor rustc test command')
compiler, *arguments = shlex.split(commands[0])
if Path(compiler).stem != 'rustc' or arguments[:2] != ['--crate-name', 'semio_plugin_reactor_turn'] or '--test' not in arguments:
    raise SystemExit('The captured compiler command names a different target')
manifest = Path(arguments[arguments.index('--edition=2021') + 1]).resolve(strict=True)
package = (manifest.parent / '📦️packages/🦀️rust').resolve(strict=True)
externs = [Path(arguments[i + 1].split('=', 1)[1]) for i,arg in enumerate(arguments) if arg == '--extern']
if not externs or not all(path.is_relative_to(generated / 'n2') and path.is_file() for path in externs):
    raise SystemExit('The exact warmed native dependency artifacts are unavailable')
output = generated / 'rt-focus'
arguments[arguments.index('--out-dir') + 1] = str(output)
for index, value in enumerate(arguments):
    if value.startswith('debuginfo='):
        arguments[index] = 'debuginfo=0'
    if value == 'threads=0':
        arguments[index] = 'threads=1'
arguments.extend(('-Z', 'no-parallel-backend', '-C', 'codegen-units=32'))
print(f'Validated {len(externs)} exact reactor extern arguments; one compiler thread, serial code generation, debug disabled', flush=True)
if options.plan:
    raise SystemExit(0)

output.mkdir(exist_ok=True)
response = output / 'reactor-test.args'
environment = dict(os.environ, CARGO_MANIFEST_DIR=str(package), CARGO_MANIFEST_PATH=str(package / 'Cargo.toml'),
                   CARGO_PKG_NAME='semio-plugin-reactor-turn', CARGO_PKG_VERSION='0.1.0', RUST_MIN_STACK='134217728')
extra = next(value.split('=', 1)[1] for value in arguments if value.startswith('extra-filename='))
executable = output / ('semio_plugin_reactor_turn' + extra + ('.exe' if os.name == 'nt' else ''))
link_input = executable.with_suffix('.rlink')
rustc = ['repo', 'tools', 'exec', '--light', 'rustc', '--']

if options.phase in ('all', 'codegen'):
    arguments.extend(('-Z', 'no-link', '-C', 'strip=debuginfo'))
    response.write_text('\n'.join(arguments) + '\n')
    subprocess.run([*rustc, f'@{response}'], env=environment, check=True)
    if not link_input.is_file():
        raise SystemExit('Reactor code generation did not publish its exact linker input')
    print(f'Generated reactor linker input ({link_input.stat().st_size} bytes)', flush=True)
if options.phase in ('all', 'link'):
    if not link_input.is_file():
        raise SystemExit('Run the reactor code generation phase before link')
    subprocess.run([*rustc, '-Z', 'link-only', str(link_input)], env=environment, check=True)
if options.phase in ('all', 'test'):
    if not executable.is_file():
        raise SystemExit('Link the reactor test before executing it')
    result = subprocess.run(['repo', 'capacity', 'run', '--memory=256', '--cpu=1', '--',
                             str(executable), 'command_ingress_turn::liveness_tests', '--nocapture', '--test-threads=1'],
                            cwd=package, env=environment)
    raise SystemExit(result.returncode)
