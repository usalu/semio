"""⏲️ Check the installed CLI command, report, environment, strict verdicts and real child cancellation."""
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time

binary, root, scratch = map(Path, sys.argv[1:])
with tempfile.TemporaryDirectory(dir=scratch, prefix='lat-') as name:
    place = Path(name)
    child = place/'repo with spaces'
    trace = place/'trace'
    child.write_text(f'#!{sys.executable}\n' + '''import json, os, signal, subprocess, sys, time
from pathlib import Path
args = sys.argv[1:]
with open(os.environ['PROOF_TRACE'],'a') as trace:
    print(json.dumps({'args':args,'cwd':os.getcwd(),'profile':os.environ.get('SEMIO_REPO_PROFILE'),
        'kept':os.environ.get('SEMIO_FLEET_GROUP'),'private':os.environ.get('SEMIO_SCRIPT_INTERNAL'),
        'transpile':os.environ.get('BUN_RUNTIME_TRANSPILER_CACHE_PATH')}), file=trace)
if os.environ.get('PROOF_WAIT') == 'true':
    leaf = subprocess.Popen([sys.executable,'-c','import time; time.sleep(120)'])
    def stopped(*_):
        leaf.wait(timeout=4)
        sys.exit(0)
    signal.signal(signal.SIGTERM, stopped)
    Path(os.environ['PROOF_LEAF']).write_text(str(leaf.pid))
    time.sleep(120)
if os.environ.get('PROOF_OUTPUT_CAP'):
    profile = (json.dumps({'version':1,'rows':[{'phase':'rt.graph-service','self':0}]})+'\\n').encode()
    error = sys.stderr.buffer
    error.write(profile)
    block = b'x' * (2**20 - 1) + b'\\n'
    for _ in range((int(os.environ['PROOF_OUTPUT_CAP']) // len(block)) + 1):
        error.write(block)
    error.write(profile)
    sys.exit(0)
if args == ['--lang=en','run']:
    marker = Path(os.environ['PROOF_TRACE']).with_suffix('.seen')
    if os.environ.get('PROOF_FLIP') and marker.exists():
        sys.exit(0)
    if os.environ.get('PROOF_FLIP'):
        marker.touch()
    sys.exit(2)
if args[0] == 'fleet':
    print('one line\\n[script] ignored\\ntwo lines', file=sys.stderr)
    sys.exit(2)
if args[0] == 'inputs':
    rows = [{'phase':'graph.load','self':990000},{'phase':'rt.graph-service','self':0},{'phase':'spawn.git','self':3}]
    print(json.dumps({'version':1,'rows':rows}), file=sys.stderr)
''')
    child.chmod(0o755)
    env = dict(os.environ, SEMIO_REPO_BINARY=str(child), PROOF_TRACE=str(trace), SEMIO_FLEET_GROUP='fixture',
               SEMIO_SCRIPT_INTERNAL='hidden', SEMIO_LANGUAGE='en', SEMIO_HOST_CAPACITY_CORES='4',
               SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES='8192', SEMIO_SCRIPT_PROGRESS='machine')
    env.pop('SEMIO_SCRIPT_PROCESS_INVOCATION',None)
    argv = [binary,'bench','latency','--root',root]

    def run(*args, environment=env):
        return subprocess.run([*argv,*args], cwd=place, env=environment, capture_output=True, timeout=30)

    saved = place/'report'/'result.json'
    result = run('--commands=version,help','--runs=2','--json','--file',saved)
    assert result.returncode == 0, result.stderr
    assert result.stdout == saved.read_bytes()
    document = json.loads(result.stdout)
    assert document['version'] == 1 and document['started'].endswith('Z')
    assert [row['command'] for row in document['results']] == ['help','version']
    assert [len(row['samples']) for row in document['results']] == [2,2]
    assert document['host']['speedFactor'] >= 2.83, document['host']
    calls = [json.loads(row) for row in trace.read_text().splitlines()]
    assert [row['args'] for row in calls] == [['--help'],['--help'],['--version'],['--version']]
    assert all(row['cwd'] == str(root) and row['profile'] == 'json' and row['kept'] == 'fixture' and row['private'] is None and row['transpile'] == '0' for row in calls)
    assert result.stderr.count(b'[script]') == 4

    for environment, expected_status, exits in [(env, 'ran', [2,2]), (dict(env,PROOF_FLIP='yes'), 'failed', [2,0])]:
        result = run('--commands=missing-target','--runs=2','--json',environment=environment)
        assert result.returncode == 0, result.stderr
        row = json.loads(result.stdout)['results'][0]
        assert row['status'] == expected_status and [sample['exit'] for sample in row['samples']] == exits, row
        assert (row['verdict'] is None) == (expected_status == 'failed'), row

    result = run('--commands=inputs','--runs=1','--strict','--json','--file',saved)
    assert result.returncode == 1 and result.stdout == saved.read_bytes()
    record = json.loads(result.stdout)['results'][0]
    assert record['verdict']['status'] == 'breach'
    assert record['samples'][0]['observation']['trips'] == dict(graphService=1,cacheLookup=None,spawn=1)
    assert b'inputs phase:graph' in result.stderr
    assert b'Over budget' not in result.stdout
    result = run('--commands=inputs','--runs=1','--lang=de')
    assert result.returncode == 0 and 'VERLETZT' in result.stdout.decode() and 'Über Budget' in result.stdout.decode()
    result = run('--commands=fleet-status','--runs=4','--json')
    record = json.loads(result.stdout)['results'][0]
    assert result.returncode == 0 and record['status'] == 'failed' and record['reason'] == 'exit 2: one line | two lines' and len(record['samples']) == 1
    for opts,text in [(('--runs=0',), b'whole number'), (('--commands=unknown',),b'Unknown command'), (('--json','--json'),b'Repeated option')]:
        result = run(*opts)
        assert result.returncode == 1 and text in result.stderr and not result.stdout

    result = run('--tool=nx','--workers=off','--graph-policy=current','--commands=,','--json')
    assert result.returncode == 0 and not json.loads(result.stdout)['results']
    result = run('--')
    assert result.returncode == 1 and b'Unknown bench latency option' in result.stderr

    schema_path = root/'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📏️incremental/🏎️bench/⏲️latency/🧬️schema/🔣️.json'
    budgets = json.loads((schema_path.parent.parent/'🎯️budgets/🔣️.json').read_bytes())
    trace.unlink()
    all_commands = run('--commands=all','--runs=1','--json')
    commands = budgets['commands']
    assert all_commands.returncode == 0
    assert [row['command'] for row in json.loads(all_commands.stdout)['results']] == [row['id'] for row in commands]
    assert [json.loads(row)['args'] for row in trace.read_text().splitlines()] == [[arg.format(**budgets['targets']) for arg in row['args']] for row in commands]
    maximum = json.loads(schema_path.read_bytes())['definitions']['Policy']['const']['maximumOutputBytes']
    report = run('--commands=inputs','--runs=1','--json',environment=dict(env,PROOF_OUTPUT_CAP=str(maximum)))
    observation = json.loads(report.stdout)['results'][0]['samples'][0]['observation']
    assert report.returncode == 0 and observation['processes'] == 1 and observation['trips']['graphService'] == 1

    leaf_file = place/'leaf'
    stopping = dict(env, PROOF_WAIT='true', PROOF_LEAF=str(leaf_file))
    with subprocess.Popen([*argv,'--commands=help,version','--runs=4','--json','--file',saved],cwd=place, env=stopping,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE) as job:
        until = time.monotonic() + 10
        while not leaf_file.exists() and job.poll() is None and time.monotonic() < until:
            time.sleep(.025)
        assert leaf_file.exists(), 'latency child did not create its descendant'
        time.sleep(5.5)
        job.send_signal(signal.SIGINT)
        stdout, stderr = job.communicate(timeout=10)
        assert job.returncode == 130 and stdout == saved.read_bytes(), (job.returncode,stdout,stderr)
        assert b'elapsedMs' in stderr, stderr
        records = json.loads(stdout)['results']
        assert len(records) == 1 and records[0]['samples'][0]['exit'] is None
        try:
            os.kill(int(leaf_file.read_text()),0)
        except ProcessLookupError:
            pass
        else:
            raise AssertionError('owned descendant survived cancellation')
    deadline = dict(stopping, SEMIO_SCRIPT_PROCESS_INVOCATION=json.dumps({'deadlineEpochMilliseconds':int(time.time()*1000)+900}))
    result = run('--commands=help,version','--runs=4','--json','--file',saved,environment=deadline)
    assert result.returncode == 143 and result.stdout == saved.read_bytes()
    assert json.loads(result.stdout)['results'][0]['samples'][0]['exit'] is None
    print('Native latency command, policy, reports, strict/fail, process-tree cancellation and deadline passed')
