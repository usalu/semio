"""🔒️ Writes the list of tracked lock files `lay-actor-input-once.py` changes: all that name the two crates; prints which of them live-is-whole may still work on, so a landing of theirs means laying the stage anew. Reads only, beside the list."""
import subprocess,sys
OPEN=('remodeling','note','animate','lowpoly','psd','🗄️stdio/🗿️artifacts/🧿️semio','journey-driver','iso16757','forms','🚀️space')
import re
rows=[p for p in subprocess.run(['git','ls-files','-z','--','*Cargo.lock'],capture_output=True,check=True).stdout.decode().split('\0') if p and not p.startswith('.🧬semio/')]
out=[];left=[]
for p in rows:
    try:t=open(p,encoding='utf-8').read()
    except FileNotFoundError:continue
    if 'name = "semio-plugin-actor-input-wire"' not in t and 'name = "semio-plugin-actor-input-decoder"' not in t:continue
    out.append(p);left+=[p] if any(w in p for w in OPEN) else []
open(sys.argv[1],'w').write('\n'.join(out)+'\n');print(len(rows),'locks,',len(out),'to change,',len(left),'match an open name:')
for p in left:print('  ',p)
