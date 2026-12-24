import re,subprocess
n='semio-s-artifact-stdio-semio-drawing-pdf-export'; host='semio-s-artifact-stdio-semio-drawing-export'
ls=subprocess.run(['git','-c','core.quotepath=off','ls-files','-co','--exclude-standard','--','*Cargo.lock'],capture_output=True,text=True).stdout.splitlines()
done=[];need=[]
for l in ls:
    try:t=open(l).read()
    except OSError: continue
    m=re.search(r'\[\[package\]\]\nname = "'+host+r'"\n.*?\n\]\n',t,re.S)
    if not m or f' "{n}",' in m[0]: continue
    if f'\nname = "{n}"\n' not in t: need.append(l); continue
    h,b=m[0].split('dependencies = [\n'); x=sorted(b[:-2].splitlines(True)+[f' "{n}",\n'])
    if open(l).read()==t: open(l,'w').write(t.replace(m[0],h+'dependencies = [\n'+''.join(x)+']\n',1)); done.append(l)
print('added in',len(done)); [print('  ',d) for d in done]; print('package missing in',len(need)); [print('  ',d) for d in need]
