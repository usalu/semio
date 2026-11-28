import re
def lock_pkgs(t):
    parts=re.split(r'(?m)^(?=\[\[package\]\]\n)',t)
    return parts[0],parts[1:]
def pkg_name(block):return re.search(r'^name = "([^"]+)"',block,re.M).group(1)
def fmt_pkg(name,deps,version='0.1.0'):
    s=f'[[package]]\nname = "{name}"\nversion = "{version}"\n'
    if deps:s+='dependencies = [\n'+''.join(f' "{d}",\n' for d in sorted(set(deps)))+']\n'
    return s+'\n'
def edit_lock(path,add,modify):
    head,blocks=lock_pkgs(open(path,encoding='utf8').read())
    names=[pkg_name(b) for b in blocks]
    for name,(adddeps,rmdeps) in modify.items():
        idx=[i for i,n in enumerate(names) if n==name]
        if len(idx)!=1:continue
        i=idx[0];b=blocks[i];m=re.search(r'dependencies = \[\n(.*?)\]\n',b,re.S)
        cur=re.findall(r' "([^"]+)"',m.group(1)) if m else []
        newd=sorted((set(cur)|set(adddeps))-set(rmdeps),key=lambda d:d.split(' ')[0])
        body='dependencies = [\n'+''.join(f' "{d}",\n' for d in newd)+']\n'
        if m:b=b[:m.start()]+body+b[m.end():]
        else:
            v=re.search(r'^version = "[^"]*"\n',b,re.M);b=b[:v.end()]+body+b[v.end():]
        blocks[i]=b
    for name,deps in add.items():
        if name in names:continue
        j=next((k for k,n in enumerate(names) if n>name),len(names))
        blocks.insert(j,fmt_pkg(name,deps));names.insert(j,name)
    out=head+''.join(b if b.endswith('\n\n') else b+'\n' for b in blocks)
    open(path,'w',encoding='utf8').write(out.rstrip('\n')+'\n')
