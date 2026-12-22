from pathlib import Path
import hashlib
import json
import os
import selectors
import subprocess
import sys
import time

repository = Path('/Users/ueli/Documents/semio')
frontend = Path('/Users/ueli/.local/share/semio/repo/g/0c3b632b673d3e83f6c13e11a74febd35319dcc1ea1317763e99c994b783d91e/repo')
pair = json.loads((frontend.parent / 'pair.json').read_text())
source = (frontend.parent / 'release-source.json').read_bytes()
assert hashlib.sha256(source).hexdigest() == pair['release']
binary = json.loads(source)['binary']
with frontend.open('rb') as executable:
    assert hashlib.file_digest(executable, 'sha256').hexdigest() == pair['frontend'] == binary['sha256']
assert frontend.stat().st_size == binary['bytes']
request = json.loads(sys.argv[1])
assert request['method'] in ('resources/read', 'tools/call')
if request['method'] == 'tools/call':
    assert request['params']['name'] in ('ticket_close', 'claim_release', 'claim_list', 'ticket_page')
env = {**os.environ, 'SEMIO_LANGUAGE': 'en', 'SEMIO_REPO_SELF_REINSTALL': 'off', 'SEMIO_REPO_BINARY': str(frontend), 'SEMIO_TOOL_REPO': str(frontend)}
with subprocess.Popen([str(frontend), 'mcp', 'codex'], cwd=repository, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, bufsize=0) as server:
    with selectors.DefaultSelector() as selector:
        selector.register(server.stdout, selectors.EVENT_READ)
        pending = bytearray()

        def send(message):
            server.stdin.write(json.dumps({'jsonrpc': '2.0', **message}, ensure_ascii=False).encode() + b'\n')

        def receive(identity, timeout):
            ends = time.monotonic() + timeout
            while time.monotonic() < ends:
                while b'\n' in pending:
                    raw, _, remaining = pending.partition(b'\n')
                    pending[:] = remaining
                    if not raw:
                        continue
                    decoded = json.loads(raw)
                    if decoded.get('id') == identity:
                        return decoded
                if selector.select(max(0, ends - time.monotonic())):
                    batch = os.read(server.stdout.fileno(), 65536)
                    if not batch:
                        raise RuntimeError(f'Repo MCP exited before reply {identity}')
                    pending.extend(batch)
            raise TimeoutError(f'Repo MCP reply {identity} exceeded its deadline')

        try:
            send({'id': 1, 'method': 'initialize', 'params': {'protocolVersion': '2025-03-26', 'capabilities': {}, 'clientInfo': {'name': 'codex', 'version': '1'}}})
            assert 'result' in receive(1, 15)
            send({'method': 'notifications/initialized'})
            send({'id': 2, **request})
            response = receive(2, 150)
            print(json.dumps(response, ensure_ascii=False))
            if 'error' in response or response.get('result', {}).get('isError'):
                raise SystemExit(1)
        finally:
            server.stdin.close()
            try:
                server.wait(timeout=3)
            except subprocess.TimeoutExpired:
                server.terminate()
