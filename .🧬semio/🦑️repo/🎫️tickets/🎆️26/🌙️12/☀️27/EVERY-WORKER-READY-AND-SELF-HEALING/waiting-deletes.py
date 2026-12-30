"""🗑️ Which deletions of the hub wait: paths whose newest journal entry of any machine is a put and that are missing on live (journals reach back to about 8 December, older paths are not seen). Grouped; norm's compared with the landed stage's list. Usage: waiting-deletes.py"""
import collections,glob,json,os,time
R='/Users/ueli/Documents/semio/';last={}
for f in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    for l in open(f,errors='replace'):
        i=l.find('"path":"')
        if i<0: continue
        h=l[l.find('"hlc":"')+7:];h=h[:h.find('"')];p=l[i+8:];p=p[:p.find('"')]
        if '\\' in p or p.startswith('.git/'): continue
        if h>last.get(p,('',))[0]: last[p]=(h,'"operation":"put"' in l)
M=[p for p,(h,o) in last.items() if o and not os.path.lexists(R+p)];d=set(json.load(open(os.path.expanduser('~/.local/share/semio/m08-norm-CHECK-stage/stage.json')))['deletes']);G=collections.Counter('/'.join(p.split('/')[:3]) for p in M);print(time.strftime('%T'),'missing on live, last entry a put:',len(M),G.most_common(14))
n=[p for p in M if p.startswith(('✏️s/🔌️plugins/📕️norm/','🌎️hub/🧩️compositions/📕️norm/'))];print('norm: seen',len(n),'of them in the stage',sum(p in d for p in n),'not in it',[p[-90:] for p in n if p not in d][:5],'| stage deletions without an entry seen',sum(p not in last for p in d))
