import re,sys,os,subprocess
G,root=sys.argv[1],sys.argv[2]
t=open(G+'/apply-b.sh').read()
for e in re.search(r'PATCHES_B="\n(.*?)\n"',t,re.S)[1].split():
    k,n=e.rstrip('?').split(':')
    d={'3d':G,'2d':G+'/../generation2d-next','flow':G+'/../flow-extensions-next'}[k]
    p=f'{d}/{n}.patch'
    if not os.path.exists(p): continue
    text=open(p,'rb').read().decode('utf8','surrogateescape')
    lines=text.split('\n'); files=[]; i=0; cur=None; keep=False
    out=[]
    while i<len(lines):
        l=lines[i]
        if l.startswith('--- ') and i+1<len(lines) and lines[i+1].startswith('+++ '):
            keep='📐️brep/⚙️engine/' in l+lines[i+1]
            if keep: out+= [l,lines[i+1]]
            i+=2; continue
        if l.startswith('@@'):
            m=re.match(r'@@ -\d+(?:,(\d+))? \+\d+(?:,(\d+))? @@',l)
            a=int(m[1] if m[1] is not None else 1); b=int(m[2] if m[2] is not None else 1)
            h=[l]; i+=1
            while i<len(lines) and (a>0 or b>0 or lines[i].startswith('\\')):
                x=lines[i]; h.append(x); i+=1
                c=x[:1]
                if c=='-': a-=1
                elif c=='+': b-=1
                elif c=='\\': pass
                else: a-=1; b-=1
            if keep: out+=h
            continue
        i+=1
    if out:
        data=('\n'.join(out)+'\n').encode('utf8','surrogateescape')
        r=subprocess.run(['patch','-p1','-f','-E','-F0','--dry-run','-d',root],input=data,capture_output=True)
        print(n,r.returncode,r.stdout.decode('utf8','replace'))
