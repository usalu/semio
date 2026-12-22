"""🧪️ Compiles the source-layer decoder, model and BRep payload modules on their own with rustc and runs their tests."""
from pathlib import Path
import os
import subprocess
import sys

TICKET = Path(__file__).resolve().parent
ROOT = next(parent for parent in TICKET.parents if (parent / 'AGENTS.md').is_file())
OUT = TICKET / '🗑️generated/layers-native'
OUT.mkdir(parents=True, exist_ok=True)
CACHE = ROOT / '.cache/b/r/m/u/l/p983de/prototype/build'
RUSTC = Path.home() / '.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
ENGINE = ROOT / '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine'
MODEL = ROOT / '🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🗃️model'

def externs():
    found = []
    for name, unit in [('serde', '22a24d788d6ee099'), ('serde_json', 'd779ce0a7baf677f')]:
        for suffix in ('rmeta', 'rlib'):
            found += ['--extern', f'{name}={CACHE / name / unit / "out" / f"lib{name}-{unit}.{suffix}"}']
    return [*[f'-Ldependency={path}' for path in CACHE.glob('*/*/out')], *found]

def test(name, source, dependencies):
    binary = OUT / name
    for command in ([RUSTC, '--edition=2021', '--test', '--crate-name', name, source, *dependencies, '-o', binary], [binary, '--test-threads=1']):
        result = subprocess.run(command, cwd=ROOT, env={**os.environ, 'CARGO_MANIFEST_DIR': str(ROOT)}, timeout=600)
        if result.returncode:
            sys.exit(result.returncode)

harness = Path(subprocess.check_output([sys.executable, TICKET / 'glb-schema-harness.py'], cwd=ROOT, text=True).strip())
test('layers_glb_schema', harness, externs())
test('layers_model', MODEL / '🏷️source-layers/🦀️.rs', [])
test('layers_brep', ENGINE / '🧱️elements/🖼️IconRenderHost/📐️projection/🧊️brep/🦀️.rs', externs())
