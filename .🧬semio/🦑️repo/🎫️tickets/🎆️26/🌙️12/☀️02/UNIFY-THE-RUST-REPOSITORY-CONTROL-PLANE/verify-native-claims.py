"""🏷️ Exercise native and Bun claims with isolated origins, including simultaneous writers."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile
import time

ticket = Path(__file__).resolve().parent
root = next(parent for parent in ticket.parents if (parent / 'Cargo.toml').is_file())
generated = ticket / '🗑️generated'
native = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else generated / 'entry' / 'debug' / ('repo.exe' if os.name == 'nt' else 'repo')
bun = Path(sys.argv[2]).resolve() if len(sys.argv) > 2 else sorted((root / '.cache/b/t/m/bun').glob('*/bun'))[0]
module = root / '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏷️claims/⌨️command/🟦️.ts'
source = f'import {{runClaimCommandV1 as run}} from {json.dumps(module.as_posix(), ensure_ascii=False)}; ' \
         'process.exitCode = await run(process.cwd(),Bun.argv.slice(1),{environment:process.env,write:line=>console.log(line)});'
clock = lambda: time.time_ns() // 1_000_000

def write_event(origin, identifier, kind, owner, path, stamp, **fields):
    origin.mkdir(parents=True, exist_ok=True)
    event = {'version': 1, 'id': identifier, 'kind': kind, 'agent': owner, 'path': path, 'atMs': stamp, **fields}
    (origin / f'{stamp:013}-{owner}-{identifier}.json').write_text(json.dumps(event), encoding='utf8')

with tempfile.TemporaryDirectory(dir=generated, prefix='c-') as name:
    sandbox = Path(name)
    work = sandbox / 'r'
    store = sandbox / 's'
    local = work / '.cache/f/claims'
    origin = lambda name: store / 'v1/origins' / name / 'claims'
    work.mkdir()
    (work / 'package.json').write_text('{"workspaces":[]}', encoding='utf8')
    (work / '📋️project.json').write_text('{}', encoding='utf8')
    (work / '🧰️framework').symlink_to(root / '🧰️framework', target_is_directory=True)
    store.mkdir()
    env = {key: value for key, value in os.environ.items() if not key.startswith(('SEMIO_', 'CODEX_THREAD_ID', 'CLAUDE_CODE_SESSION_ID')) and key != 'REPO_ROOT'}
    env |= {'SEMIO_LANGUAGE': 'en', 'SEMIO_RUN_DIRECTORY': str(sandbox),
            'SEMIO_AGENT_SESSION_DIRECTORY': str(sandbox / 'a'), 'SEMIO_FLEET_STORE_ROOT': str(store),
            'SEMIO_FLEET_ORIGIN': 'native', 'SEMIO_TICKET_DIR': 'parent/🎫️tickets/26/12/02/FIX'}

    def invoke(*args, expected=0, lang='en', backend='native', other=None):
        command = [native, 'claim', *args] if backend == 'native' else [bun, '--eval', source, '--', *args]
        capture = subprocess.run(command, cwd=work, env=env | {'SEMIO_LANGUAGE': lang} | (other or {}),
                                 capture_output=True, timeout=15)
        assert capture.returncode == expected, (backend, args, capture.returncode, capture.stdout, capture.stderr)
        assert not capture.stderr, (backend, args, capture.stderr)
        return capture.stdout

    def both(*args, expected=0, lang='en', other=None):
        rust = invoke(*args, expected=expected, lang=lang, other=other)
        typescript = invoke(*args, expected=expected, lang=lang, backend='typescript', other=other)
        assert rust == typescript, (args, rust, typescript)
        return rust

    now = clock()
    write_event(origin('remote'), '00000001', 'claimed', 'alpha', 'pkg/', now - 60_000, ticket='A/1', note='remote')
    write_event(origin('remote'), '00000002', 'claimed', 'stale', 'old', now - 7_200_001)
    write_event(origin('remote'), '00000003', 'claimed', 'rival', 'pkg/a', now - 59_999)
    (origin('remote') / 'bad.json').write_text('{', encoding='utf8')
    rows = json.loads(both('list', '--json', '--agent=native'))
    assert [claim['agent'] for claim in rows['claims']] == ['alpha'] and rows['conflicts'][0]['heldBy'] == 'alpha', rows
    assert b'Ticket A/1' in both('who', 'pkg/a', '--agent=native', lang='de')
    refusal = json.loads(both('add', 'pkg/a', '--json', '--agent=native', expected=1))
    assert refusal['verdicts'][0]['heldPath'] == 'pkg/' and not origin('native').exists(), refusal
    assert b'niemand' in both('who', 'old', '--agent=native', lang='de')

    added = json.loads(invoke('add', 'café.txt', '--note=done', '--json', '--agent=native'))
    assert added['verdicts'] == [{'path': 'café.txt', 'granted': True, 'reason': 'granted'}], added
    shared = json.loads(both('list', '--json', '--agent=native'))
    own = next(row for row in shared['claims'] if row['agent'] == 'native')
    assert own['note'] == 'done' and own['ticket'] == '26/12/02/FIX'
    assert len(list(origin('native').glob('*.json'))) == 1
    assert json.loads(invoke('release', 'café.txt', 'pkg/', '--fixed', '--json', '--agent=native'))['released'] == ['café.txt']
    assert json.loads(both('list', '--json', '--agent=native'))['claims'][0]['agent'] == 'alpha'
    events = [json.loads(path.read_text(encoding='utf8')) for path in origin('native').glob('*.json')]
    assert {event['kind'] for event in events} == {'claimed', 'fixed'} and len(events) == 2

    configuration = work / '.cache/f/machine.json'
    configuration.parent.mkdir(parents=True, exist_ok=True)
    configuration.write_text(json.dumps({'storeRoot': str(store), 'originId': 'native'}), encoding='utf8')
    inferred = {'SEMIO_FLEET_STORE_ROOT': '', 'SEMIO_FLEET_ORIGIN': '', 'CODEX_THREAD_ID': '-agent 239'}
    assert json.loads(both('who', 'pkg/a', '--json', other=inferred))['agent'] == 'agent_239'
    missing = {'SEMIO_FLEET_STORE_ROOT': str(sandbox / 'missing')}
    assert json.loads(both('list', '--json', '--agent=native', other=missing))['skipped']['access'] == 'missing'
    assert b'Flottenspeicher' in both('list', '--agent=native', other=missing, lang='de')
    assert json.loads(invoke('add', 'offline', '--json', '--agent=native', other=missing))['verdicts'][0]['granted']
    assert len(list(local.glob('*.json'))) == 1 and not (sandbox / 'missing').exists()
    assert [row['path'] for row in json.loads(both('list', '--json', '--agent=native', other=missing))['claims']] == ['offline']
    assert [row['path'] for row in json.loads(both('list', '--json', '--agent=native'))['claims']] == ['pkg/']

    denied = store / 'v1/origins/deny'
    denied.mkdir()
    (denied / 'claims').write_text('kept', encoding='utf8')
    blocked = subprocess.run([native, 'claim', 'add', 'unwritable', '--json', '--agent=native'],
                             cwd=work, env=env | {'SEMIO_FLEET_ORIGIN': 'deny'},
                             capture_output=True, timeout=15)
    assert blocked.returncode == 1 and not blocked.stdout and b'cannot be written' in blocked.stderr, blocked
    assert (denied / 'claims').read_text(encoding='utf8') == 'kept'
    assert len(list(local.glob('*.json'))) == 1

    race = ['race-a', 'race-b', 'race-c', 'race-d']
    def writer(index):
        name = race[index]
        return subprocess.run([native, 'claim', 'add', 'race/', '--json', '--agent=' + name],
                              cwd=work, env=env | {'SEMIO_FLEET_ORIGIN': 'machine-' + name},
                              capture_output=True, timeout=15)
    with ThreadPoolExecutor(max_workers=len(race)) as workers:
        answers = list(workers.map(writer, range(len(race))))
    assert all(answer.returncode in (0, 1) and not answer.stderr for answer in answers), answers
    granted = [race[index] for index, result in enumerate(answers) if json.loads(result.stdout)['verdicts'][0]['granted']]
    settled = json.loads(both('list', '--json', '--agent=native'))
    holders = [row['agent'] for row in settled['claims'] if row['path'] == 'race/']
    assert len(holders) == 1 and holders[0] in granted, (holders, granted)
    for index, answer in enumerate(answers):
        assert answer.returncode == int(race[index] not in granted), answer
        row = json.loads(answer.stdout)['verdicts'][0]
        if answer.returncode: assert row['reason'] == 'held' and row['holder'] in race, row
        directory = origin('machine-' + race[index])
        assert all(json.loads(path.read_text(encoding='utf8'))['agent'] == race[index] for path in directory.glob('*.json'))
    print(f'independent native writers {len(answers)}, granted {len(granted)}, settled holder {holders[0]}')
print('native and Bun journal, identity, localization, offline and JSON bytes verified')
