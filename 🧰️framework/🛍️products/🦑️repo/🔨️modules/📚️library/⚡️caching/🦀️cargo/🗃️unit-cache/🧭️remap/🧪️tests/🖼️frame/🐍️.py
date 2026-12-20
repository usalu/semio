import json, re,posixpath,sys

def absolute(base,value):
    return value if value=="" or value.startswith("/") else posixpath.normpath(posixpath.join(base,value))

def option(flag,value,base):
    if flag=="--extern":
        i=value.find("=")
        return value if i<0 else value[:i+1]+absolute(base,value[i+1:])
    if flag=="-L":
        i=value.find("=")
        if i>0 and value[:i].isalpha() and value[:i].islower(): return value[:i+1]+absolute(base,value[i+1:])
        return absolute(base,value)
    return absolute(base,value)

def codegen(value,base):
    i=value.find("=")
    if i>0 and value[:i] in ("incremental","linker","profile-use","profile-generate","save-temps"): return value[:i+1]+absolute(base,value[i+1:])
    return value

def frame(case):
    cwd,manifest,workspace,source,args=case["cwd"],case["manifest"],case["workspace"],case["source"],case["args"]
    if manifest is None or workspace is None or not manifest.startswith("/") or not workspace.startswith("/") or not cwd.startswith("/") or source=="" or not source.endswith(".rs"): return None
    if re.search(r"(^|/)(registry/src|git/checkouts)/",manifest+"/"): return None
    root=workspace.rstrip("/") or "/"
    if cwd!=manifest or cwd==root or not (cwd+"/").startswith(root+"/"): return None
    crate=absolute(cwd,source)
    if not (crate+"/").startswith(root+"/"): return None
    named=posixpath.relpath(crate,root)
    def remap(spec):
        cut=spec.rfind("=")
        if cut<=0: return spec
        origin=spec[:cut].rstrip("/")
        return workspace.rstrip("/")+spec[cut:] if origin==cwd else spec
    out=[];i=0
    while i<len(args):
        a=args[i]
        if a==source and not a.startswith("/"): out.append(named)
        elif a=="--remap-path-prefix":
            i+=1; out+=[a,remap(args[i] if i<len(args) else "")]
        elif a.startswith("--remap-path-prefix="): out.append("--remap-path-prefix="+remap(a[20:]))
        elif a in ("--out-dir","-o","--sysroot","-L","--extern") and i+1<len(args):
            i+=1; out+=[a,option(a,args[i],cwd)]
        elif a in ("-C","--codegen"):
            i+=1; out+=[a,codegen(args[i] if i<len(args) else "",cwd)]
        else:
            handled=False
            for flag in ("--out-dir","--sysroot","--extern"):
                if a.startswith(flag+"="):
                    out.append(flag+"="+option(flag,a[len(flag)+1:],cwd)); handled=True; break
            if not handled and len(a)>2 and a[0]=="-" and a[1] in "oL" and a[1]!="-":
                out.append(a[:2]+option(a[:2],a[2:],cwd)); handled=True
            if not handled and a.startswith("-C") and len(a)>2 and not a.startswith("--"):
                out.append("-C"+codegen(a[2:],cwd)); handled=True
            if not handled and a.startswith("--codegen="):
                out.append("--codegen="+codegen(a[10:],cwd)); handled=True
            if not handled: out.append(a)
        i+=1
    return {"cwd":workspace,"args":out}

def escape(path): return path.replace(" ","\\ ")
def unescape(path): return path.replace("\\ "," ")

def depinfo(case):
    text=case["text"].replace(case["canonical"],case["cargo"]) if case["canonical"]!=case["cargo"] else case["text"]
    if case["frame"]==case["cargoCwd"]: return text
    def spell(token):
        colon=token.endswith(":"); path=unescape(token[:-1] if colon else token)
        if path=="" or path.startswith("/"): return token
        return escape(posixpath.relpath(absolute(case["frame"],path),case["cargoCwd"]))+(":" if colon else "")
    lines=[]
    for line in text.split("\n"):
        checksum=re.fullmatch(r"(# checksum:blake3=[0-9a-f]{64} file_len:[0-9]+ )(.+)",line)
        if checksum:
            path=checksum.group(2)
            lines.append(checksum.group(1)+(path if path.startswith("/") else posixpath.relpath(absolute(case["frame"],path),case["cargoCwd"])))
            continue
        if line.startswith("#") or line.strip()=="": lines.append(line); continue
        tokens=[];current=""
        k=0
        while k<len(line):
            if line[k]==" " and not (k>0 and line[k-1]=="\\"): tokens.append(current); current=""
            else: current+=line[k]
            k+=1
        tokens.append(current)
        lines.append(" ".join(spell(t) for t in tokens))
    return "\n".join(lines)

data=json.load(open(sys.argv[1],encoding="utf8"))
print(json.dumps({"frames":[frame(c) for c in data["frames"]],"depInfos":[depinfo(c) for c in data["depInfos"]]},ensure_ascii=False))
