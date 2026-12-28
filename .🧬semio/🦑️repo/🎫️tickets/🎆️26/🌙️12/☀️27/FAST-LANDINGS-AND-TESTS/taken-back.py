"""↩️ Names what a waiting stage would take back of recent landings: words its text removes from its base although a landing of the last days had added them. A stage may carry the right base and still an old text; then every comparison with live is green.
Usage: python3 -I taken-back.py [--days=4] <stage>...   Exit 0: no question, 1: at least one, 2: a stage that cannot be read, or a file it could not look at.
The base comes from `base/<sha256>`, else from a stage named before it (landing order), else from live, always only with the right checksum.
A hit is a question, not a verdict: the stage may mean it. It knows only landings that left a folder `<name>-rollback-<date>` beside the stages, and it leaves out generated catalogues (🗜️runtime/🔣️.json)."""
import difflib,glob,hashlib,json,os,re,sys,time
S=os.environ.get('TAKEN_BACK_STAGES') or os.path.expanduser('~/.local/share/semio/')
R=os.environ.get('TAKEN_BACK_LIVE') or '/Users/ueli/Documents/semio/'
GENERATED=('🗜️runtime/🔣️.json',)
words=lambda s:re.findall(r'\w+|[^\w\s]',s)
def rd(f):
    with open(f,encoding='utf8',errors='replace') as h:return h.read()
def base_of(F,p,h,below):
    for f in (F+'base/'+h,*(S+'/'+b+'/tree/'+p for b in reversed(below)),R+'/'+p):
        if os.path.exists(f):
            with open(f,'rb') as o:
                if hashlib.sha256(o.read()).hexdigest()==h:return rd(f)
def removed(a,b):
    out,x,y=[],a.split('\n'),b.split('\n')
    for tag,i1,i2,j1,j2 in difflib.SequenceMatcher(None,x,y,autojunk=False).get_opcodes():
        if tag in('insert','equal'):continue
        p,q=words('\n'.join(x[i1:i2])),words('\n'.join(y[j1:j2]))
        for g,k1,k2,_,_ in difflib.SequenceMatcher(None,p,q,autojunk=False).get_opcodes():
            if g in('delete','replace') and any(re.match(r'\w{3,}',w) for w in p[k1:k2]):out.append(''.join(p[k1:k2]))
    return out
def ask(name,days,below):
    F=os.path.join(S,name)+'/';d=json.loads(rd(F+'stage.json'));deletes=set(d.get('deletes') or []);n=skipped=lost=0
    back=sorted((r for r in glob.glob(glob.escape(S)+'/*-rollback-*') if time.time()-os.path.getmtime(r)<days*86400),key=os.path.getmtime,reverse=True)
    for p,h in d['bases'].items():
        if h is None or p in deletes or not os.path.exists(F+'tree/'+p):continue
        if p.endswith(GENERATED):skipped+=1;continue
        base,tree=base_of(F,p,h,below),rd(F+'tree/'+p)
        if base is None:lost+=1;print(name,'|',p[-90:],'| BASE NOT FOUND: not looked at, live has moved on');continue
        gone=removed(base,tree);seen=set()
        for r in back if gone else []:
            if not os.path.exists(r+'/'+p):continue
            old=rd(r+'/'+p)
            if old==base or old in seen:continue
            seen.add(old);hit=[g for g in gone if any(g in f or f in g for f in removed(base,old))]
            if hit:n+=1;print(name,'|',p[-90:],'| landed with',os.path.basename(r).split('-rollback')[0],'or after |',' ; '.join(g[:90] for g in hit[:4]))
    print(name,'| files',len(d['bases']),'| questions',n,'| generated left out',skipped,'| landings looked at',len(back),'| not looked at',lost);return n,lost
if __name__=='__main__':
    days=next((float(a[7:]) for a in sys.argv[1:] if a.startswith('--days=')),4);bad=lost=0;below=[]
    for name in (a for a in sys.argv[1:] if not a.startswith('--')):
        try:
            n,l=ask(name,days,below);bad+=n;lost+=l;below.append(name)
        except (OSError,ValueError,KeyError) as e:print(name,'CANNOT READ',e);sys.exit(2)
    sys.exit(2 if lost else 1 if bad else 0)
