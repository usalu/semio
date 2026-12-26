import re,os
s=open('deps.py',encoding='utf-8').read()
start=s.index('def walk('); end=s.index('for n,d,t in sorted(crates):')
walker='''def clean(src):
    src=re.sub(r'(?m)^\\s*//.*$','',src)
    return re.sub(r'/\\*.*?\\*/','',src,flags=re.S)
tok=re.compile(r"""#\\[path\\s*=\\s*"([^"]+)"\\]|(#\\[cfg\\((?:all\\()?\\s*test[^\\]]*\\])|\\bmod\\s+(\\w+)\\s*([;{])|include!\\(\\s*"([^"]+)"|([{}])|("(?:\\\\.|[^"\\\\])*"|'(?:\\\\.|[^'\\\\])')|(;)""")
tests=set()
def walk(f,test,out,root=True):
    f=os.path.normpath(f)
    if not os.path.isfile(f) or (f in out and (test or f not in tests)): return
    out.add(f); seen_files.add(f)
    if test: tests.add(f)
    else: tests.discard(f)
    base=os.path.dirname(f); name0=os.path.basename(f)
    own=base if (root or name0 in('mod.rs','lib.rs','main.rs','🦀️.rs')) else os.path.join(base,name0[:-3])
    stack=[]; path=None; cfg=False
    for m in tok.finditer(clean(open(f,encoding='utf-8').read())):
        p,t,mod,kind,inc,brace,string,semi=m.groups()
        if p: path=p
        elif t: cfg=True
        elif mod:
            inline=[x for x in stack if x]
            cur=os.path.join(own if inline or not path else base,*[x[0] for x in inline])
            tt=test or cfg or any(x[1] for x in inline)
            if kind=='{': stack.append((path if path else mod,cfg))
            elif path: walk(os.path.join(cur,path),tt,out,True)
            else:
                for c in (mod+'.rs',mod+'/mod.rs',mod+'/🦀️.rs'): walk(os.path.join(cur,c),tt,out,False)
            path=None; cfg=False
        elif inc: walk(os.path.join(base,inc),test or cfg,out,True)
        elif brace=='{': stack.append(None); cfg=False
        elif brace=='}':
            if stack: stack.pop()
        elif semi: path=None; cfg=False
'''
s=s[:start]+walker+s[end:]
s=s.replace("walk(os.path.join(d,lib),True,files)","walk(os.path.join(d,lib),False,files)")
s=s.replace("    miss={}\n    for f in files:","    miss={}\n    files-=tests if '-tests' not in n and 'testkit' not in n else set()\n    for f in files:")
s=s.replace("print(n,len(files),miss)","print(n,miss) if not n.endswith(('tests','testkit','companion')) else None")
s+='''
defs=set()
for f in seen_files:
    c=clean(open(f,encoding='utf-8').read())
    defs|=set(re.findall(r'\\b(?:fn|struct|enum|const|trait|type|mod|static|union)\\s+(\\w+)',c))
    defs|=set(re.findall(r'macro_rules!\\s*(\\w+)',c)); defs|=set(re.findall(r'\\bas\\s+(\\w+)',c))
def names(t):
    for part in re.findall(r'\\b(\\w+)\\s*(?=[,}]|$)',t): yield part
bad={}
for f in seen_files:
    c=clean(open(f,encoding='utf-8').read())
    for u in re.findall(r'\\buse\\s+((?:semio_s_artifact_raster\\w*|semio_hub_raster\\w*|crate)::[^;]+);',c):
        u=re.sub(r'\\s+as\\s+\\w+','',u.strip())
        leaves=list(names(u))
        for x in leaves:
            if x not in defs and x!='self': bad.setdefault(x,f.replace(root+'/',''))
    for x in re.findall(r'\\b(?:semio_s_artifact_raster\\w*|crate)(?:::\\w+)*::(\\w+)',c):
        if x not in defs: bad.setdefault(x,f.replace(root+'/',''))
print('UNDEFINED',len(bad))
for k,v in sorted(bad.items()): print('  ',k,v)
'''
open('scan.py','w',encoding='utf-8').write(s)
