"""📖️ Writes the readAndJoined record of one of my stages: takes the own texts the last look found (output of land-dry.py), reads each secured copy whole and compares it line by line with what the stage and live hold. What is wholly contained is said so by itself; where lines are left out, a reason of mine must stand in the reasons file (tab: part of the path, g1-mNN or *, what is carried, why the rest is left out), otherwise nothing is written and the lines are shown. Usage, from the checkout root: python3 -I record-read-and-joined.py <stage> <land-dry output> <reasons.tsv> [--list]"""
import glob,hashlib,json,os,re,sys,time
st,dry,rea=sys.argv[1:4];S=os.path.expanduser('~/.local/share/semio/');D=S+st+'/';d=json.load(open(D+'stage.json',encoding='utf8'));h=lambda b:hashlib.sha256(b).hexdigest()
if 'live-is-whole' not in d.get('laidBy',''):sys.exit('not mine')
R=[l.rstrip('\n').split('\t') for l in open(rea,encoding='utf8') if l.count('\t')==3];T={}
for l in open(dry,encoding='utf8'):
    m=re.match(r'(?:OWN TEXT, NEVER SENT|NEW ON BOTH SIDES, no landing): (g1-m\d\d) \| ([0-9a-f]{12}) \|',l)
    if m and 'the Mac is silent' not in l:
        p=l.rstrip('\n').split(' | ')[-1]
        if p not in d['bases']:sys.exit('not in the stage: '+p)
        T[(m[1],p,m[2])]=m[2]
def text(mac,s):
    for g in(S+'own-texts-secured/'+mac+'/'+s+'*',S+'set-aside-secured/'+mac+'/'+s+'*','/Users/Shared/semio-store/v1/blobs/'+s[:2]+'/'+s+'*',S+'own-texts-secured/*/'+s+'*'):
        for f in glob.glob(g):
            if re.fullmatch(r'[0-9a-f]{64}',os.path.basename(f)) and h(open(f,'rb').read())==os.path.basename(f):return os.path.basename(f),open(f,'rb').read()
    return None,None
n=lambda b:{re.sub(r'\s+','',x) for x in b.decode('utf8','replace').split('\n') if len(x.strip())>3};rows=[];bad=0
for (m,p,_),s in sorted(T.items(),key=lambda x:x[0][1]):
    w,b=text(m,s)
    if b is None:bad+=1;print('NO SECURED COPY',m,s,p[-90:]);continue
    f=D+'tree/'+p;mine=open(f,'rb').read() if os.path.isfile(f) else b'';live=open(p,'rb').read() if os.path.isfile(p) else b'';own=n(b);left=own-n(mine)
    if not left:rows.append((m,p,w,'every line of it','nothing'));continue
    r=next((x for x in R if x[0] in p and x[1] in(m,'*')),None)
    if r:rows.append((m,p,w,r[2]+f' ({len(own)-len(left)} of {len(own)} lines)',r[3]));continue
    bad+=1;print('REASON MISSING',m,s,f'{len(left)} of {len(own)} lines left out, {len(left-n(live))} of them not on live either |',p[-110:]);[print('     ',x[:170]) for x in sorted(left)[:5]]
if bad:sys.exit(f'{bad} open, nothing written')
if not rows:print('no own text, no record needed');sys.exit()
by='live-is-whole, '+time.strftime('%d %B %Y, %H:%M')
if '--list' in sys.argv:
    b=json.dumps([{'machine':m,'path':p,'sha256':w,'says':'contained' if l=='nothing' else 'left out because '+l} for m,p,w,c,l in rows],ensure_ascii=False,indent=1).encode();open(D+'own-texts.json','wb').write(b);d['readAndJoined']={'by':by,'list':'own-texts.json','listSha256':h(b)}
else:d['readAndJoined']={'by':by,'texts':[{'machine':m,'path':p,'sha256':w,'carried':c,'leftOut':l} for m,p,w,c,l in rows]}
json.dump(d,open(D+'stage.json','w'),ensure_ascii=False,indent=1);print(len(rows),'texts recorded,',sum(l=='nothing' for *_,l in rows),'wholly contained')
