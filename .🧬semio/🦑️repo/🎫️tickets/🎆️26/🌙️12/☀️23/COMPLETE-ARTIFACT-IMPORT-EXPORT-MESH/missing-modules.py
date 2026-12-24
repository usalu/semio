import re,os
out=set(); owner={}
def scan(p):
    t=open(p,encoding='utf8',errors='replace').read(); d=os.path.dirname(p); stack=[]; pend=None
    for m in re.finditer(r'//[^\n]*|"(?:[^"\\]|\\.)*"|#\[path\s*=\s*"([^"]+)"\]|\bmod\s+(\w+)\s*([;{])|[{}]',t):
        s=m[0]
        if s.startswith('//') or s.startswith('"'): continue
        if s.startswith('#[path'): pend=m[1]; continue
        if m[2]:
            base=d
            for x in stack:
                if x is not None: base=os.path.join(base,x)
            if m[3]=='{': stack.append(pend if pend is not None else m[2])
            elif pend and pend.endswith('.rs'):
                q=os.path.normpath(os.path.join(base,pend))
                if not os.path.exists(q): out.add(q); owner[q]=p
            pend=None
        elif s=='{': stack.append(None)
        elif s=='}' and stack: stack.pop()
for r in ('✏️s/🔌️plugins',):
    for d,ds,fs in os.walk(r):
        ds[:]=[x for x in ds if x not in('node_modules','target','🗑️generated','.git')]
        if '🚪️io' not in d: continue
        for f in fs:
            if f.endswith('.rs'): scan(os.path.join(d,f))
for q in sorted(out): print(q)
