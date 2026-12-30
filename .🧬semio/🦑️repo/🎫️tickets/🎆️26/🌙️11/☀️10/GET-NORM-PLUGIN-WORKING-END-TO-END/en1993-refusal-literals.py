import re,glob,os,sys,json
root=sys.argv[1]; out=[]
for p in sorted(glob.glob(root+'/**/*.rs',recursive=True)):
    t=open(p).read()
    for m in re.finditer(r'(?:Err\(|ok_or\(|ok_or_else\(\|\| )(?:format!\()?(if [^"]*"[^"]*" \{ )?"((?:[^"\\]|\\.)*)"(?: \} else \{ "((?:[^"\\]|\\.)*)")?',t):
        for s in (m.group(2),m.group(3)):
            if s: out.append((os.path.relpath(p,root),t.count('\n',0,m.start())+1,s))
for o in out: print(*o,sep='\t')
