"""⚖️ Of each Mac's own code texts that stand over another text on live: how many lines they hold that stand nowhere in live's file, blanks aside. None: live has it all. Counts only, judges nothing: a line may be an older form of one on live. Reads the secured copies and live. Usage, from the checkout root: python3 -I what-it-holds-beyond-live.py <folder of the counts>"""
import collections,glob,os,re,sys
S=os.path.expanduser('~/.local/share/semio/own-texts-secured/');q=lambda x:re.sub(r'\s+','',x);V={};I={}
for f in glob.glob(S+'g1-m*/*'):
    if not f.endswith('.path'):I.setdefault((f.split('/')[-2],os.path.basename(f)[:64]),f)
def read(f):return open(f,encoding='utf8',errors='replace').read()
T=collections.Counter()
for t in sorted(glob.glob(sys.argv[1]+'/g1-m??.own')):
    m=os.path.basename(t)[:-4];K=collections.Counter();O=[]
    for l in open(t,encoding='utf8'):
        c=l.rstrip('\n').split('\t')
        if c[0]!='OWN WORK' or c[1]!='code':continue
        p=c[3]
        if p not in V:V[p]=q(read(p)) if os.path.isfile(p) and os.path.getsize(p)<4<<20 else None
        if V[p] is None:K['not measured']+=1;continue
        x=[y for y in (q(z) for z in read(I[m,c[4]]).split('\n')) if len(y)>3];n=sum(y not in V[p] for y in x);k='lock or generated' if p.endswith(('.lock','build-owners.json','taxonomy.json')) else 'nothing beyond live' if n==0 else '1 to 5 lines' if n<6 else '6 to 30' if n<31 else 'more than 30';K[k]+=1;O.append(f'{n}\t{len(x)}\t{c[2]}\t{c[4]}\t{p}\n')
    T+=K;open(sys.argv[1]+'/'+m+'.beyond','w',encoding='utf8').write(''.join(sorted(O,key=lambda z:-int(z.split('\t')[0]))));print(m,'|',' | '.join(f'{k} {K[k]}' for k in('nothing beyond live','1 to 5 lines','6 to 30','more than 30','lock or generated','not measured')),flush=True)
print('all |',' | '.join(f'{k} {T[k]}' for k in('nothing beyond live','1 to 5 lines','6 to 30','more than 30','lock or generated','not measured')))
