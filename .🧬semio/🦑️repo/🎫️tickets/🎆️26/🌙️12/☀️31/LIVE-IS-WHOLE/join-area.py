"""🪡️ Joins what one Mac wrote in an area with live: takes the JSON of area-of-a-mac.py, finds for every file live has the sent version nearest to the Mac's text, and where that is not live's present one merges the three in a working folder (diff3 by git merge-file on copies, never in the repository). Writes the joined set, and names every file whose halves touch the same lines; those stay out. Usage, from the checkout root: python3 -I join-area.py <in.json> <out.json> <working folder>"""
import glob,hashlib,json,os,subprocess,sys
I,O,T=sys.argv[1:];W='/Users/Shared/semio-store/v1/';os.makedirs(T,exist_ok=True);S=json.load(open(I,encoding='utf8'));P={p for p in S if os.path.isfile(p)};J={p:[] for p in P};keys={p.split('/')[-2] for p in P}
for f in glob.glob(W+'origins/*/segments/*.jsonl'):
    for l in open(f,encoding='utf8',errors='replace'):
        if any(k in l for k in keys):
            r=json.loads(l)
            if r['path'] in P and r.get('sha256'):J[r['path']].append((int(r['hlc'].split('-')[0]),f.split('/')[-3],r['sha256']))
b=lambda s:W+'blobs/'+s[:2]+'/'+s;h=lambda f:hashlib.sha256(open(f,'rb').read()).hexdigest();L=lambda f:[x.rstrip() for x in open(f,encoding='utf8',errors='replace').read().split('\n')];out={};left=0
for i,(p,f) in enumerate(S.items()):
    if p not in P:out[p]=f;continue
    own=set(L(f));now=h(p);V=[(len(set(L(b(s)))^own),-t,m,s) for t,m,s in J[p] if os.path.isfile(b(s))]
    if not V:left+=1;print('NO SENT VERSION',p[-100:]);continue
    _,_,m,s=min(V)
    if s==now:out[p]=f;print('on live     ',f'+{len(own-set(L(p)))} -{len(set(L(p))-own)}',p[-90:]);continue
    g=os.path.join(T,str(i));r=subprocess.run(['git','merge-file','-p','--diff3',f,b(s),p],capture_output=True);open(g,'wb').write(r.stdout)
    if r.returncode:left+=1;print('SAME LINES  ',r.returncode,'places, base',m,s[:8],p[-90:],'|',g);continue
    out[p]=g;j=set(L(g));print('joined      ',f'over live +{len(j-set(L(p)))} -{len(set(L(p))-j)}, base',m,s[:8],p[-90:])
json.dump(out,open(O,'w',encoding='utf8'),ensure_ascii=False);print(len(out),'in the set,',left,'left to read')
