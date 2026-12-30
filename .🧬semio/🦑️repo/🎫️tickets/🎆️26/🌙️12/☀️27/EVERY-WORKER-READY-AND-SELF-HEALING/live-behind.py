"""⏪️ For every held file of a machine: is live's text really newer than the text the edit started from, or an older state that came back? Goes by the first appearance of each text in all journals. Writes `bring-<m>/age.json` {path: verdict}. Usage: live-behind.py <m08>"""
import collections,glob,hashlib,json,os,sys,time
U=os.path.expanduser('~/.local/share/semio/unsealed-2026-12-29/');R='/Users/ueli/Documents/semio/';m=sys.argv[1];C=[e for e in json.load(open(U+f'bring-{m}/c.json')) if e['live']];J={r['path']:r for r in json.load(open(U+m+'.judged.json'))};want={e['path'] for e in C};V=collections.defaultdict(list)
for g in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    if '/._' in g: continue
    o=g.split('/')[-3][3:]
    for l in open(g,errors='replace'):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if p in want: r=json.loads(l);V[p].append((r['hlc'],o,r.get('sha256') if r['operation']=='put' else None))
f=lambda h:time.strftime('%d. %H:%M',time.localtime(int(h[:13])/1000));A={};c=collections.Counter();who=collections.Counter();ex=[]
for e in C:
    p=e['path'];v=sorted(V[p]);b=J[p].get('base');l=e['live'];first=lambda s:next((x for x in v if x[2]==s),None);last=lambda s:next((x for x in reversed(v) if x[2]==s),None);fl,fb=first(l),first(b) if b else None
    if not b: k='base not known'
    elif not fb: k='base is in no journal'
    elif not fl: k='live is in no journal'
    elif fl[0]<fb[0]:
        k='LIVE IS BEHIND: its text is older than the base';h=last(l);later=[x for x in v if x[0]>fb[0] and x[2]==l];who[(later[0][1]+' put the old text back '+f(later[0][0])[:3]) if later else 'the newer entry never reached live ('+fb[1]+' '+f(fb[0])[:3]+')']+=1
    else: k='live is really newer'
    A[p]=k;c[(e['reason'][:40],k)]+=1
    if k.startswith('LIVE') and len(ex)<4: ex.append((p[-80:],'live',f(fl[0]),fl[1],'base',f(fb[0]),fb[1],'newest entry',f(v[-1][0]),v[-1][1],v[-1][2]==l))
json.dump(A,open(U+f'bring-{m}/age.json','w'),ensure_ascii=False);print(time.strftime('%T'),m,len(A),collections.Counter(A.values()).most_common());[print('  ',n,k) for k,n in c.most_common(14)];print('how:',who.most_common(8));[print('  ',x) for x in ex]
n=[p for p in A if '📕️norm' in p];print('norm:',collections.Counter(A[p] for p in n))
