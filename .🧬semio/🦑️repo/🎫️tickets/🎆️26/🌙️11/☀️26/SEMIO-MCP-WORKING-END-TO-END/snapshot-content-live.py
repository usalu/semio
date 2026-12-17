import base64
import hashlib
import json
import os
import struct
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
GENERATED = (HERE / '🗑️generated').resolve()

def check_pair(reply, artifact):
    assert reply['artifactId'] == artifact
    body = reply['untrusted']['content']
    pack, spr = (base64.b64decode(body[key], validate=True) for key in ('packBase64', 'sprBase64'))
    assert pack and spr and reply['packBytes'] == len(pack) and reply['sprBytes'] == len(spr)
    digest = hashlib.sha256(b'semio.mcp.snapshot-content/v1\0' + struct.pack('>Q',len(pack)) + pack + struct.pack('>Q',len(spr)) + spr).hexdigest()
    stamp = {'kind':'snapshot-content/v1','artifactId':artifact,'contentSha256':digest}
    assert reply['contentStamp'] == stamp
    provenance = reply['untrusted']['provenance']['revision']['contentSha256']
    assert provenance == hashlib.sha256(pack + spr).hexdigest()
    return (pack,spr), stamp

def verify(path):
    rows = [json.loads(line) for line in path.read_text().splitlines() if line.strip()]
    assert len(rows) == 15 and rows[-1]['summary']['verdict'] == 'PASS', rows[-1]
    steps = rows[:-1]
    assert [row['call']['name'] for row in steps] == ['context_resolve','artifact_create','artifact_open','artifact_snapshot','action_prepare','artifact_snapshot','artifact_snapshot','action_invoke','artifact_snapshot','action_invoke','artifact_snapshot','artifact_snapshot','artifact_snapshot','artifact_open']
    created, opened, before, prepared, bad_input, bad_stamp, bad_action, guard_check, invoked, after, stale, after_match, after_open = [row['reply'] for row in steps[1:]]
    artifact = created['artifactId']
    assert created['status'] == 'SUCCEEDED' and created['pluginId'] == 'note' and created['appId'] == 's.note.note@1/*#editor'
    assert opened['artifactId'] == artifact and opened['artifactKind'] == 's.note.note'
    pair0, stamp0 = check_pair(before, artifact)
    assert opened['contentStamp'] == stamp0 and steps[3]['call']['arguments']['contentStamp'] == stamp0
    if created.get('contentStamp') is not None: assert created['contentStamp'] == stamp0
    assert prepared['capabilityId'] == 'note.s.note.note@1/*#editor.cmd.setGridVisible'
    guard = prepared['expectedRevision']
    assert set(guard) == {'artifactId','headEditId','cursor'} and guard['artifactId'] == artifact
    assert bad_input['code'] == bad_stamp['code'] == bad_action['code'] == 'INPUT_INVALID'
    assert steps[7]['call']['arguments']['expectedRevision'] == stamp0
    guard_pair, guard_stamp = check_pair(guard_check, artifact)
    assert guard_pair == pair0 and guard_stamp == stamp0
    assert steps[9]['call']['arguments']['expectedRevision'] == guard
    assert invoked['status'] == 'SUCCEEDED' and invoked['revisionBefore'] == guard and invoked['revisionAfter']['artifactId'] == artifact
    assert invoked['revisionAfter'] != guard
    pair1, stamp1 = check_pair(after, artifact)
    pair2, stamp2 = check_pair(after_match, artifact)
    assert pair1 != pair0 and stamp1 != stamp0
    assert stale['code'] == 'PRECONDITION_FAILED' and steps[11]['call']['arguments']['contentStamp'] == stamp0
    assert pair2 == pair1 and stamp2 == stamp1 and steps[12]['call']['arguments']['contentStamp'] == stamp1
    assert after_open['artifactId'] == artifact and after_open['contentStamp'] == stamp1
    print('PASS: framed snapshot stamps, stale refusal, malformed action guard and valid action revision')


def main():
    if len(sys.argv) == 3 and sys.argv[1] == '--verify':
        path = Path(sys.argv[2]).resolve(strict=True)
        assert path.is_relative_to(GENERATED)
        return verify(path)
    if os.environ.get('SNAPSHOT_FIXTURE_OPT_IN') != 'yes':
        raise SystemExit('Set SNAPSHOT_FIXTURE_OPT_IN=yes to mutate one fresh isolated Note artifact')
    folder = Path(os.environ['PROBE_FOLDER']).resolve(strict=True)
    out = Path(os.environ['PROBE_OUTPUT']).resolve(strict=True)
    assert folder.is_dir() and out.is_dir() and folder != out and folder.is_relative_to(GENERATED) and out.is_relative_to(GENERATED)
    assert not any(folder.iterdir()), 'PROBE_FOLDER must be empty'
    assert Path(os.environ['NATIVE_BINARY']).resolve(strict=True).is_file()
    assert Path(os.environ['NATIVE_ENV']).resolve(strict=True).is_file()
    assert not any(os.environ.get(key) for key in ('HUB_URL','HUB_SPACE','HUB_CREDENTIAL_FILE'))
    log = out / 'snapshot-content-live.jsonl'
    env = dict(os.environ, PROBE_STDERR=str(out/'snapshot-content-stderr.log'), PROBE_PROGRESS=str(out/'snapshot-content-progress.jsonl'), S_AGENT_BRIDGE_DIR=str(out/'bridge'))
    with log.open('w') as stream:
        subprocess.run([sys.executable,'-B',str(HERE/'🐍️probe-flow.py'),str(HERE/'snapshot-content-live.jsonl'),'1200'],env=env,stdout=stream,check=True,timeout=1400)
    verify(log)

if __name__ == '__main__': main()
