import re,os,sys
root="/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/"
base=root+"🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/"
crate=open(root+"🎯️targets/🧊️wgpu/🔀️shell-actions/🦀️.rs").read()
def mounts(path,seen):
    s=open(path).read(); d=os.path.dirname(path)
    for m in re.finditer(r'#\[path\s*=\s*"([^"]+)"\]',s):
        p=os.path.normpath(os.path.join(d,m.group(1)))
        if p not in seen and 'tests' not in p:
            seen.append(p); mounts(p,seen)
    return seen
files=mounts(root+"🎯️targets/🧊️wgpu/🔀️shell-actions/🦀️.rs",[])
fns={}
for f in files:
    L=open(f).read().split('\n')
    i=0
    while i<len(L):
        m=re.match(r'^(\s*)(pub(\([^)]*\))?\s+)?(async\s+)?(const\s+)?fn\s+(\w+)',L[i])
        if m:
            ind=m.group(1); j=i
            if not L[i].rstrip().endswith('}'):
              j=i+1
              while j<len(L) and L[j]!=ind+'}' : j+=1
            body='\n'.join(L[i:j+1])
            attrs=[]; k=i-1
            while k>=0 and (L[k].strip().startswith('#[') or L[k].strip().startswith('///')):
                if L[k].strip().startswith('#['): attrs.append(L[k].strip())
                k-=1
            fns.setdefault(m.group(6),[]).append((os.path.relpath(f,base),i+1,j-i+1,len(body.encode()),body,attrs,bool(m.group(2))))
            i=j+1
        else: i+=1
def calls(body):
    b=re.sub(r'//.*','',body)
    out=set()
    for m in re.finditer(r'(\.|::)?\b(\w+)\s*(::<[^>]*>)?\(',b):
        n=m.group(2)
        if n not in fns: continue
        pre=b[:m.start()]
        if m.group(1)=='.':
            recv=re.search(r'([\w\)\]]+)\s*$',pre)
            r=recv.group(1) if recv else ''
            if r=='self' : out.add(n)
            elif re.search(r'as_(\w+)\(\)\s*$',pre): out.add('~'+n)
            else: out.add('?'+n)
        else: out.add(n)
    return out
if __name__=="__main__":
    for f in files: print("#",os.path.relpath(f,base),os.path.getsize(f))
    for n,l in fns.items():
        for x in l:
            c=sorted(y for y in calls(x[4]) if y!=n and not y.startswith('~'))
            print(f"{x[0].split('/🦀')[0]}:{x[1]} {n} {x[2]}L {x[3]}B {'cfg ' if any('cfg' in a for a in x[5]) else ''}-> {c}")
