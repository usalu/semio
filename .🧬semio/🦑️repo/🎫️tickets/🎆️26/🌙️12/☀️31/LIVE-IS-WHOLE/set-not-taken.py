"""📮️ For everything one Mac sent in the last minutes: is it on live, and if not, whose text is there, since when, and how many lines each has that the other lacks. Lines are compared without their indentation. Reads the store only, asks no Mac. Usage, from the checkout root: python3 -I set-not-taken.py <g1-mNN> <minutes> [lines to show]"""
import glob,hashlib,json,os,sys,time
W='/Users/Shared/semio-store/v1/';mac=sys.argv[1];since=time.time()-60*float(sys.argv[2]);show=int((sys.argv[3:] or ['0'])[0]);last={};who={}
def blob(h):
    x=W+'blobs/'+h[:2]+'/'+h;return open(x,'rb').read() if os.path.exists(x) else None
for f in glob.glob(W+'origins/*/segments/*.jsonl'):
    if time.time()-os.path.getmtime(f)>86400:continue
    o=f.split('/')[-3]
    for l in open(f,encoding='utf8',errors='replace'):
        try:r=json.loads(l)
        except ValueError:continue
        t=int(r['hlc'].split('-')[0])/1000;h=r.get('sha256') or ''
        if h and (r['path'],h) not in who or h and t<who[r['path'],h][0]:who[r['path'],h]=(t,o)
        if o==mac and t>since and h and t>last.get(r['path'],(0,))[0]:last[r['path']]=(t,h)
clock=lambda t:time.strftime('%T',time.localtime(t));n=0
for p,(t,h) in sorted(last.items(),key=lambda q:q[1]):
    L=open(p,'rb').read() if os.path.isfile(p) else None;k=hashlib.sha256(L).hexdigest() if L is not None else ''
    if k==h:n+=1;continue
    s=who.get((p,k));a,b=blob(h),L
    if a is None or b is None:print(clock(t),p[-90:],'| live:','ABSENT' if b is None else k[:8]);continue
    A,B=({x.strip() for x in y.decode(errors='replace').split('\n') if x.strip()} for y in(a,b));m=[x.strip() for x in a.decode(errors='replace').split('\n') if x.strip() in A-B]
    print(clock(t),p[-90:],'| live is',s[1]+' '+clock(s[0]) if s else 'of an older day','|',len(m),'lines of theirs not on live,',len(B-A),'of live they lack')
    for x in m[:show]:print('       ',x[:210])
print(n,'on live as sent,',len(last)-n,'not')
young=[t for t,_ in last.values() if time.time()-t<900]
if young:print('CAREFUL:',len(young),'of them were sent less than 15 minutes ago and may still come; say nothing about them yet')
