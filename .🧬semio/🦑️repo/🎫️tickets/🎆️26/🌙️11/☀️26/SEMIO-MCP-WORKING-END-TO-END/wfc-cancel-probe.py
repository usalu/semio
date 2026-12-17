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
LIMITS = {'workUnits':10000000,'maximumElapsedMilliseconds':120000,'retainedPolicy':{'maximumItems':1048576,'maximumCopyBytes':268435456,'maximumCapacityBytes':16777216,'maximumReleaseBytes':16777216,'maximumDepth':128}}

def cancelled_running_attempt(terminal, progress_ordinal):
    requested = [event for event in terminal['events'] if event['kind'] == 'cancel-requested']
    finished = [event for event in terminal['events'] if event['kind'] == 'cancelled']
    return (terminal['state'] == 'cancelled' and terminal['proposalState'] == 'none' and bool(requested) and bool(finished) and progress_ordinal < requested[0]['ordinal'] < finished[-1]['ordinal'])

def main():
    if os.environ.get('WFC_CANCEL_FIXTURE_OPT_IN') != 'yes':
        raise SystemExit('Set WFC_CANCEL_FIXTURE_OPT_IN=yes to run this isolated real-job test')
    folder = Path(os.environ['PROBE_FOLDER']).resolve(strict=True)
    if not folder.is_dir() or any(folder.iterdir()): raise SystemExit('PROBE_FOLDER must be a fresh empty directory')
    binary = Path(os.environ['NATIVE_BINARY']).resolve(strict=True)
    model_env = json.loads(Path(os.environ['NATIVE_ENV']).read_text())
    config = json.loads((ROOT / '.mcp.json').read_text())['mcpServers']['semio']['args']
    def setting(key): return config[config.index(key) + 1]
    operation = setting('--operation-policy')
    driver = str(Path(operation).parent / '🏛️host-driver-policy.json')
    command = [str(binary), 'stdio', '--folder', str(folder), '--scopes', setting('--scopes'), '--operation-policy', operation, '--host-driver-policy', driver]
    env = dict(os.environ, **model_env, S_AGENT_BRIDGE_DIR=str(folder / 'bridge'))
    GENERATED.mkdir(exist_ok=True)
    lines = queue.Queue()
    deadline = time.monotonic() + int(os.environ.get('PROBE_TIMEOUT_SECONDS', '1800'))
    initial = json.loads(FIXTURE.read_text())['cancellation']
    attempts = int(os.environ.get('WFC_CANCEL_MAX_ATTEMPTS', '3'))
    if not 1 <= attempts <= 5: raise ValueError('WFC_CANCEL_MAX_ATTEMPTS must be 1..5')
    with (GENERATED / 'wfc-cancel-stderr.log').open('w') as log:
        proc = subprocess.Popen(command, cwd=ROOT, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=log, text=True, bufsize=1)
        threading.Thread(target=lambda: [lines.put(line) for line in proc.stdout], daemon=True).start()
        sequence = 0
        def request(method, params):
            nonlocal sequence
            sequence += 1
            request_id = sequence
            proc.stdin.write(json.dumps({'jsonrpc':'2.0','id':request_id,'method':method,'params':params})+'\n'); proc.stdin.flush()
            while True:
                left = deadline - time.monotonic()
                if left <= 0: raise TimeoutError('probe deadline expired')
                try: msg = json.loads(lines.get(timeout=left))
                except queue.Empty: raise TimeoutError('probe deadline expired')
                if msg.get('id') == request_id:
                    if msg.get('error'): raise RuntimeError(f'{method}: {msg["error"]}')
                    return msg['result']
        def call(name, args, allow_error=False):
            result = request('tools/call', {'name':name,'arguments':args})
            if result.get('isError') and not allow_error: raise RuntimeError((name,result.get('structuredContent')))
            return result
        def content(result): return result['structuredContent']
        def snapshot(artifact):
            value = content(call('artifact_snapshot', {'artifactId':artifact}))
            assert value['artifactId'] == artifact
            untrusted = value['untrusted']; body = untrusted['content']; revision = untrusted['provenance']['revision']
            pack, spr = (base64.b64decode(body[key], validate=True) for key in ('packBase64','sprBase64'))
            assert pack and spr and revision['contentSha256'] == hashlib.sha256(pack + spr).hexdigest()
            return pack, spr, revision
        def page(handle, job_id, artifact):
            result = content(call('inference_events', {'jobHandle':handle}))
            assert result['jobHandle'] == handle
            job = result['job']
            assert (job['jobId'],job['documentId'],job['pluginId'],job['artifactKind'],job['serviceId'],job['site']) == (job_id,artifact,'wfc','s.wfc.bitmap','s.wfc.bitmap.solve','guest')
            return job
        try:
            request('initialize', {'protocolVersion':'2025-06-18','capabilities':{},'clientInfo':{'name':'wfc-cancel-probe','version':'1'}})
            proc.stdin.write(json.dumps({'jsonrpc':'2.0','method':'notifications/initialized'})+'\n'); proc.stdin.flush()
            call('context_resolve', {'locale':'en'})
            outcomes = []
            for surface in ('job_cancel','inference_cancel'):
                artifact = 'wfc-cancel-' + uuid.uuid4().hex
                created = content(call('artifact_create', {'artifactId':artifact,'kind':'s.wfc.bitmap','initial':initial}))
                assert created['status'] == 'SUCCEEDED' and created['pluginId'] == 'wfc' and created['appId'] == 's.wfc.bitmap@1/*#editor'
                opened = content(call('artifact_open', {'artifactId':artifact}))
                assert opened['artifactId'] == artifact and opened['artifactKind'] == 's.wfc.bitmap'
                baseline = snapshot(artifact)
                for attempt in range(1, attempts + 1):
                    submission = content(call('inference_submit', {'documentId':artifact,'pluginId':'wfc','inferenceSchema':'s.wfc.bitmap.solve','revision':0,'documentGeneration':1,'cancellationId':artifact+f'-{attempt}',**LIMITS}))
                    handle = submission['jobHandle']; job_id = submission['job']['jobId']
                    while True:
                        active = page(handle, job_id, artifact)
                        if active['state'] == 'running' and active['progress']: break
                        if active['state'] in ('succeeded','failed','cancelled'): break
                        if time.monotonic() >= deadline: raise TimeoutError('active progress not observed')
                        time.sleep(0.05)
                    if active['state'] != 'running' or not active['progress']:
                        if active['state'] != 'succeeded': raise AssertionError(('job ended before progress',active))
                        if active.get('proposalState') == 'offered': call('inference_cancel', {'jobHandle':handle})
                        assert snapshot(artifact) == baseline
                        continue
                    observed = active['progress'][-1]
                    args = {'jobHandle':handle}
                    response = call(surface, args, allow_error=True)
                    if response.get('isError'):
                        detail = content(response)
                        if detail.get('code') != 'PRECONDITION_FAILED': raise AssertionError((surface,detail))
                        assert snapshot(artifact) == baseline
                        continue
                    accepted = content(response)
                    cancelled_page = accepted['job'] if surface == 'inference_cancel' else None
                    if surface == 'job_cancel': assert accepted['jobId'] == job_id and accepted['cancelRequested'] is True
                    else: assert accepted['jobHandle'] == handle and cancelled_page['jobId'] == job_id and cancelled_page['cancelRequested'] is True
                    while True:
                        terminal = page(handle, job_id, artifact)
                        if terminal['state'] in ('succeeded','failed','cancelled'): break
                        if time.monotonic() >= deadline: raise TimeoutError('cancelled worker did not settle')
                        time.sleep(0.05)
                    events = terminal['events']
                    progress_ordinal = observed['cursor']
                    requested = [event for event in events if event['kind'] == 'cancel-requested']
                    finished = [event for event in events if event['kind'] == 'cancelled']
                    if cancelled_running_attempt(terminal, progress_ordinal):
                        assert terminal['cancelRequested'] is True and terminal.get('proposal') is None and terminal.get('result') is None
                        assert snapshot(artifact) == baseline
                        outcomes.append({'surface':surface,'artifactId':artifact,'jobId':job_id,'attempt':attempt,'progress':observed,'cancelEventOrdinal':requested[0]['ordinal'],'terminalEventOrdinal':finished[-1]['ordinal'],'revision':baseline[2]})
                        break
                    if terminal['state'] == 'cancelled' and terminal['proposalState'] == 'cancelled':
                        assert snapshot(artifact) == baseline
                        continue
                    raise AssertionError(('unexpected cancellation settlement',terminal))
                else:
                    raise RuntimeError(f'{surface}: active cancellation lost all {attempts} bounded attempts')
            (GENERATED / 'wfc-cancel-result.json').write_text(json.dumps({'outcome':'PASS','surfaces':outcomes})+'\n')
            print('PASS: both cancellation surfaces settled active WFC jobs and preserved their snapshot revisions')
        finally:
            proc.stdin.close()
            try: proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                proc.terminate()
                try: proc.wait(timeout=5)
                except subprocess.TimeoutExpired: proc.kill(); proc.wait()

if __name__ == '__main__': main()
