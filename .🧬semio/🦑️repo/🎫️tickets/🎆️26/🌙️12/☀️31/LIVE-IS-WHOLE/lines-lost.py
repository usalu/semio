"""🧵️ For one file: every sending of the last hours, and for each the lines it added to the text it was built on that live does not have now, marked when a text sent later took them out on the same base line of work. Reads the store and live only, asks no Mac. Usage, from the checkout root: python3 -I lines-lost.py <file> [hours, 12] [lines to show, 40]"""
import glob,hashlib,json,os,sys,time
W='/Users/Shared/semio-store/v1/';p=sys.argv[1];H=float((sys.argv[2:] or ['12'])[0]);most=int((sys.argv[3:] or ['40'])[0]);S=[]
def text(h):
    f=W+'blobs/'+h[:2]+'/'+h;return open(f,encoding='utf8',errors='replace').read() if h and os.path.exists(f) else None
for f in glob.glob(W+'origins/*/segments/*.jsonl'):
    if time.time()-os.path.getmtime(f)>H*3600:continue
    for l in open(f,encoding='utf8',errors='replace'):
        if p.split('/')[-2] in l:
            r=json.loads(l);t=int(r['hlc'].split('-')[0])/1000
            if r['path']==p and r.get('sha256') and time.time()-t<H*3600:S.append((t,f.split('/')[-3],r['sha256'],r.get('base') or ''))
S.sort();L=open(p,encoding='utf8').read();h=hashlib.sha256(L.encode()).hexdigest();have={x.strip() for x in L.split('\n')};lines=lambda t:[x.strip() for x in t.split('\n') if x.strip()]
for t,o,s,b in S:
    a,c=text(s),text(b);known=set(lines(c)) if c is not None else None
    if a is None:print(time.strftime('%T',time.localtime(t)),o,s[:8],'text not in the store');continue
    new=[x for x in lines(a) if known is not None and x not in known];gone=[x for x in new if x not in have]
    print(time.strftime('%T',time.localtime(t)),o,s[:8],'base',b[:8] or 'NONE','IS LIVE' if s==h else '',f'| {len(new)} new lines, {len(gone)} of them not on live' if known is not None else '| base not known')
    if s!=h:
        for x in gone[:most]:print('      ',x[:260])
