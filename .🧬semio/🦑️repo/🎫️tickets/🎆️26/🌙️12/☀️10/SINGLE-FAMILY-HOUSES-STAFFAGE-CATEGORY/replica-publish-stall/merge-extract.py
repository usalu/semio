import re,glob,os,sys,hashlib,subprocess
R='/Users/ueli/Documents/semio/';V='/Volumes/semio-store/v1/blobs/'
OUT=sys.argv[1]
rep=open(R+'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY/reports/stale-revert-reconciliation.md').read().split('## Group 3')[1]
def blob(h):
    g=glob.glob(V+h[:2]+'/'+h+'*')
    return open(g[0],'rb').read() if g else None
n=0
for line in rep.splitlines():
    m=re.match(r'\| `(.+?)` \| (.+?) \| (not applied.+?) \| `M` `(\w+)` \(base `(\w+)`.*?`P` `(\w+)`.*?local `(\w+)`',line)
    if not m:continue
    p,v,a,M,B,P,L=m.groups();n+=1
    d=f'{OUT}/{n:02d}';os.makedirs(d,exist_ok=True)
    open(d+'/path','w').write(p)
    cur=open(R+p,'rb').read();h=hashlib.sha256(cur).hexdigest()
    open(d+'/cur_sha','w').write(h)
    open(d+'/cur','wb').write(cur)
    for k,x in(('M',M),('B',B),('P',P),('L',L)):
        b=blob(x)
        print(n,k,x,'ok' if b is not None else 'MISSING',len(b) if b else 0, 'curmatch' if b==cur else '')
        if b is not None:open(d+'/'+k,'wb').write(b)
    print(n,p[-70:],'cur',h[:8])
