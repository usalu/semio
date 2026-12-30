"""🔎️ What of live's norm would be lost if m08's state were taken whole: for every held norm file the lines live has and neither m08's text nor any text m08 ever published nor the common base has. Numbers and spaces do not count as a difference. Usage: norm-foreign.py"""
import collections,glob,json,os,re,time
U=os.path.expanduser('~/.local/share/semio/unsealed-2026-12-29/');R='/Users/ueli/Documents/semio/';B=lambda s:f'/Users/Shared/semio-store/v1/blobs/{s[:2]}/{s}';J={r['path']:r for r in json.load(open(U+'m08.judged.json')) if '📕️norm' in r['path']};C=[e for e in json.load(open(U+'bring-m08/c.json')) if '📕️norm' in e['path'] and e['live']];W={e['path'] for e in C};V=collections.defaultdict(list)
for g in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    if '/._' in g: continue
    for l in open(g,errors='replace'):
        if '📕️norm' not in l: continue
        r=json.loads(l)
        if r['path'] in W and r.get('sha256'): V[r['path']].append((r['hlc'],r['hlc'].split('-',2)[2],r['sha256']))
z=lambda l:re.sub(r'\s+','',re.sub(r'(\d+)\.0\b',r'\1',l)).rstrip(',');K=collections.Counter();S=collections.Counter();ex=collections.defaultdict(list);O=[]
def rd(f):
    try:return {z(x) for x in open(f,errors='replace')}
    except OSError:return set()
for e in C:
    p=e['path'];v=sorted(V[p]);cur=[x for x in v if x[2]==e['live']];a=cur[0][1]+' '+time.strftime('%d.',time.localtime(int(cur[0][0][:13])/1000)) if cur else 'no journal';l=rd(R+p);own=rd(e['text'])
    for x in v:
        if x[1]=='g1-m08': own|=rd(B(x[2]))
    if J[p].get('base'): own|=rd(B(J[p]['base']))
    f=[x for x in l-own if len(x)>3];K[('live first by '+a,'something of its own' if f else 'nothing of its own')]+=1
    if f: O.append(p);S[a]+=len(f);ex[a].append((len(f),p[-95:],sorted(f,key=len)[-2:]))
print(time.strftime('%T'),len(C),'held norm files; live has something of its own in',len(O));[print('  ',n,k) for k,n in K.most_common(16)];print(S.most_common(8))
for a,_ in S.most_common(4):
    for x in sorted(ex[a],reverse=True)[:3]: print('  ',a,x[0],x[1],[y[:130] for y in x[2]])
json.dump(O,open(U+'bring-m08/norm-foreign.json','w'),ensure_ascii=False)
