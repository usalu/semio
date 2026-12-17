import json
import os
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
GENERATED = (HERE / '🗑️generated').resolve()
CAPABILITY = 'note.s.note.note@1/*#editor.cmd.setGridVisible'

def history(row, artifact):
    contents = row['reply']['contents']
    assert len(contents) == 1 and contents[0]['uri'] == f'semio://artifact/{artifact}/history'
    data = json.loads(contents[0]['text'])
    result = data['appliedEditIds']
    assert isinstance(result,list) and all(isinstance(item,str) and item for item in result)
    assert len(set(result)) == len(result)
    return result

def edit(row, prepared, artifact):
    report = row['reply']
    assert report['status'] == 'SUCCEEDED' and report['capabilityId'] == CAPABILITY
    assert report['revisionBefore'] == prepared['expectedRevision'] and report['revisionAfter']['artifactId'] == artifact
    assert report['revisionAfter'] != report['revisionBefore'] and report['undoToken']
    entries = [item.removeprefix('edit:') for item in report['postconditions'] if item.startswith('edit:')]
    assert len(entries) == 1 and entries[0]
    return entries[0]

def verify(path):
    rows = [json.loads(line) for line in path.read_text().splitlines() if line.strip()]
    assert len(rows) == 22 and rows[-1]['summary']['verdict'] == 'PASS', rows[-1]
    r = rows[:-1]
    assert [row['call']['name'] for row in r] == ['context_resolve','artifact_create','artifact_open','resources/read','action_prepare','action_invoke','resources/read','action_prepare','action_invoke','resources/read','history_undo','resources/read','history_redo','resources/read','history_undo','resources/read','action_prepare','action_invoke','resources/read','artifact_open','resources/read']
    artifact = r[1]['reply']['artifactId']
    assert r[1]['reply']['status'] == 'SUCCEEDED' and r[1]['reply']['pluginId'] == 'note' and r[1]['reply']['appId'] == 's.note.note@1/*#editor'
    assert r[2]['reply']['artifactId'] == r[19]['reply']['artifactId'] == artifact
    first, second, branch = edit(r[5],r[4]['reply'],artifact), edit(r[8],r[7]['reply'],artifact), edit(r[17],r[16]['reply'],artifact)
    assert len({first,second,branch}) == 3
    for n in (10,12,14): assert r[n]['reply']['members'] > 0 and not r[n]['reply']['warnings']
    baseline = history(r[3],artifact)
    one, two, undo, redo, undo_again, branched, reopened = [history(r[n],artifact) for n in (6,9,11,13,15,18,20)]
    assert one == baseline + [first]
    assert two == one + [second]
    assert undo == one and redo == two and undo_again == one
    assert branched == one + [branch] and second not in branched
    assert reopened == branched
    return artifact, branched

def main():
    if os.environ.get('NOTE_HISTORY_FIXTURE_OPT_IN') != 'yes':
        raise SystemExit('Set NOTE_HISTORY_FIXTURE_OPT_IN=yes to mutate one fresh isolated Note artifact')
    folder = Path(os.environ['PROBE_FOLDER']).resolve(strict=True)
    out = Path(os.environ['PROBE_OUTPUT']).resolve(strict=True)
    assert folder.is_dir() and out.is_dir() and folder != out and folder.is_relative_to(GENERATED) and out.is_relative_to(GENERATED)
    assert not any(folder.iterdir()), 'PROBE_FOLDER must be empty'
    assert Path(os.environ['NATIVE_BINARY']).resolve(strict=True).is_file()
    assert Path(os.environ['NATIVE_ENV']).resolve(strict=True).is_file()
    assert not any(os.environ.get(key) for key in ('HUB_URL','HUB_SPACE','HUB_CREDENTIAL_FILE'))
    env = dict(os.environ, PROBE_STDERR=str(out/'history-fold-stderr.log'), PROBE_PROGRESS=str(out/'history-fold-progress.jsonl'), S_AGENT_BRIDGE_DIR=str(out/'bridge'))
    log = out / 'history-fold-live.jsonl'
    with log.open('w') as stream:
        subprocess.run([sys.executable,'-B',str(HERE/'🐍️probe-flow.py'),str(HERE/'note-history-fold-live.jsonl'),'1800'],env=env,stdout=stream,check=True,timeout=2000)
    artifact, expected = verify(log)
    restart_input = out / 'history-fold-restart-input.jsonl'
    restart_input.write_text(''.join(json.dumps(row)+'\n' for row in [
        {'name':'artifact_open','arguments':{'artifactId':artifact},'expect':'ok'},
        {'method':'resources/read','params':{'uri':f'semio://artifact/{artifact}/history'},'expect':'ok'},
    ]))
    restart_log = out / 'history-fold-restart.jsonl'
    env.update(PROBE_STDERR=str(out/'history-fold-restart-stderr.log'), PROBE_PROGRESS=str(out/'history-fold-restart-progress.jsonl'))
    with restart_log.open('w') as stream:
        subprocess.run([sys.executable,'-B',str(HERE/'🐍️probe-flow.py'),str(restart_input),'600'],env=env,stdout=stream,check=True,timeout=800)
    restarted = [json.loads(line) for line in restart_log.read_text().splitlines() if line.strip()]
    assert len(restarted) == 3 and restarted[-1]['summary']['verdict'] == 'PASS'
    assert restarted[0]['reply']['artifactId'] == artifact and history(restarted[1],artifact) == expected
    print('PASS: actual Note applied history across undo, redo, branch and gateway restart')

if __name__ == '__main__': main()
