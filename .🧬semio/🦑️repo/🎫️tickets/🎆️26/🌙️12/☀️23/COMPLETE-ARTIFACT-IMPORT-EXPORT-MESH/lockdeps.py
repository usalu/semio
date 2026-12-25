import re,subprocess,sys
host,need=sys.argv[1],sys.argv[2:]
ls=subprocess.run(['git','-c','core.quotepath=off','ls-files','-co','--exclude-standard','--','*Cargo.lock'],capture_output=True,text=True).stdout.splitlines()
for l in ls:
    try:t=open(l).read()
    except OSError: continue
    m=re.search(r'\[\[package\]\]\nname = "'+re.escape(host)+r'"\n.*?\n\]\n',t,re.S)
    if not m: continue
    add=[d for d in need if f' "{d}",\n' not in m[0]]; no=[d for d in add if f'\nname = "{d}"\n' not in t]
    if no: print('LACKS PACKAGE',l,no); continue
    if not add: continue
    h,b=m[0].split('dependencies = [\n'); n=h+'dependencies = [\n'+''.join(sorted(b[:-2].splitlines(True)+[f' "{d}",\n' for d in add]))+']\n'
    if open(l).read()==t: open(l,'w').write(t.replace(m[0],n,1)); print('added',len(add),l)
