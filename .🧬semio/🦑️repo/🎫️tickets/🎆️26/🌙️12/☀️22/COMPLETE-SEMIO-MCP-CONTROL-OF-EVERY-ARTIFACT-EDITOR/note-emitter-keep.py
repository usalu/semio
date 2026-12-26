"""🏷️ Records the already built describe emitter as current, so that a guest-only change of the tree relinks the component without
rebuilding the host tool that reads it. Refuses when the emitter is missing or a change since it was built touches its own sources or
the channel version."""
import json, os, pathlib, subprocess, sys

root = pathlib.Path(__file__).resolve().parents[7]
ticket = pathlib.Path(__file__).resolve().parent
source = root / '.cache/native-mcp/src'
emitter = root / '.cache/native-mcp/models/t/prototype/semio-plugin-describe'
channel = source / '🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🦀️.rs'
if not emitter.exists() or channel.stat().st_mtime > emitter.stat().st_mtime:
    sys.exit('no emitter, or the channel changed after it was built')
bun = os.path.expanduser('~/.local/share/semio/launcher/bin/bun')
code = 'const {sourceStampV1}=await import(process.argv[1]); console.log(sourceStampV1(process.argv[2], process.argv[3]))'
done = subprocess.run([bun, '-e', code, str(ticket / 'source-stamp.mjs'), str(source), str(root / '.cache/native-mcp/source-stamp-cache.json')], capture_output=True, text=True)
rows = done.stdout.strip().splitlines()
if not rows or len(rows[-1]) != 16:
    sys.exit('no stamp: ' + done.stderr[-300:] + done.stdout[-100:])
path = ticket / '🗑️generated/H/models.json'
state = json.loads(path.read_text(encoding='utf-8'))
state['emitter'] = rows[-1]
path.write_text(json.dumps(state, ensure_ascii=False, indent=1), encoding='utf-8')
print('emitter kept for', rows[-1])
