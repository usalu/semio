"""Independent recomputation of the source-boundary counts of the shared fixture: the command words, the entry kinds, the closure of every entry (`mod x;` declarations with default places and #[path], #[cfg(test)] gates, include_str!/include_bytes! data) and the largest authored files, bytes, active lines and embedded data over all entries. Reads the fixture path from argv[1] and the policy path from argv[2], prints one row per shape."""
import json,os,re,sys,tempfile,shutil

def kinds(policy,args):
    verb=args[0] if args else ""
    if verb not in policy["verbs"]:return None
    head=args[:args.index("--")] if "--" in args else args
    everything="--all-targets" in head or verb in policy["allTargetsVerbs"]
    found=["lib","bin","build"]
    if everything or verb in policy["testVerbs"] or "--tests" in head:found+=["lib-test","test"]
    if everything or "--examples" in head:found.append("example")
    if everything or verb in policy["benchVerbs"] or "--benches" in head:found.append("bench")
    return found

def packages(args):
    names=[];at=0
    while at<len(args):
        word=args[at]
        if word=="--":break
        if word in("-p","--package"):
            if at+1<len(args):names.append(args[at+1])
        elif word.startswith("--package="):names.append(word[10:])
        elif word.startswith("-p") and len(word)>2 and not word.startswith("--"):names.append(word[2:])
        at+=1
    return names

def entries(root,manifest_text):
    base="c"
    def at(path):return os.path.normpath(os.path.join(root,base,path))
    found=[]
    def add(kind,path):
        if os.path.isfile(path) and not any(path==known[1] for known in found):found.append((kind,path))
    lib=re.search(r'\[lib\][^\[]*?path\s*=\s*"([^"]+)"',manifest_text)
    add("lib",at(lib.group(1) if lib else "src/lib.rs"))
    for table in re.finditer(r'\[\[bin\]\][^\[]*?path\s*=\s*"([^"]+)"',manifest_text):add("bin",at(table.group(1)))
    add("bin",at("src/main.rs"))
    build=re.search(r'^build\s*=\s*"([^"]+)"',manifest_text,re.M)
    add("build",at(build.group(1) if build else "build.rs"))
    library=next((known for known in found if known[0]=="lib"),None)
    if library:found.append(("lib-test",library[1]))
    for kind,folder in(("test","tests"),("example","examples"),("bench","benches")):
        for table in re.finditer(r'\[\['+kind+r'\]\][^\[]*?path\s*=\s*"([^"]+)"',manifest_text):add(kind,at(table.group(1)))
        directory=at(folder)
        if os.path.isdir(directory):
            for name in sorted(os.listdir(directory)):
                path=os.path.join(directory,name)
                if os.path.isfile(path) and name.endswith(".rs"):add(kind,path)
                elif os.path.isdir(path):add(kind,os.path.join(path,"main.rs"))
    return found

def holds(expression,cfg):
    return expression.strip() in cfg

def closure(entry,cfg):
    authored={};data={};stack=[entry]
    while stack:
        path=stack.pop()
        if path in authored or not os.path.isfile(path):continue
        raw=open(path,"rb").read();text=raw.decode("utf8")
        newlines=text.count("\n")
        folder=os.path.dirname(path);stem=os.path.splitext(os.path.basename(path))[0]
        home=folder if stem in("lib","main","mod") or path==entry else os.path.join(folder,stem)
        gate=None;mount=None;gate_at=0;removed=0
        for at,line in enumerate(text.split("\n")):
            line=line.strip()
            found=re.fullmatch(r'#\[cfg\((.*)\)\]',line)
            if found:gate=holds(found.group(1),cfg);gate_at=at;continue
            found=re.fullmatch(r'#\[path\s*=\s*"([^"]+)"\]',line)
            if found:mount=found.group(1);continue
            found=re.fullmatch(r'(?:pub\s+)?mod\s+(\w+);',line)
            if found:
                if gate is False:removed+=at-gate_at
                if gate is not False:
                    if mount:stack.append(os.path.normpath(os.path.join(folder,mount)))
                    else:
                        for candidate in(os.path.join(home,found.group(1)+".rs"),os.path.join(home,found.group(1),"mod.rs")):
                            if os.path.isfile(candidate):stack.append(candidate);break
            else:
                for item in re.finditer(r'include_(?:str|bytes)!\(\s*"([^"]+)"\s*\)',line):
                    target=os.path.normpath(os.path.join(folder,item.group(1)))
                    if os.path.isfile(target):data[target]=len(open(target,"rb").read())
            gate=None;mount=None
        authored[path]=(len(raw),0 if text.strip()=="" else newlines-removed+1)
    for path in list(data):
        if path in authored:del data[path]
    return {"files":len(authored),"bytes":sum(size for size,_ in authored.values()),"lines":sum(rows for _,rows in authored.values()),"embeddedFiles":len(data),"embeddedBytes":sum(data.values())}

def judge(policy,shape,counts,manifest_text):
    own={key:int(match.group(1)) for key in("maxSourceFiles","maxSourceBytes","maxActiveLines") for match in[re.search(key+r"\s*=\s*(\d+)",manifest_text)] if match}
    limits={key:min(shape["limits"][key],own.get(key,10**18)) for key in shape["limits"]}
    ceiling=shape.get("embeddedCeiling",policy["embedded"])
    over=[name for name,observed,limit in(("files",counts["files"],limits["maxSourceFiles"]),("bytes",counts["bytes"],limits["maxSourceBytes"]),("lines",counts["lines"],limits["maxActiveLines"])) if observed>limit]
    if counts["embeddedFiles"]>ceiling["files"] or counts["embeddedBytes"]>ceiling["bytes"]:over.append("embedded")
    near=[name for name,observed,limit in(("files",counts["files"],limits["maxSourceFiles"]),("bytes",counts["bytes"],limits["maxSourceBytes"]),("lines",counts["lines"],limits["maxActiveLines"])) if observed<=limit and observed*10000>limit*policy["warnBasisPoints"]]
    return over,near

def main():
    fixture=json.load(open(sys.argv[1],encoding="utf8"));policy=json.load(open(sys.argv[2],encoding="utf8"))
    words=[{"name":row["name"],"packages":packages(row["args"]),"kinds":kinds(policy,row["args"])} for row in fixture["words"]]
    shapes=[]
    for shape in fixture["shapes"]:
        root=tempfile.mkdtemp(prefix="semio-boundary-oracle-")
        try:
            for path,text in shape["files"].items():
                target=os.path.join(root,path);os.makedirs(os.path.dirname(target),exist_ok=True);open(target,"w",encoding="utf8",newline="").write(text)
            manifest=shape["files"]["c/Cargo.toml"];wanted=kinds(policy,shape["args"]);best=None
            for kind,path in entries(root,manifest):
                if kind not in wanted:continue
                counts=closure(path,["test"] if kind in("lib-test","test","example","bench") else [])
                best=counts if best is None else {key:max(best[key],counts[key]) for key in best}
            over,near=judge(policy,shape,best,manifest) if best else ([],[])
            shapes.append({"name":shape["name"],"counts":best,"over":over,"warnings":near})
        finally:shutil.rmtree(root,ignore_errors=True)
    print(json.dumps({"words":words,"shapes":shapes}))

main()
