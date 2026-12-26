import re,os,sys
def walk(f,seen,dirmod):
    if f in seen or not os.path.exists(f): return
    seen.add(f)
    src=open(f,encoding='utf-8').read()
    base=os.path.dirname(f)
    stack=[]
    pending_path=None; cfgtest=False
    depth=0
    for line in src.split('\n'):
        s=line.strip()
        if s.startswith('//'): continue
        if '#[cfg(test)]' in s or re.search(r'#\[cfg\(all\(test',s): cfgtest=True
        m=re.search(r'#\[path\s*=\s*"([^"]+)"\]',s)
        if m: pending_path=m.group(1)
        mm=re.search(r'\bmod\s+(\w+)\s*(;|\{)',s)
        if mm:
            if mm.group(2)=='{':
                d=base if not stack else stack[-1][1]
                if pending_path: d=os.path.normpath(os.path.join(d,pending_path))
                stack.append((depth,d,cfgtest))
            else:
                if not cfgtest and pending_path and not any(x[2] for x in stack):
                    d=stack[-1][1] if stack else base
                    walk(os.path.normpath(os.path.join(d,pending_path)),seen,False)
            pending_path=None; cfgtest=False
        elif s and not s.startswith('#'): cfgtest=False
        depth+=s.count('{')-s.count('}')
        while stack and depth<=stack[-1][0]: stack.pop()
def size(lib,show=False):
    seen=set(); walk(lib,seen,True)
    if show:
        for f in sorted(seen,key=os.path.getsize,reverse=True): print(os.path.getsize(f),os.path.relpath(f,os.path.dirname(lib)))
    print(len(seen),'files',sum(os.path.getsize(f) for f in seen),'bytes')
size(sys.argv[1],len(sys.argv)>2)
