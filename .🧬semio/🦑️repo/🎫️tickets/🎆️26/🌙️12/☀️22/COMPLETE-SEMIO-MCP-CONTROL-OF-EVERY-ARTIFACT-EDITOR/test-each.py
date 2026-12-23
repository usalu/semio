#!/usr/bin/env python3
"""🧮️ Builds the tests of the named packages, keeping going past broken ones, and runs every binary that exists on its own with a time limit.
NATIVE_FIRST=1 python3 test-each.py <log name> [--limit=<seconds per binary>] <package> […]
python3 test-each.py <log name> --built=<earlier log> <target> […]   runs gateway test binaries an earlier run built, without building
Results: 🗑️generated/shared/<log name>.txt (packages, counts, failing tests with their reason), full output in <log name>.log. Runs inside a native-cargo.sh --hold turn or on its own; the turn is given back once the binaries are built, so that the next build starts while they run."""
import json, os, re, subprocess, sys
T = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.abspath(f'{T}/../../../../../../..'); os.chdir(ROOT)
name, *rest = sys.argv[1:]; limit = next((int(a[8:]) for a in rest if a.startswith('--limit=')), 420); packages = [a for a in rest if not a.startswith('--')]
S = f'{T}/🗑️generated/shared'; log = open(f'{S}/{name}.log', 'w', encoding='utf8'); out = open(f'{S}/{name}.txt', 'w', encoding='utf8')
MCP = '.cache/native-mcp/src/🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp'
FOLDERS = {m[1].replace('-', '_'): f'{ROOT}/{r}' for r, _, f in os.walk(MCP) if 'Cargo.toml' in f for m in [re.search(r'^name = "([^"]+)"', open(f'{r}/Cargo.toml', encoding='utf8').read(), re.M)] if m}
def say(*words): print(*words); print(*words, file=out, flush=True)
binaries = {}; code = 0; built = next((a[8:] for a in rest if a.startswith('--built=')), None)
if built:
    for target, binary in re.findall(r'^     Running (\S+) \((.*)\)$', open(built, encoding='utf8', errors='replace').read(), re.M):
        if target in packages: binaries[binary] = (target, FOLDERS.get(target.split('.')[0], f'{ROOT}/{MCP}/📦️packages/🦀️rust'))
else:
    build = subprocess.Popen(['sh', f'{T}/native-cargo.sh', 'build', '--tests', '--offline', '--keep-going', '--message-format=json-render-diagnostics', *[w for p in packages for w in ('-p', p)]], stdout=subprocess.PIPE, stderr=log)
    for line in build.stdout:
        try: message = json.loads(line)
        except ValueError: log.write(line.decode('utf8', 'replace')); continue
        if message.get('reason') == 'compiler-artifact' and message.get('executable') and message['profile'].get('test'):
            binaries[message['executable']] = (message['target']['name'], os.path.dirname(message['manifest_path']))
    code = build.wait(); log.flush()
broken = sorted(set(re.findall(r'could not compile `([^`]*)`([^\n]*)', open(f'{S}/{name}.log', encoding='utf8', errors='replace').read())))
slot = f'{ROOT}/.cache/native-mcp/running'
if not built and os.environ.get('NATIVE_SLOT') and os.path.exists(slot) and open(slot).read().strip() == os.environ['NATIVE_SLOT']: os.unlink(slot)
say(f'build exit {code}, {len(binaries)} test binaries'); [say('DOES NOT COMPILE', p, d[:80]) for p, d in broken]
models = f'{ROOT}/.cache/native-mcp/local-models/location.local-test.json'
env = {**os.environ, 'SEMIO_LANGUAGE': 'en', 'RUST_MIN_STACK': '67108864', 'SEMIO_BUILD_MODE': 'prototype', **({'SEMIO_MCP_COMPONENT_MODELS': open(models, encoding='utf8').read()} if os.path.exists(models) else {}), 'RUST_BACKTRACE': '0', 'SEMIO_TEST_ARTIFACT_DIR': f'{ROOT}/.cache/native-mcp/test-artifacts', 'SEMIO_PLUGIN_CATALOG': f'{ROOT}/.cache/native-mcp/src/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated'}
passed = failed = 0
for binary, (target, folder) in sorted(binaries.items(), key=lambda item: item[1]):
    log.write(f'\n     Running {target} ({binary})\n'); log.flush()
    try: text = subprocess.run([binary], cwd=folder, env={**env, 'CARGO_MANIFEST_DIR': folder}, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=limit).stdout.decode('utf8', 'replace'); ended = ''
    except subprocess.TimeoutExpired as slow: text = (slow.stdout or b'').decode('utf8', 'replace'); ended = f' ENDED after {limit} s, still running: ' + ', '.join(re.findall(r'^test (\S+) has been running', text, re.M)[:6])
    log.write(text); log.flush()
    good = len(re.findall(r'^test \S.* \.\.\. ok$', text, re.M)); bad = sorted(set(re.findall(r'^test (\S.*?) \.\.\. FAILED', text, re.M))); passed += good; failed += len(bad)
    if not re.search(r'^test result', text, re.M) and not ended: ended = ' CRASHED: ' + ' '.join(text.strip().split('\n')[-3:])[:300]
    say(f'{target}: {good} passed, {len(bad)} failed{ended}')
    for test in bad:
        why = re.search(rf"thread '{re.escape(test)}'[^\n]*panicked at ([^\n]*)\n(.*?)(?=\nnote: |\nstack backtrace|\n\n)", text, re.S); say('  FAILED', test, '::', (why[1][-90:] + ' :: ' + ' '.join(why[2].split())[:420]) if why else '')
say(f'TOTAL {passed} passed, {failed} failed, {len(broken)} packages do not compile'); log.write(f'exit {1 if failed or broken else 0}\n'); sys.exit(1 if failed or broken else 0)
