"""📮️ After a landing: does the hub's journal hold every file of the stage with exactly the landed bytes? A lost file event is made up for by writing the same bytes once more. Usage: python3 -I published.py <stage> [--minutes=7]; ends with 0 when all are out, 3 with the names otherwise."""
import hashlib,json,os,sys,time
S=os.path.expanduser('~/.local/share/semio/')+sys.argv[1];O='/Users/Shared/semio-store/v1/origins/g1-server/segments';limit=60*float(next((a[10:] for a in sys.argv if a.startswith('--minutes=')),7))
sha=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest()
want={os.path.relpath(os.path.join(r,f),S+'/tree'):sha(os.path.join(r,f)) for r,_,fs in os.walk(S+'/tree') for f in fs}
other=[p for p,s in want.items() if not os.path.isfile(p) or sha(p)!=s];left={p:s for p,s in want.items() if p not in other};start=time.time();again=False
while left:
    files=sorted((os.path.join(r,f) for r,_,fs in os.walk(O) for f in fs if not f.endswith('.tmp')),key=os.path.getmtime)[-3:]
    for q in files:
        with open(q,'rb') as g:
            g.seek(max(0,os.path.getsize(q)-60_000_000))
            for line in g:
                for p in [p for p in left if left[p].encode() in line and json.dumps(p,ensure_ascii=False).encode() in line]:del left[p]
    if not left or time.time()-start>limit:break
    if time.time()-start>90 and not again:
        again=True;h='.cache/f/hints/';W=list(left);[(open(h+'.main-again-%02d'%i,'w').write('\n'.join(W[i*2500:(i+1)*2500])),os.replace(h+'.main-again-%02d'%i,h+'main-again-%02d.hint'%i)) for i in range((len(W)+2499)//2500)];print(time.strftime('%T'),'written once more:',len(left),flush=True)
        for p in left:
            t=p+'.tmp-main';open(t,'wb').write(open(p,'rb').read());os.chmod(t,os.stat(p).st_mode&0o777);os.replace(t,p)
    time.sleep(8)
print(time.strftime('%T'),sys.argv[1],'published',len(want)-len(left)-len(other),'of',len(want),'; changed on live since:',len(other),'; not out:',list(left)[:6]);sys.exit(3 if left else 0)
