"""🧭️ Tests every plugin live as soon as the plugin build has packed it: live-night.py <gateway>. One plugin after the other, all its editor kinds,
the main checks only. Results: 🗑️generated/G/live-only/<kind>.json; one line per plugin in live-night.txt; done plugins are skipped on a new start."""
import json, glob, os, re, subprocess, sys, time
T = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.abspath(T + '/../../../../../../..'); os.chdir(ROOT)
C = ROOT + '/.cache/native-mcp'; G = T + '/🗑️generated/G'; OUT = G + '/live-night.txt'; gateway = os.path.abspath(sys.argv[1])
only = 'snapshot,document-json,schema,windows,ui-state,ui-command,ui-surface,capabilities,history-get,undo,inferences,export,validate,reopen'
node = sorted(glob.glob(os.path.expanduser('~/.local/share/semio/node/*/bin/node')))[0]
def say(t): open(OUT, 'a', encoding='utf8').write(time.strftime('%T ') + t + '\n')
def tested(): return set(re.findall(r'^\S+ (\S+): ', open(OUT, encoding='utf8').read(), re.M)) if os.path.exists(OUT) else set()
while True:
    status = open(T + '/🗑️generated/editors/wave-status.txt', encoding='utf8').read()
    built = ['draw'] + [n.replace('-lean', '') for n in re.findall(r'^\S+ \d+/\d+ (\S+) ok', status, re.M)]
    todo = [p for p in dict.fromkeys(built) if p not in tested()]
    if not todo:
        if not subprocess.run(['pgrep', '-f', '^caffeinate -is sh'], capture_output=True).stdout: say('end: the plugin build is over and every built plugin is tested'); break
        time.sleep(30); continue
    p = todo[0]; model = next(m for m in (f'{C}/local-models/{p}-lean/location.local-test.json', f'{C}/local-models/{p}/location.local-test.json') if os.path.exists(m)); began = time.time()
    log = f'{G}/night-{p}.log'
    try: subprocess.run([node, T + '/all-editors.mjs', '--gateway', gateway, '--catalog', C + '/sets/2/catalog', '--models', model, '--timeout', '300', '--only', only, p], stdout=open(log, 'w'), stderr=subprocess.STDOUT, timeout=7200)
    except subprocess.TimeoutExpired: pass
    rows = re.findall(r'^\s+(\S+): (pass|fail|budget|approval|n/a)\b(.*)$', open(log, encoding='utf8', errors='replace').read(), re.M)
    n = {k: sum(r[1] == k for r in rows) for k in ('pass', 'fail', 'budget', 'n/a', 'approval')}
    say(f"{p}: {n['pass']} pass, {n['fail']} fail, {n['budget']} budget, {n['n/a']} n/a, {n['approval']} approval | {round((time.time() - began) / 60)} min | not passed: {', '.join(sorted({r[0] for r in rows if r[1] in ('fail', 'budget')}))}")
