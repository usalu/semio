"""🔎 For every losing text of change-sets' list with at least N lines missing since a day: which NAMES it defined (functions, types, tests, keys of a case) are found neither in the file on live nor in its area (three folders above it). Names found there were moved, not lost; a file whose names are all there is left out. A name not found may still stand farther away. Reads only. Usage, from the checkout root: python3 -I lost-pieces.py <days back> <least lines missing>"""
import collections,glob,json,os,re,subprocess,sys,time
G=os.path.expanduser('~/.local/share/semio/change-sets-work/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/🗑️generated/losers-still-missing.tsv');V='/Users/Shared/semio-store/v1/blobs/'
days,least=float(sys.argv[1]),int(sys.argv[2]);names=re.compile(r'''\b(?:fn|struct|enum|trait|mod|const|static|type|interface|class|function|let)\s+([A-Za-z_]\w{5,})|\b(?:test|it|describe)\(\s*["'`]([^"'`]{12,})["'`]|"name"\s*:\s*"([^"]{8,})"''')
def blob(s):
    g=glob.glob(V+s[:2]+'/'+s+'*');return open(g[0],encoding='utf8',errors='replace').read() if g else ''
def named(t):return {next(x for x in m if x) for m in names.findall(t)}
rows=[l.rstrip('\n').split('\t') for l in open(G,encoding='utf8')][1:];now=time.time();best={}
for r in rows:
    t=time.mktime(time.strptime('2026.'+r[2] if '.12.' in r[2] else '2027.'+r[2],'%Y.%d.%m. %H:%M'))
    if int(r[0])<least or now-t>days*86400 or '/🎫️tickets/' in r[8]:continue
    best.setdefault((r[8],r[3]),[]).append((t,r))
out=[];want=set()
for (p,a),v in best.items():
    v.sort(key=lambda q:q[0]);t,r=v[-1];live=open(p,encoding='utf8',errors='replace').read() if os.path.isfile(p) else ''
    miss=named(blob(r[9]))-named(live);miss={n for n in miss if n not in live};want|=miss;out.append((t,r,p,a,miss,bool(live),len(v)))
cache={};read=0;began=time.time();left=[]
def area(p):
    """📍 The tracked files three folders above the file, at most 500 of them; never more than 8000 files and 120 seconds in one run."""
    global read
    d='/'.join(p.split('/')[:-4]) or os.path.dirname(p)
    if d.count('/')<4:d=os.path.dirname(p)
    if d not in cache:
        fs=[f for f in subprocess.run(['git','--no-optional-locks','-c','core.quotepath=off','ls-files','--',d],capture_output=True,text=True).stdout.split('\n') if f.endswith(('.rs','.ts','.tsx','.json'))][:500]
        if read+len(fs)>8000 or time.time()-began>120:return None
        read+=len(fs);cache[d]='\n'.join(open(f,encoding='utf8',errors='replace').read() for f in fs if os.path.isfile(f) and os.path.getsize(f)<400000)
    return cache[d]
found=set();rest=[]
for o in sorted(out,key=lambda q:-len(q[4])):
    if not o[4]:rest.append(o);continue
    t=area(o[2])
    if t is None:left.append(o[2]);continue
    rest.append(o[:4]+({n for n in o[4] if n not in t},)+o[5:])
out=rest
print(len(out),'files of people with enough lines;',len(want),'names missing in their file,',read,'files read in their areas;',len(left),'files not looked at')
for t,r,p,a,miss,there,n in sorted(out,key=lambda q:-len(q[4]-found)):
    gone=sorted(miss-found)
    if gone or not there:print('\t'.join([str(len(gone)),r[0]+'/'+r[1],r[2],a+' <- '+r[4],r[5],'there' if there else 'FILE ABSENT',r[9][:8],p,' ; '.join(gone)[:600]]))
