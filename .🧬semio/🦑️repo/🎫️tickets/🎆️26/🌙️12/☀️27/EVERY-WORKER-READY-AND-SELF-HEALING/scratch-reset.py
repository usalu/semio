"""♻️ Sets the scratch live back to today's live for the test of m08-answer.py, then (second call with `send`) lets m08's texts arrive. Usage: scratch-reset.py live|send"""
import json,os,shutil,sys,time
X='/private/tmp/claude-501/s/140838677978/scratchpad/wayback/';U=os.path.expanduser('~/.local/share/semio/unsealed-2026-12-29/');R='/Users/ueli/Documents/semio/';s=X+'store/origins/g1-m08/segments/1.jsonl'
if sys.argv[1]=='live':
    for l in open(s): p=json.loads(l)['path'];t=X+'live/'+p;os.path.lexists(t) and os.unlink(t);os.makedirs(os.path.dirname(t),exist_ok=True);os.path.isfile(R+p) and shutil.copyfile(R+p,t)
    os.rename(s,X+'later.jsonl')
else:
    T={r['path']:r['text'] for r in json.load(open(U+'m08.judged.json'))}
    for l in open(X+'later.jsonl'): p=json.loads(l)['path'];shutil.copyfile(T[p],X+'live/'+p+'.n');os.replace(X+'live/'+p+'.n',X+'live/'+p)
    os.rename(X+'later.jsonl',s)
