"""🔎️ Lists names imported by recently written Rust files of one tree that no Rust file of that tree defines. Usage: <root> <older tree>: recently written means different from the older tree."""
import os,re,sys
root,older=sys.argv[1],sys.argv[2]
defined,recent=set(),[]
define=re.compile(r'\b(?:struct|enum|trait|type|fn|const|static|mod|union|macro_rules!)\s+(?:r#)?([A-Za-z_]\w*)|\bas\s+([A-Za-z_]\w*)\s*[,;}]|^\s*([A-Z]\w*)\s*(?:[,({=]|$)|=>\s*([A-Z]\w*)',re.M)
for base,dirs,files in os.walk(root):
    dirs[:]=[d for d in dirs if d not in('node_modules','target','.cache','.git')]
    for f in files:
        if not f.endswith('.rs'): continue
        p=os.path.join(base,f)
        try: text=open(p,encoding='utf-8').read()
        except (OSError,UnicodeDecodeError): continue
        for m in define.finditer(text): defined.update(g for g in m.groups() if g)
        try: same=open(os.path.join(older,os.path.relpath(p,root)),encoding='utf-8').read()==text
        except (OSError,UnicodeDecodeError): same=False
        if not same: recent.append((p,text))
def leaves(tree):
    depth,part,out=0,'',[]
    for ch in tree+',':
        if ch=='{': depth+=1
        if ch=='}': depth-=1
        if ch==',' and depth==0:
            part=part.strip()
            if part:
                m=re.match(r'^(.*?)\{(.*)\}$',part,re.S)
                if m: out+=leaves(m[2])
                else:
                    name=re.split(r'\s+as\s+',part)[0].split('::')[-1].strip()
                    if name not in('*','self','super','crate','_'): out.append(name.removeprefix('r#'))
            part=''
        else: part+=ch
    return out
bad=[]
for p,text in recent:
    for m in re.finditer(r'^\s*(?:pub(?:\([^)]*\))?\s+)?use\s+((?:semio_\w+|crate|super)::[^;]+);',re.sub(r'//.*','',text),re.M):
        for name in leaves(m[1]):
            if name not in defined: bad.append((name,os.path.relpath(p,root)))
print(len(recent),'recent files,',len(set(bad)),'names defined nowhere')
for name,p in sorted(set(bad)): print(name,p)
