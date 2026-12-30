import os,re,shutil,subprocess,sys
root,out=sys.argv[1],sys.argv[2]; patches=sys.argv[3:]
shutil.rmtree(out,ignore_errors=True); os.makedirs(out)
seen={}
for p in patches:
    names=set()
    for l in open(p,'rb').read().decode('utf8','replace').splitlines():
        m=re.match(r'^(?:---|\+\+\+) (?:[ab]/)?(.+?)(?:\t.*)?$',l)
        if m and m.group(1)!='/dev/null': names.add(m.group(1).strip('"'))
    for n in names:
        s,d=os.path.join(root,n),os.path.join(out,n)
        if os.path.isfile(s) and not os.path.exists(d): os.makedirs(os.path.dirname(d),exist_ok=True); shutil.copy2(s,d)
        seen.setdefault(n,[]).append(os.path.basename(p))
for p in patches:
    r=subprocess.run(['patch','-p1','--batch','--no-backup-if-mismatch','-d',out],stdin=open(p,'rb'),capture_output=True,text=True,errors='replace')
    bad=[l for l in r.stdout.splitlines() if 'FAILED' in l or 'fuzz' in l or "can't find" in l]
    print(('OK  ' if r.returncode==0 else 'FAIL'),os.path.basename(p),*bad[:12],sep='\n     ' if bad else ' ')
print('\nfiles touched by several patches:')
for n,ps in sorted(seen.items()):
    if len(ps)>1: print(' ',n.split('🧱️base/')[-1],'<-',', '.join(ps))
