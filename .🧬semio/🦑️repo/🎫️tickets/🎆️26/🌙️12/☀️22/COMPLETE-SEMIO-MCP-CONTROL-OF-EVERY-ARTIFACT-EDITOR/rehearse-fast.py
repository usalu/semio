"""⚡️ Applies the gateway's four copy scripts in their planned order to a scratch holding only the files they touch, once as the
copy is now and once after the live versions of sync-list.txt came first; says what did not fit. python3 rehearse-fast.py"""
import os, shutil, subprocess, sys
ticket = os.path.dirname(os.path.abspath(__file__))
os.chdir(os.path.abspath(os.path.join(ticket, *[os.pardir] * 7)))
base = '.cache/native-mcp/rehearsal-gateway-fast'
steps = [['targets/apply.py', 'copy'], ['action-address/apply.py'], ['tree-walk/apply.py'], ['byte-payloads/apply.py']]


def run(script, arguments):
    path = os.path.join(ticket, script)
    source = open(path, encoding='utf-8').read().replace('.cache/native-mcp/src', base)
    code = 'import sys\nsys.argv=%r\nexec(compile(%r,%r,"exec"),{"__name__":"__main__","__file__":%r,"__doc__":None})\n' % ([path] + arguments, source, path, path)
    return subprocess.run([sys.executable, '-c', code], capture_output=True, text=True)


def listed(script):
    path = os.path.join(ticket, script)
    if script.startswith(('tree-walk', 'byte-payloads')):
        return [line for line in run(script, ['--list']).stdout.split('\n') if line]
    return []


modules = '🧰️framework/🛍️products/💻️os/🔨️modules/'
synced = [modules + line for line in open(os.path.join(ticket, 'sync-list.txt'), encoding='utf-8').read().split('\n') if line]
extra = [modules + p for p in ('🔌️plugin/🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs', '🔌️plugin/🧵️instance/🖼️render/📦️packages/🦀️rust/Cargo.toml', '🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs', '🌉️mcp/🧬️schema/🎥️view-tool-schemas/🦀️.rs', '🌉️mcp/🎥️view/🦀️.rs', '🌉️mcp/🎥️view/🐚️live/🦀️.rs', '🌉️mcp/💡️inference/🧰️capability-declarations/🦀️.rs', '🌉️mcp/🎥️view/🧪️tests/🔬️quick/🦀️.rs', '🔌️plugin/🪟️window-kits/🦀️.rs', '🔌️plugin/🧵️instance/🪢️members/📥️staging/📨️action-dispatch/🦀️.rs', '🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs', '🌉️mcp/🔀️dispatch/🔌️channel-port/🦀️.rs')]
paths = set(extra)
for script, *_ in steps:
    paths.update(listed(script))
for after_sync in (False, True):
    shutil.rmtree(base, ignore_errors=True)
    for path in paths:
        source = path if after_sync and path in synced else os.path.join('.cache/native-mcp/src', path)
        if os.path.exists(source):
            os.makedirs(os.path.dirname(os.path.join(base, path)), exist_ok=True)
            shutil.copy2(source, os.path.join(base, path))
    print('after sync' if after_sync else 'copy as it is')
    for _ in (1, 2):
        for script, *arguments in steps:
            done = run(script, arguments)
            print('  ', script, 'ok' if done.returncode == 0 else 'FAILED ' + (done.stderr or done.stdout).strip()[:600], '(%d written)' % done.stdout.count('wrote '))
shutil.rmtree(base, ignore_errors=True)
