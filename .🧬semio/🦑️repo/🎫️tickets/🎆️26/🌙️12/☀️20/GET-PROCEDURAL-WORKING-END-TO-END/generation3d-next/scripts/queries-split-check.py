import re,os,glob
os.chdir('/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries')
def strip(s):
    s=re.sub(r'//[^\n]*','',s); return re.sub(r'"(\\.|[^"\\])*"','""',s)
def closure(f,out):
    out.append(f); s=open(f).read()
    for m in re.finditer(r'((?:^[ \t]*#\[[^\n]*\]\n)*)^[ \t]*(?:pub(?:\([a-z]+\))? )?mod (\w+);',s,re.M):
        if 'cfg(test)' in m[1]: continue
        p=re.search(r'path\s*=\s*"([^"]+)"',m[1])
        closure(os.path.normpath(os.path.join(os.path.dirname(f),p[1])),out)
    return out
crates={'upper':'🦀️.rs','lower':'📍️location/🦀️.rs'}
for n,r in crates.items():
    fs=closure(r,[])
    src='\n'.join(strip(open(f).read()) for f in fs)
    print(n,sum(len(open(f).read().splitlines()) for f in fs),'lines',len(fs),'files; externs:',sorted(set(re.findall(r'\bsemio_\w+',src))))
    defs={}
    for f in fs:
        for m in re.finditer(r'^\s*(pub(?:\([a-z]+\))? )?(?:const fn |fn |struct |enum |const |static |type |trait )(\w+)',strip(open(f).read()),re.M):
            defs.setdefault(m[2],[]).append((f,(m[1] or '').strip()))
    globals()[n]=(fs,defs)
# names called or typed per file without local definition or import
alldefs={}
for n in crates:
    for k,v in globals()[n][1].items(): alldefs.setdefault(k,[]).extend((n,)+x for x in v)
def imports(s):
    names=set()
    for m in re.finditer(r'\buse\s+([^;]+);',s): names|=set(re.findall(r'\w+',m[1]))
    return names
mroot=imports(strip(open('📏mass-properties/🦀️.rs').read()))
for n in crates:
    fs,defs=globals()[n]
    for f in fs:
        s=strip(open(f).read()); have=imports(s)|{m for m in re.findall(r'\b(?:fn|struct|enum|const|static|type|trait|mod)\s+(\w+)',s)}
        if 'use super::*;' in s:
            have|=mroot
            for g in fs:
                if g.startswith('📏'):
                    t=strip(open(g).read()); 
                    if g=='📏mass-properties/🦀️.rs': have|=set(re.findall(r'\b(?:struct|enum|const|static|type|fn)\s+(\w+)',t))
        for k,v in alldefs.items():
            if k in have or len(k)<4: continue
            for m in re.finditer(r'(?<![\.\w:])'+k+r'\b(?=\s*[\(\{<;\)\],]|::)',s):
                print('  ?',n,f,k,[x[0]+':'+x[1] for x in v][:3]); break
