import re,glob,os
libs=["🦀️.rs"]+[d+"/🦀️.rs" for d in ["🖌️pixel-tools","🕹️transform-tool","🎯️selection","📥️image-upload","🏁️checkerboard","🖥️raster-host","⌨️keyboard","🎯️picking","🕹️navigation-tool","🔤️content-tool","🧭️view-aids","🧹️host-retirement","✍️gesture","✍️gesture/⏳️settling","✍️gesture/👣️retouch-preview"]]
private={};public=set()
for f in libs:
    s=open(f,encoding="utf-8").read()
    for m in re.finditer(r'^[ \t]*(pub(?:\([a-z]+\))? )?(?:const |static )?(fn|struct|enum|const|static|type) ([A-Za-z_0-9]+)',s,re.M):
        (public if m.group(1)=="pub " else private.setdefault(f,set())).add(m.group(3))
    for m in re.finditer(r'(?:^pub(?:\([a-z]+\))? )?struct ([A-Za-z_]+)[^{;\n]*\{(.*?)^\}',s,re.M|re.S):
        for fm in re.finditer(r'(?:^|,|\{)\s*(pub(?:\([a-z]+\))? )?([a-z_]+)\s*:',m.group(2),re.M):
            if fm.group(1)!="pub ": private.setdefault("field:"+f,set()).add(fm.group(2))
allpriv=set().union(*[v for k,v in private.items() if not k.startswith("field:")])-public
fields=set().union(*[v for k,v in private.items() if k.startswith("field:")])
def items(f):
    lines=open(f,encoding="utf-8").read().split("\n")
    idx=[]
    for i,l in enumerate(lines):
        if re.match(r'^(pub(\([a-z]+\))? )?(fn|struct|enum|impl|const|static|mod|use|type|trait|macro_rules!)\b',l):
            a=i
            while a>0 and (lines[a-1].startswith(("#[","///","//!")) ) and not lines[a-1].startswith("//!"): a-=1
            idx.append((a,i))
    out=[]
    for k,(a,i) in enumerate(idx):
        end=idx[k+1][0] if k+1<len(idx) else len(lines)
        head=lines[i]
        m=re.match(r'^(?:pub(?:\([a-z]+\))? )?(\w+)!?\s+([A-Za-z_0-9]*)',head)
        out.append(dict(a=a,i=i,end=end,kind=m.group(1),name=m.group(2),body="\n".join(lines[a:end])))
    return lines,out
def reasons(body):
    r=set()
    for n in allpriv:
        if re.search(r'(?<![A-Za-z_0-9"])'+n+r'(?![A-Za-z_0-9"])\s*(\(|::|\{)',body) or (n.isupper() and re.search(r'\b'+n+r'\b',body)): r.add(n)
    for n in fields:
        if re.search(r'\.'+n+r'\b(?!\s*\()',body): r.add("."+n)
    return r
files=["🧪️tests/🔬️unit/🦀️.rs"]+sorted(glob.glob("🧪️tests/🔬️unit/*/🦀️.rs"))
st=open("🖥️raster-host/🦀️.rs",encoding="utf-8").read()
fields=set(re.findall(r'^\s*pub\(super\) ([a-z_]+):',re.search(r'^pub struct RasterHost [^\n]*\{(.*?)^\}',st,re.M|re.S).group(1),re.M))
allpriv-={"default","find","key","extend","patch","modifiers","target","union","intersects","contains_point","session"}
allpriv|={"ScreenRect"}
def strip(b):
    b=re.sub(r'r#".*?"#','""',b,flags=re.S)
    b=re.sub(r'"(?:\\.|[^"\\])*"','""',b)
    return re.sub(r'//[^\n]*','',b)
def reasons(body):
    body=strip(body); r=set()
    for n in allpriv:
        if re.search(r'(?<![A-Za-z_0-9])'+n+r'(?![A-Za-z_0-9])\s*(\(|::|\{)',body) or (n.isupper() and re.search(r'\b'+n+r'\b',body)): r.add(n)
    for n in fields:
        if re.search(r'\.'+n+r'\b(?!\s*\()',body): r.add("."+n)
    return r
def classify():
    result={}
    for f in files:
        lines,out=items(f)
        helpers={o["name"]:o for o in out if "#[test]" not in o["body"] and o["kind"] in("fn","struct","impl","const")}
        deps={}
        for o in out:
            if o["kind"] in("use","mod"): continue
            r=reasons(o["body"])
            used=set(); todo=[o["body"]]
            while todo:
                b=todo.pop()
                for h,v in helpers.items():
                    if h not in used and h!=o["name"] and re.search(r'\b'+h+r'\b',strip(b)): used.add(h); todo.append(v["body"]); r|=reasons(v["body"])
            deps[o["name"]]=(o,r,used,"#[test]" in o["body"])
        result[f]=(lines,out,deps)
    return result
