"""📕️ The unsent norm work of m08 as ONE stage: new files, clean edits, and the edits git joins with live's newer part; clashes are described, older texts left out. Texts and live are checked again. Usage: norm-package.py [build]"""
import collections,difflib,hashlib,json,os,re,shutil,subprocess,sys,time
U=os.path.expanduser('~/.local/share/semio/unsealed-2026-12-29/');R='/Users/ueli/Documents/semio/';B=lambda s:f'/Users/Shared/semio-store/v1/blobs/{s[:2]}/{s}';sha=lambda f:hashlib.sha256(open(f,'rb').read()).hexdigest() if os.path.isfile(f) else None
ok=lambda p:'📕️norm' in p;L={k:[e for e in json.load(open(U+f'bring-m08/{k}.json')) if ok(e['path'])] for k in 'abcx'};J={r['path']:r for r in json.load(open(U+'m08.judged.json')) if ok(r['path'])};s=os.path.expanduser('~/.local/share/semio/m08-bring-norm-stage');build='build' in sys.argv;b={};c=collections.Counter();clash=[];out=[]
if build:
    if os.path.exists(s+'/stage.json'): sys.exit('exists already')
def put(p,x,l):
    b[p]=l
    if build and x is not None: d=s+'/tree/'+p;os.makedirs(os.path.dirname(d),exist_ok=True);open(d,'wb').write(x)
for k in 'ab':
    for e in L[k]:
        l=sha(R+e['path'])
        if l!=e['live']: c['live moved']+=1;out.append(e);continue
        put(e['path'],None if sha(s+'/tree/'+e['path'])==e['sha256'] else open(e['text'],'rb').read(),l);c['new' if l is None else 'edit']+=1
for e in L['c']:
    j=J[e['path']];l=sha(R+e['path'])
    if e['reason'].startswith('merges cleanly, written after') and j.get('base') and l==e['live']:
        if build and os.path.isfile(s+'/tree/'+e['path']): put(e['path'],None,l);c['joined']+=1;continue
        g=subprocess.run(['git','merge-file','-p','-q',R+e['path'],B(j['base']),e['text']],capture_output=True)
        if g.returncode==0: put(e['path'],g.stdout,l);c['joined']+=1;continue
    (clash if e['reason'].startswith('clash') else out).append(e);c['held: '+e['reason'][:40]]+=1
if build: json.dump({"version":1,"id":"m08-bring-norm-stage","lane":"agent","title":"Unsent work of g1-m08: norm, whole","bases":b,"deletes":[]},open(s+'/stage.json','w'),ensure_ascii=False,indent=1);json.dump({'clash':clash,'held':out,'locks':[e['path'] for e in L['x']]},open(s+'/held.json','w'),ensure_ascii=False)
print(time.strftime('%T'),'norm',len(b),flush=True);print(time.strftime('%T'),'norm',len(b),'files',dict(c),'| lock files',len(L['x']))
W=collections.Counter();K=collections.Counter();ex={}
for e in clash:
    j=J[e['path']];W[(j.get('liveHlc') or '-').split('-',2)[-1]+' '+time.strftime('%d. %H',time.localtime(int((j.get('liveHlc') or '0')[:13] or 0)/1000))]+=1
    o=open(B(j['base']),errors='replace').read().split('\n') if j.get('base') and os.path.isfile(B(j['base'])) else [];n=open(R+e['path'],errors='replace').read().split('\n');d=[x for x in difflib.unified_diff(o,n,n=0,lineterm='') if x[:1] in '+-' and x[:3] not in('+++','---')];q=re.sub(r'\d+(\.\d+)?','#',' '.join(d))[:170];q=re.sub(r'en#|din#|\w*[A-Z]\w+','X',q);K[(len(d),q[:110])]+=1;ex.setdefault((len(d),q[:110]),(e['path'],d[:4],e['written']))
print('clashes',len(clash),'live from',W.most_common(6));print('what live changed there:');[print('  ',v,k[0],'lines',k[1]) for k,v in K.most_common(9)]
for k,_ in K.most_common(4): print('   e.g.',ex[k][0][-110:],ex[k][2],[x[:140] for x in ex[k][1]])
