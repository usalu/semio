"""🧨️ Names the frames of recorded traps: trap-names.py <traps.json> <keep.txt> <named core.wasm>"""
import json,re,subprocess,sys
src=open(sys.argv[0].replace('trap-names','profile-names')).read(); i=src.index('for w in json.load'); exec(compile(src[:i],'names','exec'))
seen=set()
for t in json.load(open(sys.argv[1])):
    k=tuple(t['frames'][:30])
    if k in seen: continue
    seen.add(k); print('==',t['reason'][:160]); [print('  ',name(re.sub(r'^\$?(func|f)?(\d+)$',r'wasm-function[\2]',f))[:300]) for f in t['frames'][:60]]
