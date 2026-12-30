import re,sys,pathlib
ns={'__name__':'x'}; exec(open(sys.argv[2]).read().split('\nmain()')[0],ns); bad=0;n=0
for f in sorted(pathlib.Path(sys.argv[1]).rglob('*.rs')):
    if '🧪️tests' in str(f): continue
    t=f.read_text()
    if 'german_number' not in t: continue
    flat=ns['masked'](t); found={g[0]:g for g in ns['groups'](flat)}
    for m in re.finditer(r'\b(format|format_args|write|writeln)!\(',flat):
        g=found[m.end()-1]; a=[t[x:y].strip() for x,y in g[2] if t[x:y].strip()]; k=1 if 'write' in m[1] else 0
        if len(a)<=k or not a[k].startswith('"'): continue
        b=a[k][1:-1].replace('{{','').replace('}}',''); b=re.sub(r'\\u\{[0-9a-fA-F]+\}','',b)
        h=re.findall(r'\{(\w*)(?::[^{}]*)?\}',b); pos=[x for x in a[k+1:] if not re.match(r'\w+\s*=[^=]',x)]; named=[re.match(r'(\w+)',x)[1] for x in a[k+1:] if re.match(r'\w+\s*=[^=]',x)]; n+=1
        if sum(1 for x in h if not x)!=len(pos) and not any(x.isdigit() for x in h) or any(x not in h for x in named): bad+=1; print('ARGS',f.parent.name,t[:m.start()].count('\n')+1,len([x for x in h if not x]),len(pos),named,b[:90])
print(n,'calls,',bad,'with wrong arguments')
