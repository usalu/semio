import sqlite3,pickle,sys,os,hashlib,datetime
R='/Users/ueli/Documents/semio/'
db=sqlite3.connect('file:/private/tmp/claude-501/s/608184944292/scratchpad/stale-sentinel/idx.sqlite?mode=ro',uri=True)
bad=pickle.load(open(sys.argv[1],'rb'))
V='/Volumes/semio-store/v1/blobs/'
def t(m):return datetime.datetime.fromtimestamp(m/1000).strftime('%H:%M:%S')
def sha(f):
    try:return hashlib.sha256(open(f,'rb').read()).hexdigest()
    except Exception:return None
out=[]
for hlc,p,s,base,cur,prev in bad:
    allr=db.execute("select hlc,ms,seq,org,op,sha,base from ev where path=? order by ms,seq",(p,)).fetchall()
    shas={r[5] for r in prev if r[4]=='put'}
    # ancestry of cur peer version
    fp={}
    for r in allr:
        if r[4]=='put':fp.setdefault(r[5],r)
    anc=set();x=cur[5]
    while x and x in fp and x not in anc:
        anc.add(x);x=fp[x][6]
    after=[r for r in allr if (r[1],r[2])>(int(hlc.split('-')[0]),int(hlc.split('-')[1]))]
    ls=sha(R+p)
    out.append(dict(path=p,m03=s,base=base,peer=cur,m03_in_peer_anc=s in anc,base_in_peer_anc=base in anc,m03_seen_before=s in shas,after=after,local=ls,mt=os.path.getmtime(R+p) if os.path.exists(R+p) else None,hlc=hlc,allr=allr))
pickle.dump(out,open(sys.argv[2],'wb'))
for o in out:
    last=o['allr'][-1]
    print(o['path'][-70:], 'm03',o['m03'][:8],'base',(o['base'] or '-')[:8],'peer',o['peer'][5][:8],t(o['peer'][1]),'| m03inAnc',o['m03_in_peer_anc'],'baseInAnc',o['base_in_peer_anc'],'seen',o['m03_seen_before'],'| after',[(a[3][-3:],t(a[1]),a[5][:8] if a[5] else None,(a[6] or '-')[:8]) for a in o['after']][:4],'| local',(o['local'] or 'NONE')[:8])
