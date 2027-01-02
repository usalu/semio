"""📋️ The list for one yes: missing TEST DATA that lies on several Macs in different texts, each with the text of the person who sent the test on live that reads it. Conditions of the coordinating session, 1 January 2027, 16:2x: data only, no code, manifest or lock; the places that rest left out; a file stays out if a Mac with another text has an own unsent test or program that reads that very file; ten still minutes; nothing that replaces a text on g1-m21, whose person is asked by the user (17:0x); every other text secured and named. Reads the Macs anew. Writes doubled-data-list.tsv (path, Mac whose text goes, sum, place, then every other Mac with its sum) and says what fell out and why. Usage, from the checkout root: python3 -I doubled-data-list.py"""
import collections,glob,hashlib,json,os,re,sys,time
T=os.path.dirname(os.path.abspath(__file__));sys.path.insert(0,T);import ask_mac
S=os.path.expanduser('~/.local/share/semio/');O=S+'own-texts-secured/';REST={'🔌️plugin':'💻️os/🔨️modules/🔌️plugin/','2D board':'🖥️Board2dHost/','snapshot':'🏗️build/📸️snapshot/','pick gate':'pick-gate','Nest':'🔌️plugins/🪺️nest/','Energy':'🔌️plugins/🔋️energy/'};SPARED={'g1-m21'};DATA=('.json','.csv','.graphml','.txt','.svg','.obj','.ifc','.xml')
F=[l.rstrip('\n').split('\t') for l in open(T+'/🗑️generated/whose-data-fits.tsv',encoding='utf8')];out=collections.Counter();W={}
for k,p,w,_ in F:
    r=next((n for n,x in REST.items() if x in p),None)
    if os.path.lexists(p):out['on live by now']+=1
    elif not k.startswith('one person'):out['the sender of the test has none']+=1
    elif r:out['rests: '+r]+=1
    elif not p.endswith(DATA) or '/🧬️schema/' in p and '🧪️tests' not in p or p.endswith(('Cargo.toml','package.json')):out['not test data']+=1
    elif '🧪️' not in p and '🧫️' not in p and 'test' not in p:out['not below a test folder']+=1
    else:W[p]='g1-'+w
G={m:ask_mac.read(m,sorted(W)) for m in ('g1-m01','g1-m07','g1-m10','g1-m14','g1-m15','g1-m16','g1-m18','g1-m21')}
reads=collections.defaultdict(set);known=set();Q=re.compile(r'''["'`]((?:\.\.?/)[^"'`\n]{3,200})["'`]|(?:include(?:_str|_bytes)?!\(\s*)"([^"]+)"''')
for m in G:
    rec=S+'own-texts-record/'+m+'.tsv'
    if not os.path.isfile(rec):print('NO RECORD, its files stay out:',m);continue
    known.add(m)
    for l in open(rec,encoding='utf8'):
        r=l.split('\t')
        if len(r)>4 and r[4].startswith('secured') and r[0].endswith(('.rs','.ts','.tsx','.mjs','.js','.py')) and os.path.isfile(O+m+'/'+r[1]) and '🎫️tickets' not in r[0]:
            for a,b in Q.findall(open(O+m+'/'+r[1],encoding='utf8',errors='replace').read()):reads[m,os.path.normpath(os.path.join(os.path.dirname(r[0]),a or b))].add(r[0])
def near(m,ps):
    """🔭️ The Mac itself, asked now: every source in the file's folder and the two above it, and in test folders beside them, that live lacks or has in another size."""
    ds=set()
    for p in ps:
        d=os.path.dirname(p)
        for _ in range(3):ds.add(d);d=os.path.dirname(d)
    L=ask_mac.listing(m,sorted(ds));more={d+'/'+e[0] for d,es in L.items() for e in es or [] if e[1]=='d'}-ds;L.update(ask_mac.listing(m,sorted(more)) if more else {})
    fs=[d+'/'+e[0] for d,es in L.items() for e in es or [] if e[1]=='f' and e[0].endswith(('.rs','.ts','.tsx','.mjs','.js','.py')) and e[2]<1000000 and (not os.path.isfile(d+'/'+e[0]) or os.path.getsize(d+'/'+e[0])!=e[2])]
    for q,r in (ask_mac.read(m,fs) if fs else {}).items():
        if r:
            for a,b in Q.findall(r['data'].decode(errors='replace')):reads[m,os.path.normpath(os.path.join(os.path.dirname(q),a or b))].add(q)
    return len(fs)
by=collections.defaultdict(list)
for p,w in W.items():
    for m in G:
        if m!=w and m not in SPARED and G[m][p] and G[w][p] and G[m][p]['sha256']!=G[w][p]['sha256']:by[m].append(p)
print('asked the Macs themselves for own sources near the files:',{m:near(m,ps) for m,ps in by.items()})
rows=[];why=[];now=time.time()
for p,w in sorted(W.items()):
    me=G[w][p];others={m:G[m][p] for m in G if m!=w and G[m][p] and me and G[m][p]['sha256']!=me['sha256']}
    if not me:out['gone on the sender\'s Mac']+=1;continue
    if any(now-r['mtimeMs']/1000<600 for r in [me,*others.values()]):out['touched in the last ten minutes']+=1;continue
    if not others:out['only one text by now: goes under the standing yes']+=1;continue
    if set(others)&SPARED:out['would replace a text on '+','.join(sorted(set(others)&SPARED))+': only on that person\'s yes']+=1;continue
    own=[(m,t) for m in others for t in reads[m,p]];blind=[m for m in others if m not in known]
    if own:out['another Mac has an own unsent test that reads it']+=1;why+=[f'{m} {t} reads {p}' for m,t in own];continue
    if blind:out['not known yet, no record of '+','.join(blind)]+=1;continue
    for m,r in [(w,me),*others.items()]:
        d=O+m+'/';os.makedirs(d,exist_ok=True);f=d+r['sha256']
        if not os.path.exists(f):open(f,'wb').write(r['data']);open(f+'.path','w').write(p+'\n')
        assert hashlib.sha256(open(f,'rb').read()).hexdigest()==r['sha256']
    rows.append([p,w,me['sha256'],'/'.join(p.split('/')[:5]),*[f'{m} {r["sha256"]}' for m,r in others.items()]])
open(T+'/doubled-data-list.tsv','w',encoding='utf8').write(''.join('\t'.join(r)+'\n' for r in rows));open(T+'/🗑️generated/doubled-data-own-tests.txt','w',encoding='utf8').write('\n'.join(why)+'\n')
print(time.strftime('%T'),len(F),'doubled;',len(rows),'in the list, every text secured');[print('  ',n,k) for k,n in out.most_common()];print('   whose text goes:',dict(collections.Counter(r[1] for r in rows)),'| texts replaced on:',dict(collections.Counter(x.split(' ')[0] for r in rows for x in r[4:])))
