#!/usr/bin/env python3
"""🧷️ Brings the native agent-bridge discovery into the build copy while no build runs (queue it with native-cargo.sh --hold), and adds its Cargo.lock edges. `--lock-only <path>` edits one lock."""
import os, shutil, sys
os.chdir('/Users/ueli/Documents/semio')
C = '.cache/native-mcp/src/'
R = '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine'
W = R + '/🎯️targets/🧊️wgpu'
A = R + '/🧱️elements/🔗️AgentBridge/🎯️targets/🧊️wgpu'
E = R + '/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/⚓️dock'
M = '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp'
FILES = [M + '/🛰️rendezvous/🦀️.rs', M + '/🛰️rendezvous/🧪️tests/🔬️quick/🦀️.rs', M + '/🧱️foundation/📦️packages/🦀️rust/Cargo.toml', W + '/🙋️agent-elements/📦️packages/🦀️rust/Cargo.toml',
         W + '/🎪️host-winit/📦️packages/🦀️rust/Cargo.toml', A + '/🦀️.rs', A + '/⚙️config-and-shared-types/🦀️.rs', A + '/🔭️offer-discovery/🦀️.rs', A + '/🔭️offer-discovery/🧪️tests/🦀️.rs',
         E + '/🔑️storage-prefs-and-i18n/🦀️.rs', E + '/🗨️chrome-overlays-and-tour/🦀️.rs']
EDGES = [('semio-os-mcp-foundation', 'semio-framework-process-identity'), ('semio-renderer-wgpu-agent-elements', 'semio-os-mcp-foundation'), ('semio-renderer-wgpu-host-winit', 'semio-renderer-wgpu-agent-elements')]

def lock(path):
    blocks = open(path, encoding='utf8').read().split('\n[[package]]\n')
    for package, dependency in EDGES:
        at = next(i for i, b in enumerate(blocks) if b.startswith(f'name = "{package}"\n'))
        lines = blocks[at].split('\n'); start = lines.index('dependencies = ['); end = lines.index(']', start)
        rows = set(lines[start + 1:end]) | {f' "{dependency}",'}
        lines[start + 1:end] = sorted(rows, key=lambda row: row.strip(' ",'))
        blocks[at] = '\n'.join(lines)
    open(path, 'w', encoding='utf8').write('\n[[package]]\n'.join(blocks))

if sys.argv[1:2] == ['--lock-only']:
    lock(sys.argv[2]); sys.exit()
for f in FILES:
    os.makedirs(os.path.dirname(C + f), exist_ok=True); shutil.copy(f, C + f)
winit = C + W + '/🪟️winit-app/🎞️frame-generation-and-os-host/🦀️.rs'
text = open(winit, encoding='utf8').read()
if 'arm_offer_discovery' not in text:
    old = '    let _ = event_loop.run_app(&mut app);\n}'
    assert text.count(old) == 1
    door = '    semio_renderer_wgpu_agent_elements::agent_bridge::offer_discovery::'
    open(winit, 'w', encoding='utf8').write(text.replace(old, f'{door}arm_offer_discovery();\n    let _ = event_loop.run_app(&mut app);\n{door}disarm_offer_discovery();\n}}'))
shutil.rmtree(C + A + '/🔐️native-handoff', ignore_errors=True)
lock(C + 'Cargo.lock')
print('native agent bridge applied to the copy')
