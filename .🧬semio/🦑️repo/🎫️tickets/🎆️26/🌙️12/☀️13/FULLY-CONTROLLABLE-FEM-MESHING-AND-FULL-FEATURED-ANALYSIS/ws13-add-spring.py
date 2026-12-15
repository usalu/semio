import re,subprocess,sys
files=subprocess.run(['git','ls-files','--','*.rs'],capture_output=True,text=True,encoding='utf-8').stdout.split('\n')
pattern=re.compile(r'(?<![A-Za-z_])FemSupport ?\{')
for p in files:
    if not p or '🏗️structure' in p: continue
    try: s=open(p,encoding='utf-8').read()
    except Exception: continue
    if not pattern.search(s): continue
    res=s;pos=0;n=0
    while True:
        m=pattern.search(res,pos)
        if not m: break
        start=m.end();depth=1;j=start
        while j<len(res) and depth:
            c=res[j]
            if c in '{[(': depth+=1
            elif c in '}])': depth-=1
            j+=1
        body=res[start:j-1]
        pre=res[max(0,m.start()-12):m.start()]
        if 'fixed:' in body and 'spring' not in body and '..' not in body and 'struct' not in pre:
            stripped=body.rstrip();ws=body[len(stripped):]
            new=stripped+(', ' if not stripped.endswith(',') else ' ')+'spring: Default::default()'+ws
            res=res[:start]+new+res[j-1:];n+=1;pos=start+len(new)
        else: pos=j
    if n:
        open(p,'w',encoding='utf-8').write(res);print(p,n)
