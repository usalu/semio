import json
import os
from pathlib import Path
import queue
import shutil
import subprocess
import sys
import tempfile
import threading

codex = shutil.which('codex')
repo = shutil.which('repo')
assert codex and repo
outside = Path(Path.cwd().anchor)
generated = Path(__file__).parent / '🗑️generated'
mode = sys.argv[1] if len(sys.argv) > 1 else 'probe'
root_argument = sys.argv[2] if len(sys.argv) > 2 else None

def write(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(value if isinstance(value, str) else json.dumps(value), encoding='utf-8')

with tempfile.TemporaryDirectory(prefix='cx-', dir=generated) as work:
    scratch = Path(work)
    profile = scratch / 'home'
    roots = [scratch / 'one α', scratch / 'two β']
    trust = '\n'.join(f'[projects.{json.dumps(str(root), ensure_ascii=False)}]\ntrust_level = "trusted"\n' for root in roots)
    write(profile / 'config.toml', 'model_provider = "fixture"\n[model_providers.fixture]\nname = "Fixture"\nbase_url = "http://127.0.0.1:9"\n' + trust)
    variants = [".", None] if mode == 'probe' else [mode, mode]
    for i, (root, variant) in enumerate(zip(roots, variants)):
        write(root / '.git' / 'HEAD', 'ref: refs/heads/main\n')
        (root / '.git' / 'objects').mkdir()
        (root / '.git' / 'refs' / 'heads').mkdir(parents=True)
        write(root / 'package.json', {'workspaces': []})
        write(root / '📋️project.json', {})
        write(root / '.🧬semio/🦑️repo/🎯️goals/GOAL/🎯️goal.json', {'title': f'Checkout {i} goal', 'description': '', 'prompt': '', 'status': 'open', 'client': 'codex', 'llm': 'gpt-6.2-sol'})
        if root_argument:
            sections = Path(root_argument).read_text(encoding='utf-8').split('[mcp_servers.')
            section = next(section for section in sections if section.startswith('repo]'))
            text = '[mcp_servers.' + section
        else:
            text = f'[mcp_servers.repo]\ncommand = "repo"\nargs = ["mcp"]\nenv = {{ SEMIO_REPO_MCP_CLIENT = "codex" }}\nenabled = true\n'
            if variant is not None:
                text += f'cwd = {json.dumps(variant)}\n'
        write(root / '.codex/config.toml', text)
        (root / 'nested').mkdir()
    env = dict(os.environ, CODEX_HOME=str(profile), SEMIO_LANGUAGE='en')
    for key in ['SEMIO_WORKSPACE_ROOT', 'REPO_ROOT', 'CODEX_API_KEY', 'OPENAI_API_KEY', 'CHATGPT_AUTH_TOKEN']:
        env.pop(key, None)
    with (generated / 'codex-mcp-diagnostic.log').open('w', encoding='utf-8') as errors:
        child = subprocess.Popen([codex, '-c', 'features.code_mode_host=true', 'app-server'], cwd=outside, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=errors, text=True, bufsize=1)
        lines = queue.Queue()
        def output():
            for row in child.stdout:
                lines.put(json.loads(row))
        threading.Thread(target=output, daemon=True).start()
        sequence = 0
        def request(method, params):
            global sequence
            sequence += 1
            child.stdin.write(json.dumps({'id': sequence, 'method': method, 'params': params}) + '\n')
            child.stdin.flush()
            while True:
                result = lines.get(timeout=20)
                if result.get('id') == sequence:
                    return result
        try:
            initialized = request('initialize', {'clientInfo': {'name':'repo-fixture', 'version':'1'}, 'capabilities': {'experimentalApi': True}})
            assert 'result' in initialized, initialized
            child.stdin.write(json.dumps({'method':'initialized'})+'\n')
            child.stdin.flush()
            reads = []
            for i, root in enumerate(roots):
                config = request('config/read', {'cwd': str(root / 'nested'), 'includeLayers': True})
                assert 'result' in config, config
                print(f'fixture {i} effective server', config['result']['config'].get('mcp_servers', {}).get('repo'), flush=True)
                thread = request('thread/start', {'cwd': str(root / 'nested'), 'ephemeral': True})
                assert 'result' in thread, thread
                params = {'server': 'repo', 'uri': 'repo://goals', 'threadId': thread['result']['thread']['id']}
                reads.append(params)
                data = request('mcpServer/resource/read', params)
                print(f'fixture {i} resource', data, flush=True)
                if mode == 'probe' and i == 0:
                    assert data['error']['code'] == -32010 and 'did not advertise roots' in data['error']['message'], data
                else:
                    assert 'result' in data, data
                    blob = json.dumps(data, ensure_ascii=False)
                    assert f'Checkout {i} goal' in blob and f'Checkout {1-i} goal' not in blob, data
            if mode != 'probe':
                again = request('mcpServer/resource/read', reads[0])
                assert 'Checkout 0 goal' in json.dumps(again) and 'Checkout 1 goal' not in json.dumps(again), again
        finally:
            child.terminate()
            try:
                child.wait(timeout=5)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait(timeout=5)
