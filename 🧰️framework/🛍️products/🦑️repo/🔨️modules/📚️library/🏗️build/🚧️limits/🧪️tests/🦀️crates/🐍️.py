import json,os,re,sys
"""Independent recomputation of a Rust crate's source closure: follows `mod x;` declarations (default places and #[path]) with the cfg predicates of the declarations, and sums the lines of the files it reads. Reads {root, entry, cfg} from argv[1], prints {files, lines}."""
def holds(expression,cfg):
    expression=expression.strip()
    pair=re.fullmatch(r'(\w+)\s*=\s*"([^"]*)"',expression)
    if pair:return pair.group(1)+"="+pair.group(2) in cfg
    return expression in cfg
def walk(root,entry,cfg):
    seen=[];stack=[entry]
    while stack:
        path=stack.pop()
        if path in seen or not os.path.isfile(path):continue
        seen.append(path)
        text=open(path,encoding="utf8").read()
        folder=os.path.dirname(path);stem=os.path.splitext(os.path.basename(path))[0]
        home=folder if stem in("lib","main","mod") or path==entry else os.path.join(folder,stem)
        gate=None;mount=None
        for line in text.split("\n"):
            line=line.strip()
            found=re.fullmatch(r'#\[cfg\((.*)\)\]',line)
            if found:gate=holds(found.group(1),cfg);continue
            found=re.fullmatch(r'#\[path\s*=\s*"([^"]+)"\]',line)
            if found:mount=found.group(1);continue
            found=re.fullmatch(r'(?:pub\s+)?mod\s+(\w+);',line)
            if found:
                if gate is not False:
                    if mount:stack.append(os.path.normpath(os.path.join(folder,mount)))
                    else:
                        for candidate in(os.path.join(home,found.group(1)+".rs"),os.path.join(home,found.group(1),"mod.rs")):
                            if os.path.isfile(candidate):stack.append(candidate);break
            gate=None;mount=None
    return seen
case=json.load(open(sys.argv[1]))
files=walk(case["root"],case["entry"],case["cfg"])
print(json.dumps({"files":sorted(os.path.relpath(f,case["root"]) for f in files),"lines":sum(len(open(f,encoding="utf8").read().split("\n")) for f in files)}))
