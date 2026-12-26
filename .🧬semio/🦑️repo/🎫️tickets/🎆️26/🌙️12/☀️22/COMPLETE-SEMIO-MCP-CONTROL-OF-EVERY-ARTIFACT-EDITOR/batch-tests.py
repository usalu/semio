"""🧺️ Runs waiting tests one after the other in ONE build turn under ONE memory grant: with little free memory each separate run would wait for its own grant.
NATIVE_FIRST=1 NATIVE_NEXT=0 NATIVE_HOLD_MEMORY=1536 sh native-cargo.sh --hold python3 batch-tests.py; list: 🗑️generated/editors/batch.json or the name given, rows [name, log below 🗑️generated, source clone, waiting pid or null, Cargo arguments]; may grow while it runs.
A finished row leaves the list. After each row the batch lets a round with NATIVE_NEXT=-1 go ahead and queues itself again.
A row that waits in the queue itself is ended just before it runs here. Output goes to the row's own log, closed by "batch: exit <code>"; one line per row in night-checks.txt."""
import json, os, re, signal, subprocess, sys, time
T = os.path.dirname(os.path.abspath(__file__)); G = T + '/🗑️generated'; R = os.path.abspath(T + '/../../../../../../..'); C = R + '/.cache/native-mcp'
LIST = G + '/editors/' + (sys.argv[1] if len(sys.argv) > 1 else 'batch.json'); OUT = G + '/editors/night-checks.txt'; done = set()
def say(text): open(OUT, 'a', encoding='utf8').write(time.strftime('%T ') + text + '\n')
while True:
    row = next((r for r in json.load(open(LIST, encoding='utf8')) if r[0] not in done), None)
    if not row: break
    name, log, source, waiting, args = row; done.add(name); began = time.time()
    if waiting:
        line = subprocess.run(['ps', '-o', 'command=', '-ww', '-p', str(waiting)], capture_output=True).stdout
        if b'native-cargo.sh' in line:
            os.kill(waiting, signal.SIGTERM); time.sleep(2)
    split = args.index('--') if '--' in args else len(args)
    full = args[:split] + ['--target-dir', C + '/t/night', '--config', f'build.build-dir="{C}/b/night"'] + args[split:]
    with open(f'{G}/{log}', 'ab') as out:
        out.write(f'\n=== batch run {time.strftime("%T")} from {source} ===\n'.encode()); out.flush(); start = out.tell()
        code = subprocess.run(['sh', T + '/native-cargo.sh', *full], stdout=out, stderr=subprocess.STDOUT, cwd=R, env={**os.environ, 'NATIVE_FIRST': '1', 'NATIVE_SOURCE': f'{C}/{source}'}).returncode
        out.write(f'batch: exit {code}\n'.encode())
    d = open(f'{G}/{log}', 'rb').read()[start:].decode('utf8', 'replace')
    passed = sum(map(int, re.findall(r'^test result: \w+\. (\d+) passed', d, re.M))); red = re.findall(r'^test (\S+) \.\.\. FAILED', d, re.M); broken = sorted(set(re.findall(r'could not compile `([^`]+)`', d)))
    say(f'batch {name}: exit {code} | {round((time.time() - began) / 60)} min | passed {passed}, failed {len(red)} {" ".join(red)[:260]} | does not compile: {" ".join(broken) or "-"}')
    left = [r for r in json.load(open(LIST, encoding='utf8')) if r[0] != name]
    open(LIST + '.new', 'w', encoding='utf8').write(json.dumps(left, ensure_ascii=False, indent=1)); os.replace(LIST + '.new', LIST); done.discard(name)
    if left and any(q.startswith('0.-1.') and not q.endswith('.' + os.environ.get('NATIVE_SLOT', '')) for q in os.listdir(C + '/queue')):
        subprocess.Popen(['sh', '-c', 'sleep 5; exec sh "$0" --hold python3 "$1" "$2"', T + '/native-cargo.sh', T + '/batch-tests.py', os.path.basename(LIST)], cwd=R, stdin=subprocess.DEVNULL, stdout=open(LIST[:-5] + '.out', 'a'), stderr=subprocess.STDOUT, start_new_session=True, env={**{k: v for k, v in os.environ.items() if k not in ('NATIVE_SLOT', 'NATIVE_GRANTED')}, 'NATIVE_FIRST': '1', 'NATIVE_NEXT': '-1', 'NATIVE_HOLD_MEMORY': '1536'})
        say(f'batch: gives the turn to a waiting round, {len(left)} rows go on after it'); sys.exit(0)
say('batch: all rows are through')
