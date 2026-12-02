#!/usr/bin/env python3
"""🧪️ Replay the unchanged recipe law with its warmed native dependencies."""
import os
import pathlib
import shlex
import subprocess

root = pathlib.Path('/Users/ueli/Documents/semio')
ticket = pathlib.Path(__file__).resolve().parent
generated = ticket / '🗑️generated'
source = root / '✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🛠️workshop/🧪️tests/🔬️unit/🧩️contributions/🦀️.rs'
text = source.read_text()
def extract(name):
    start = text.index('fn ' + name + '(')
    opening = text.index('{', start)
    depth = 1
    end = opening + 1
    while depth:
        depth += (text[end] == '{') - (text[end] == '}')
        end += 1
    return text[start:end]
code = 'use semio_s_artifact_process_process3d_kit::PROCESS_3D_PLAY_APP_ID;\nuse semio_s_artifact_process_process3d_model::snapshot::{ProcessMeasure, WorkingSolid, WorkshopMachine};\n'
code += extract('shipped_extension_inputs') + '\n' + extract('stock_satisfying_rules') + '\n#[test]\n' + extract('every_shipped_extension_capability_recipe_replays_in_the_declared_volume_direction') + '\n'
harness = generated / 'robotic-recipe-isolated.rs'
harness.write_text(code)
log = (generated / 'robotic-recipe-lld.txt').read_text()
line = next(line for line in log.splitlines() if "process didn't exit successfully: `" in line)
args = shlex.split(line.split('`', 2)[1])
names = {'semio_framework_pack_json', 'semio_s_artifact_process_process3d_inferences', 'semio_s_artifact_process_process3d_kit', 'semio_s_artifact_process_process3d_model', 'serde_json'}
externs = [args[i + 1] for i, x in enumerate(args[:-1]) if x == '--extern' and args[i + 1].split('=', 1)[0] in names and args[i + 1].endswith('.rlib')]
assert len(externs) == len(names), externs
build = generated / 'native-tests/build/debug/build'
for i, ext in enumerate(externs):
    name, path = ext.split('=', 1)
    if not pathlib.Path(path).is_file():
        candidates = sorted(build.glob('*/'+ '*/out/lib' + name + '-*.rlib'), key=lambda p: p.stat().st_mtime, reverse=True)
        assert candidates, name
        externs[i] = name + '=' + str(candidates[0])
        print('replacement:', externs[i], flush=True)
paths = [args[i + 1] for i, x in enumerate(args[:-1]) if x == '-L']
paths += ['dependency=' + str(path) for path in build.glob('*/*/out') if path.is_dir()]
rustc = subprocess.check_output(['rustup', 'which', 'rustc', '--toolchain', 'nightly-2026-07-20'], text=True).strip()
libdir = pathlib.Path(subprocess.check_output([rustc, '--print', 'target-libdir'], text=True).strip())
linker = libdir.parent / 'bin/rust-lld'
binary = generated / 'robotic-recipe-isolated'
command = [rustc, '--edition=2021', '--test', str(harness), '-o', str(binary), '-Z', 'unstable-options', '-Z', 'threads=1', '-C', f'linker={linker}', '-C', 'linker-flavor=darwin-lld', '-C', 'link-arg=--threads=1']
for path in paths: command += ['-L', path]
for ext in externs:
    command += ['--extern', ext]
    name, path = ext.split('=', 1)
    metadata = pathlib.Path(path).with_suffix('.rmeta')
    if metadata.is_file(): command += ['--extern', name + '=' + str(metadata)]
env = os.environ.copy()
env['SDKROOT'] = '/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk'
env['CARGO_MANIFEST_DIR'] = str(root / '✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust')
subprocess.run(command, env=env, check=True)
subprocess.run([str(binary), '--exact', 'every_shipped_extension_capability_recipe_replays_in_the_declared_volume_direction', '--nocapture', '--test-threads=1'], env=env, check=True)
