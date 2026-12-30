"""📕️ Settles the held files of the norm package after norm-foreign.py: live has nothing of its own → m08's text whole; else the join when it takes no line from m08; else m08's text, and the file goes on the reading list `read.json` with what of live is not in it. Usage: norm-settle.py [write]"""
import collections,hashlib,json,os,re,shutil,sys,time
U=os.path.expanduser('~/.local/share/semio/unsealed-2026-12-29/');R='/Users/ueli/Documents/semio/';S=os.path.expanduser('~/.local/share/semio/m08-bring-norm-stage/');M=json.load(open(S+'stage.json'));C=[e for e in json.load(open(U+'bring-m08/c.json')) if '📕️norm' in e['path'] and e['live']];O=set(json.load(open(U+'bring-m08/norm-foreign.json')));sha=lambda f:hashlib.sha256(open(f,'rb').read()).hexdigest() if os.path.isfile(f) else None;z=lambda l:re.sub(r'\s+','',re.sub(r'(\d+)\.0\b',r'\1',l)).rstrip(',');c=collections.Counter();read=[]
for e in C:
    p=e['path'];d=S+'tree/'+p;l=sha(R+p)
    if e['reason'].startswith(('only an older','git already')): c['older text of m08: left out, live stays']+=1;M['bases'].pop(p,None);'write' in sys.argv and os.path.isfile(d) and os.unlink(d);continue
    if l!=e['live'] or sha(e['text'])!=e['sha256']: c['moved or damaged: left out']+=1;M['bases'].pop(p,None);'write' in sys.argv and os.path.isfile(d) and os.unlink(d);continue
    t=collections.Counter(z(x) for x in open(e['text'],errors='replace'));take=True
    if p in O:
        if os.path.isfile(d) and p in M['bases']:
            j=collections.Counter(z(x) for x in open(d,errors='replace'))
            if not (t-j): c['joined: both parts whole']+=1;take=False
        if take: read.append({'path':p,'live':l,'m08':e['sha256'],'text':e['text'],'reason':e['reason'],'made':bool(re.search(r'🛂️\.descriptor|🧩️component/🔣️|\.proto$|\.graphql$|\.spr\.semio$|\.sql$',p))})
    if take:
        c["m08's text whole"+(', to be read' if p in O else '')]+=1
        if 'write' in sys.argv: os.makedirs(os.path.dirname(d),exist_ok=True);shutil.copyfile(e['text'],d)
        M['bases'][p]=l
print(time.strftime('%T'),dict(c),'| package',len(M['bases']),'| to be read',len(read),'of them made by a tool',sum(r['made'] for r in read));print(collections.Counter(os.path.splitext(r['path'])[1] for r in read if not r['made']).most_common(8))
if 'write' in sys.argv:
    json.dump(M,open(S+'stage.json','w'),ensure_ascii=False,indent=1);json.dump(read,open(S+'read.json','w'),ensure_ascii=False,indent=0);h=json.load(open(S+'held.json'));json.dump(h['locks'],open(S+'locks.json','w'),ensure_ascii=False);print('files in tree',sum(len(f) for _,_,f in os.walk(S+'tree')),'without text',sum(not os.path.isfile(S+'tree/'+p) for p in M['bases']))
