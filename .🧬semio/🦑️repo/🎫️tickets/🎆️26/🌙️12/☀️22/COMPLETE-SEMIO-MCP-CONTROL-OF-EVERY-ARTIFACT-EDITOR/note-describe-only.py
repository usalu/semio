"""🏷️ Marks the linked note component as built from the present source, after checking that nothing it is made of is newer than its build began; native-models.mjs then only describes and packs it. python3 note-describe-only.py"""
import json, os, subprocess, sys
os.chdir('/Users/ueli/Documents/semio')
T = '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR'
S = os.path.abspath('.cache/native-mcp/src'); image = os.path.abspath('.cache/native-mcp/models/t/wasm32-wasip2/prototype/semio_hub_note_component.wasm')
begun = os.path.getmtime('.cache/native-mcp/gateway-built'); allowed = {'✏️s/Cargo.lock', '🌎️hub/🧩️compositions/🪵️sourcing/Cargo.lock'}
newer = [os.path.relpath(f'{r}/{n}', S) for top in ('🧰️framework', '✏️s', '🌎️hub') for r, d, fs in os.walk(f'{S}/{top}') if 'node_modules' not in r for n in fs if os.lstat(f'{r}/{n}').st_mtime > begun]
if set(newer) - allowed: sys.exit(f'newer than the build: {newer[:5]}')
if os.path.getmtime(image) < begun: sys.exit('the linked component is older than the gateway')
bun = os.path.expanduser('~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun')
line = next(l for l in open(T + '/native-models.mjs', encoding='utf8') if 'const stampCache' in l).strip().rstrip(';')
code = f"import {{sourceStampV1}} from {json.dumps(os.path.abspath(T + '/source-stamp.mjs'))}; import {{join}} from 'node:path'; const root={json.dumps(os.getcwd())}, source={json.dumps(S)}, ticket={json.dumps(os.path.abspath(T))}, out=join(ticket,'🗑️generated','H'), own=join(root,'.cache/native-mcp/models'); {line}; console.log(sourceStampV1(source, stampCache))"
stamp = subprocess.run([bun, '-e', code], capture_output=True, text=True)
value = stamp.stdout.strip()
if len(value) != 16: sys.exit('no stamp: ' + stamp.stderr[-400:] + value)
path = T + '/🗑️generated/H/models.json'; state = json.load(open(path)); state['plugins']['note'].update(source=value, image=image)
json.dump(state, open(path, 'w'), ensure_ascii=False, indent=1); print('note is linked from', value)
