"""🧺️ Sieves the unsent texts of the switched-off Macs by the coordinating session's four steps of 2 January 2027, before anybody reads: 1 equal to a text its path once had (journals of all Macs, git); 2 every line that live lacks stood once in this path's history; 3 three-way join in a copy over the nearest text of that history: no effect, effect, clash; 4 new files: the same content on live under another path, or a path that once stood and was deleted; a copy in a ticket folder does not count as moved. Base means NEAREST KNOWN TEXT, the true base is not recorded. Reads only, one path at a time. Usage, from the checkout root: python3 -I sieve-own-work.py <folder of before-its-sync-goes-on.py> <out folder> <stop at HH:MM> [mac…]; it goes on where it stopped."""
import collections,glob,hashlib,json,os,random,re,subprocess,sys,tempfile,time
B,OUT,stop=sys.argv[1:4];only=set(sys.argv[4:]);end=time.mktime(time.strptime(time.strftime('%Y-%m-%d ')+stop,'%Y-%m-%d %H:%M'));os.makedirs(OUT,exist_ok=True);W='/Users/Shared/semio-store/v1/';S=os.path.expanduser('~/.local/share/semio/own-texts-secured/');q=lambda x:re.sub(r'\s+','',x)
D=os.path.dirname(os.path.abspath(__file__));gone={x.strip() for x in open(D+'/deleted-on-30-december.txt',encoding='utf8') if x.strip()};R=collections.defaultdict(list);NEW=[]
for t in sorted(glob.glob(B+'/g1-m??.tsv')):
    m=os.path.basename(t)[:-4]
    if only and m not in only:continue
    for l in open(t,encoding='utf8'):
        c=l.rstrip('\n').split('\t')
        if c[1]!='code' or c[4]=='-':continue
        if c[0] in('OVER ANOTHER TEXT','over its own last sending'):R[c[3]].append((m,c[2],c[4]))
        elif c[0] in('new, may simply go','deleted on live'):NEW.append((m,c[2],c[4],c[3]))
I={}
for f in glob.glob(S+'g1-m*/*'):
    if not f.endswith('.path'):I[f.split('/')[-2],os.path.basename(f)[:64]]=f
want=set(R)|{x[3] for x in NEW};J=collections.defaultdict(dict);last={}
for f in glob.glob(W+'origins/*/segments/*.jsonl'):
    for l in open(f,encoding='utf8',errors='replace'):
        try:r=json.loads(l)
        except ValueError:continue
        p=r.get('path');t=r.get('hlc','')
        if p and (p not in last or t>last[p][0]):last[p]=(t,r.get('sha256'),r.get('operation'))
        if p in want and r.get('sha256'):J[p][r['sha256']]=t
G=collections.defaultdict(set);g=subprocess.Popen(['git','-c','core.quotepath=off','log','--no-renames','--raw','--no-abbrev','--format=','HEAD'],stdout=subprocess.PIPE,text=True,encoding='utf8',errors='replace')
for l in g.stdout:
    if l[:1]==':':
        h,p=l.rstrip('\n').split('\t',1)
        if p in want:
            b=h.split(' ')
            for x in b[2:4]:
                if x!='0'*40:G[p].add(x)
cat=subprocess.Popen(['git','cat-file','--batch'],stdin=subprocess.PIPE,stdout=subprocess.PIPE)
def old(x):
    cat.stdin.write((x+'\n').encode());cat.stdin.flush();h=cat.stdout.readline().split()
    if len(h)<3:return None
    d=cat.stdout.read(int(h[2]));cat.stdout.read(1);return d
gid=lambda d:hashlib.sha1(b'blob %d\0'%len(d)+d).hexdigest();done=set();F=OUT+'/sieved.tsv'
if os.path.isfile(F):done={tuple(l.split('\t')[1:3])+(l.rstrip('\n').split('\t')[6],) for l in open(F,encoding='utf8')}
o=open(F,'a',encoding='utf8');smp=open(OUT+'/older-forms.jsonl','a',encoding='utf8')
def put(k,m,w,n,x,s,p):o.write('\t'.join((k,m,w,str(n),str(x),s,p))+'\n')
for p,V in sorted(R.items()):
    if time.time()>end:print('STOPPED at',stop,flush=True);break
    V=[v for v in V if (v[0],v[1],p) not in done]
    if not V or not os.path.isfile(p):continue
    if p.endswith(('.lock','build-owners.json','taxonomy.json')):
        for m,w,s in V:put('0 lock or generated',m,w,0,0,s,p)
        continue
    live=open(p,encoding='utf8',errors='replace').read();lq=q(live);H=[]
    for s in J[p]:
        f=glob.glob(W+'blobs/'+s[:2]+'/'+s+'*')
        if f and os.path.getsize(f[0])<2<<20:H.append(open(f[0],'rb').read())
    for x in G[p]:
        d=old(x)
        if d is not None and len(d)<2<<20:H.append(d)
    ids={hashlib.sha256(d).hexdigest() for d in H};H=list({hashlib.sha256(d).digest():d.decode('utf8','replace') for d in H}.values());hq=[q(h) for h in H]
    for m,w,s in V:
        if s in ids or s in J[p]:put('1 once stood there',m,w,0,0,s,p);continue
        own=open(I[m,s],encoding='utf8',errors='replace').read();miss=[y for y in own.split('\n') if len(q(y))>3 and q(y) not in lq];fresh=[y for y in miss if not any(q(y) in h for h in hq)]
        if not miss:put('2 nothing beyond live',m,w,0,0,s,p);continue
        if not fresh:put('2 older form',m,w,0,len(miss),s,p);smp.write(json.dumps([m,w,p,s,miss[:6]],ensure_ascii=False)+'\n');continue
        if not H:put('3 no known text before',m,w,len(fresh),len(miss),s,p);continue
        a=set(map(q,own.split('\n')));base=min(H,key=lambda h:len(a^set(map(q,h.split('\n')))))
        with tempfile.TemporaryDirectory() as t:
            for n,x in(('live',live),('base',base),('own',own)):open(t+'/'+n,'w',encoding='utf8',newline='').write(x)
            r=subprocess.run(['git','merge-file','-p',t+'/live',t+'/base',t+'/own'],capture_output=True)
        put('3 joins, no effect' if r.returncode==0 and r.stdout.decode('utf8','replace')==live else '3 JOINS WITH EFFECT' if r.returncode==0 else '3 CLASHES',m,w,len(fresh),len(miss),s,p)
    o.flush()
else:
    IX=collections.defaultdict(list)
    for l in subprocess.run(['git','-c','core.quotepath=off','ls-files','-s'],capture_output=True,text=True).stdout.split('\n'):
        if '\t' in l and '/🎫️tickets/' not in l:h,p=l.split('\t',1);IX[h.split()[1]].append(p)
    LS=collections.defaultdict(list)
    for p,(t,s,k) in last.items():
        if s and k!='delete' and '/🎫️tickets/' not in p:LS[s].append(p)
    for m,w,s,p in NEW:
        if (m,w,p) in done:continue
        if os.path.isfile(p):k='4 stands on live by now'
        elif p in gone or G[p] or p in last:k='4 stood once, deleted on live'
        else:
            e=[x for x in LS[s] if os.path.isfile(x)]
            if not e and (m,s) in I:e=[x for x in IX[gid(open(I[m,s],'rb').read())] if os.path.isfile(x)]
            k='4 moved, the same content on live' if e else '4 NEW'
        put(k,m,w,0,0,s,p)
    print('DONE',flush=True)
o.close();smp.close()
