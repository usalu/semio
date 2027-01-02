"""🔎️ For one file and one Mac: what that person changed in their last sending against the text it was built on, and for each of these lines that live lacks the nearest line live has. For reading before anybody is told of a loss. Reads the store and live only. Usage, from the checkout root: python3 -I what-live-does-instead.py <g1-mNN> <file, or its end> [sum, if not the last sending]"""
import difflib,glob,hashlib,json,os,sys,time
B='/Users/Shared/semio-store/v1/';mac,end=sys.argv[1:3];S=[];want=(sys.argv[3:] or [''])[0];blob=lambda h:open(B+'blobs/'+h[:2]+'/'+h,encoding='utf8',errors='replace').read().split('\n')
for f in glob.glob(B+'origins/*/segments/*.jsonl'):
    if time.time()-os.path.getmtime(f)>172800:continue
    for l in open(f,encoding='utf8',errors='replace'):
        if end.split('/')[-1] in l:
            r=json.loads(l)
            if r['path'].endswith(end) and r.get('sha256'):S.append((int(r['hlc'].split('-')[0])/1000,f.split('/')[-3],r['sha256'],r.get('base') or '',r['path']))
S.sort();P={x[4] for x in S if x[1]==mac}
if len(P)!=1:sys.exit(f'{len(P)} files of {mac} end like that: '+str(sorted(P))[:400])
p=P.pop();S=[x for x in S if x[4]==p];L=open(p,encoding='utf8').read() if os.path.isfile(p) else '';h=hashlib.sha256(L.encode()).hexdigest();L=L.split('\n');t,_,s,b,_=[x for x in S if x[1]==mac and x[2].startswith(want)][-1]
for x in S[-6:]:print(time.strftime('%d. %T',time.localtime(x[0])),x[1],x[2][:8],'base',x[3][:8] or 'NONE','IS LIVE' if x[2]==h else '')
a=blob(s);have={x.strip() for x in L};near=[y.strip() for y in L if len(y.strip())>11]
new=[x.strip() for x in a if x.strip() and (not b or x not in set(blob(b)))]
if b:print('--- their change:');print('\n'.join(x[:330] for x in list(difflib.unified_diff(blob(b),a,lineterm='',n=0))[2:50]))
print('--- of it not on live, and the nearest line there:')
for x in new:
    if x in have:continue
    c=difflib.get_close_matches(x,near,1,.68);print('  -',x[:330]);print('  ~',c[0][:330] if c else '(nothing like it)')
