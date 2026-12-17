import base64
import hashlib
import json
import os
import queue
import subprocess
import threading
import time
import uuid
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[6]
GENERATED = HERE / '🗑️generated'
FIXTURE = ROOT / '✏️s/🧑‍💻dev/🤝️mcp-client-e2e/🧫️initial-artifact.json'

def main():
    if os.environ.get('WFC_APPROVAL_FIXTURE_OPT_IN') != 'yes':
        raise SystemExit('Set WFC_APPROVAL_FIXTURE_OPT_IN=yes for an isolated destructive test with --auto-approve all')
    decoder = Path(os.environ['WFC_SNAPSHOT_DECODER']).resolve(strict=True)
    if not decoder.is_file() or not os.access(decoder, os.X_OK):
        raise SystemExit('WFC_SNAPSHOT_DECODER must name an executable authoritative WFC snapshot decoder')
    folder = Path(os.environ['PROBE_FOLDER']).resolve(strict=True)
    if not folder.is_dir() or any(folder.iterdir()):
        raise SystemExit('PROBE_FOLDER must be a fresh empty directory')
    binary = Path(os.environ['NATIVE_BINARY']).resolve(strict=True)
    model_env = json.loads(Path(os.environ['NATIVE_ENV']).read_text())
    config = json.loads((ROOT / '.mcp.json').read_text())['mcpServers']['semio']['args']
    def setting(key): return config[config.index(key) + 1]
    operation = setting('--operation-policy')
    driver = str(Path(operation).parent / '🏛️host-driver-policy.json')
    command = [str(binary), 'stdio', '--folder', str(folder), '--scopes', setting('--scopes'), '--operation-policy', operation, '--host-driver-policy', driver, '--auto-approve', 'all']
    env = dict(os.environ, **model_env, S_AGENT_BRIDGE_DIR=str(folder / 'bridge'))
    GENERATED.mkdir(exist_ok=True)
    lines = queue.Queue()
    deadline = time.monotonic() + int(os.environ.get('PROBE_TIMEOUT_SECONDS', '1800'))
    fixture = json.loads(FIXTURE.read_text())
    with (GENERATED / 'wfc-approval-undo-stderr.log').open('w') as log:
        proc = subprocess.Popen(command, cwd=ROOT, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=log, text=True, bufsize=1)
        threading.Thread(target=lambda: [lines.put(line) for line in proc.stdout], daemon=True).start()
        sequence = 0
        def request(method, params):
            nonlocal sequence
            sequence += 1
            request_id = sequence
            proc.stdin.write(json.dumps({'jsonrpc':'2.0','id':request_id,'method':method,'params':params})+'\n')
            proc.stdin.flush()
            while True:
                left = deadline - time.monotonic()
                if left <= 0: raise TimeoutError('probe deadline expired')
                try: msg = json.loads(lines.get(timeout=left))
                except queue.Empty: raise TimeoutError('probe deadline expired')
                if msg.get('id') == request_id:
                    if msg.get('error'): raise RuntimeError(f'{method}: {msg["error"]}')
                    return msg['result']
        def call(name, args, error=False):
            result = request('tools/call', {'name':name,'arguments':args})
            if bool(result.get('isError')) != error: raise AssertionError((name, result))
            return result.get('structuredContent', {})
        def snapshot(artifact):
            value = call('artifact_snapshot', {'artifactId':artifact})
            assert value['artifactId'] == artifact
            content = value['untrusted']['content']
            for field in ('packBase64', 'sprBase64'):
                assert base64.b64decode(content[field], validate=True)
            decoded = subprocess.run([str(decoder)], input=json.dumps(content), text=True, capture_output=True, check=True, timeout=120)
            payload = json.loads(decoded.stdout)
            assert isinstance(payload, dict) and payload.get('schema') == 's.wfc.bitmap'
            return value, payload
        try:
            request('initialize', {'protocolVersion':'2025-06-18','capabilities':{},'clientInfo':{'name':'wfc-approval-undo-probe','version':'1'}})
            proc.stdin.write(json.dumps({'jsonrpc':'2.0','method':'notifications/initialized'})+'\n'); proc.stdin.flush()
            call('context_resolve', {'locale':'en'})
            artifact = 'wfc-approval-' + uuid.uuid4().hex
            created = call('artifact_create', {'artifactId':artifact,'kind':'s.wfc.bitmap','initial':fixture['solve']})
            assert created['status'] == 'SUCCEEDED' and created['pluginId'] == 'wfc' and created['appId'] == 's.wfc.bitmap@1/*#editor'
            opened = call('artifact_open', {'artifactId':artifact})
            assert opened['artifactId'] == artifact and opened['artifactKind'] == 's.wfc.bitmap'
            before, initial = snapshot(artifact)
            assert initial['pinned'] == [] and initial['output']['width'] == initial['output']['height'] == 1
            limits = {'workUnits':10000000,'maximumElapsedMilliseconds':120000,'retainedPolicy':{'maximumItems':1048576,'maximumCopyBytes':268435456,'maximumCapacityBytes':16777216,'maximumReleaseBytes':16777216,'maximumDepth':128}}
            submitted = call('inference_submit', {'documentId':artifact,'pluginId':'wfc','inferenceSchema':'s.wfc.bitmap.solve','revision':0,'documentGeneration':1,'cancellationId':artifact+'-solve',**limits})
            handle = submitted['jobHandle']; job_id = submitted['job']['jobId']
            while True:
                page = call('inference_events', {'jobHandle':handle})['job']
                assert page['jobId'] == job_id and page['documentId'] == artifact and page['pluginId'] == 'wfc' and page['serviceId'] == 's.wfc.bitmap.solve' and page['site'] == 'guest'
                if page['proposalState'] == 'offered': break
                if page['state'] in ('failed','cancelled','succeeded'): raise AssertionError(page)
                if time.monotonic() >= deadline: raise TimeoutError('no offered proposal')
                time.sleep(0.5)
            proposal = page['proposal']; offered = proposal['hash']
            assert proposal['action'] == 'pin-solution' and proposal['capabilityId'] == 'wfc.s.wfc.bitmap@1/*#editor.cmd.pin-solution'
            assert proposal['input']['pixels'] == fixture['result']['pixels'] and proposal['input']['contradiction'] is False
            bound = {'domain':'semio.mcp.inference-proposal/v1','serviceId':'s.wfc.bitmap.solve','documentId':artifact,'capabilityId':proposal['capabilityId'],'input':proposal['input']}
            assert hashlib.sha256(json.dumps(bound, sort_keys=True, separators=(',', ':'), ensure_ascii=False).encode()).hexdigest() == offered
            wrong = ('0' if offered[0] != '0' else '1') + offered[1:]
            refused = call('inference_approve', {'jobHandle':handle,'proposalHash':wrong}, error=True)
            assert refused['code'] == 'PRECONDITION_FAILED'
            _, still_initial = snapshot(artifact); assert still_initial == initial
            approved = call('inference_approve', {'jobHandle':handle,'proposalHash':offered})
            page = approved['job']; commit = page['commit']; undo = approved['undoToken']
            assert page['jobId'] == job_id and page['proposalState'] == 'approved' and commit['status'] == 'SUCCEEDED' and commit['capabilityId'] == proposal['capabilityId'] and undo
            assert commit['revisionBefore']['artifactId'] == commit['revisionAfter']['artifactId'] == artifact
            assert commit['revisionBefore']['headEditId'] != commit['revisionAfter']['headEditId']
            after, changed = snapshot(artifact)
            assert changed['pinned'] == [{'x':0,'y':0,'color':0}]
            expected = dict(initial, pinned=changed['pinned']); assert changed == expected
            assert before['untrusted']['content']['sprBase64'] != after['untrusted']['content']['sprBase64']
            refused = call('inference_approve', {'jobHandle':handle,'proposalHash':offered}, error=True)
            assert refused['code'] == 'PRECONDITION_FAILED'
            undone = call('history_undo', {'undoToken':undo})
            assert undone['members'] > 0 and not undone['warnings']
            restored, payload = snapshot(artifact)
            assert payload == initial
            assert restored['untrusted']['content']['sprBase64'] != after['untrusted']['content']['sprBase64']
            (GENERATED / 'wfc-approval-undo-result.json').write_text(json.dumps({'outcome':'PASS','artifactId':artifact,'jobId':job_id,'proposalHash':offered,'wrongHashRefused':True,'duplicateRefused':True,'revisionBefore':commit['revisionBefore'],'revisionAfter':commit['revisionAfter'],'exactPayloadRestored':True})+'\n')
            print('PASS: live WFC proposal, commit, and exact undo payload')
        finally:
            proc.stdin.close()
            try: proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                proc.terminate()
                try: proc.wait(timeout=5)
                except subprocess.TimeoutExpired: proc.kill(); proc.wait()

if __name__ == '__main__': main()
