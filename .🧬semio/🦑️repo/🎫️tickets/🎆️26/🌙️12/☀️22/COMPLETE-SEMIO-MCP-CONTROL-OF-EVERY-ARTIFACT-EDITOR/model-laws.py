"""🧪️ The laws that drive a real guest, built in the optimised `live` profile and run one by one under a time limit.

python3 model-laws.py --build, inside a held native-cargo.sh turn, builds the test program; python3 model-laws.py <location.local-test.json> <law …>
runs it, outside the queue. NATIVE_LAW_SECONDS overrides the limit of 300 s per law."""
import json, os, subprocess, sys

ticket = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(ticket, *[os.pardir] * 7))
built = os.path.join(ticket, '🗑️generated/model-laws-program.json')
limit = int(os.environ.get('NATIVE_LAW_SECONDS', '300'))
if sys.argv[1:] == ['--build']:
    rows = json.load(open(os.path.join(root, '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/📋️constraints/🔣️.json'), encoding='utf-8'))['groups']['repository']['native']
    profile = ['--config=profile.live.package.%s.opt-level=%s' % (row['package'], row['optLevel']) for row in rows]
    for setting in ('inherits="dev"', 'opt-level=1', 'debug=false', 'debug-assertions=false', 'overflow-checks=false'):
        profile += ['--config', 'profile.live.' + setting]
    build = subprocess.run(['sh', os.path.join(ticket, 'native-cargo.sh'), 'test', *profile, '--offline', '-p', 'semio-os-mcp', '--lib', '--no-run', '--profile', 'live', '--message-format=json-render-diagnostics'], cwd=root, stdout=subprocess.PIPE, text=True)
    programs = []
    for line in build.stdout.splitlines():
        try:
            message = json.loads(line)
        except ValueError:
            continue
        if isinstance(message, dict) and message.get('reason') == 'compiler-artifact' and message.get('executable') and message['profile'].get('test'):
            programs.append((message['executable'], os.path.dirname(message['manifest_path'])))
    if build.returncode or len(programs) != 1:
        sys.exit('error: model laws not built (exit %s, %d programs)' % (build.returncode, len(programs)))
    os.makedirs(os.path.dirname(built), exist_ok=True)
    json.dump(programs[0], open(built, 'w', encoding='utf-8'))
    sys.exit(0)
location, laws = os.path.abspath(sys.argv[1]), sys.argv[2:]
if not os.path.exists(built):
    sys.exit('error: model laws not built: run model-laws.py --build in a held turn first')
program, manifest = json.load(open(built, encoding='utf-8'))
environment = dict(os.environ, SEMIO_MCP_COMPONENT_MODELS=open(location, encoding='utf-8').read(), CARGO_MANIFEST_DIR=manifest)
failed = 0
for law in laws:
    try:
        run = subprocess.run([program, law, '--ignored', '--nocapture'], cwd=manifest, env=environment, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors='replace', timeout=limit)
        passed = run.returncode == 0 and '1 passed' in run.stdout
        print(run.stdout[-4000:])
    except subprocess.TimeoutExpired:
        passed = False
        print('error: %s passed the limit of %d s' % (law, limit))
    failed += not passed
    print('law %s: %s' % (law, 'ok' if passed else 'FAILED'), flush=True)
sys.exit(1 if failed else 0)
