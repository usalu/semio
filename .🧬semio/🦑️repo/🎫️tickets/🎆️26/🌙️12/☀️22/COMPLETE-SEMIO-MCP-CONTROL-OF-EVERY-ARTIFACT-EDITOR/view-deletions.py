"""🕳️ Merged files of the view that lack names their newest publication (before the last dry run) has: python3 view-deletions.py. A merge takes what our older text lacks for a deletion; read the hits, a file where the author is right goes into live-tree/landing-theirs.tsv."""
import glob,os,pickle,re,subprocess,collections
os.chdir('/Users/ueli/Documents/semio'); T=glob.glob(os.getcwd()+'/.🧬semio/🦑️repo/🎫️tickets/*26/*12/*22/COMPLETE-SEMIO-MCP*')[0]; G=T+'/🗑️generated/live-tree'; V='.cache/live-tree/view/'
E=pickle.load(open(G+'/journal.pickle','rb'))['entries']; ms=lambda h:int(h.split('-')[0])/1000; blob=lambda d:f'/Volumes/semio-store/v1/blobs/{d[:2]}/{d}'; origin=lambda h:h.split('-',2)[2]
tab={l.rstrip('\n').split('\t')[2]:l.split('\t')[0] for l in open(T+'/live-tree/rehearsal.tsv',encoding='utf8')}
tok=re.compile(r'"([a-z][A-Za-z0-9.-]{3,})"|\b([A-Za-z_]\w{4,})'); clean=lambda t:re.sub(r'//[^\n]*','',t); names=lambda t:{a or b for a,b in tok.findall(clean(t))}
n=0
for p,k in sorted(tab.items()):
    if not k.startswith(('merged','by hand')) or not p.endswith(('.rs','.toml','.json','.ts','.tsx')) or p.endswith('Cargo.lock') or p not in E: continue
    c=[x for x in E[p] if ms(x[0])<os.path.getmtime(G+'/index.log')]
    if not c or max(E[p])!=max(c): continue
    h=max(c)
    if h[1]!='put' or not os.path.isfile(blob(h[2])): continue
    t=open(blob(h[2]),encoding='utf8',errors='replace').read(); v=open(V+p,encoding='utf8',errors='replace').read(); lost=names(t)-names(v)
    if lost: n+=1; print(k[:12],len(lost),p.split('plugins/')[-1][:46]+'…'+p[-62:],sorted(lost)[:9])
print(n,'files whose newest publication has names the view lacks')
