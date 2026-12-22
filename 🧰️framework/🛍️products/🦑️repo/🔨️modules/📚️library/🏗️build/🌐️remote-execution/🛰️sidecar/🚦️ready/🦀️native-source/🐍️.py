"""🦀️ Independent model of the native inputs: the Rust sources of a tree, the input record of its release, the files a scan derives (literal and package-relative embeddings, build-script declarations) and what it cannot follow, the known or unknown state, the input digest and the dep-info paths a release records, over the schema and the vectors given as arguments.
@see ./🧬️schema/🔣️.json
@see ./🧪️vectors.json
"""
import hashlib,json,ntpath,posixpath,re,sys
SCHEMA=json.load(open(sys.argv[1],encoding="utf-8"))
POLICY=SCHEMA["definitions"]["Policy"]["const"]
VECTORS=json.load(open(sys.argv[2],encoding="utf-8"))
RECORD="/".join(POLICY["record"]["directory"]+[POLICY["record"]["file"]])
SKIP=set(POLICY["skipDirectories"])

def spell(path):
    parts=[part for part in path.replace("\\","/").split("/") if part not in("",".")]
    if re.match(r"^[\\/]|^[A-Za-z]:",path) or not parts or ".." in parts:
        raise ValueError(path)
    return "/".join(parts)

def order(paths):
    return sorted({spell(path) for path in paths},key=lambda path:path.encode("utf-8"))

def digest(files,inputs):
    state=hashlib.sha256((POLICY["digest"]["prefix"]+"\n").encode("utf-8"))
    for path in order(inputs):
        body=files.get(path)
        state.update((path+"\0"+(POLICY["digest"]["absent"] if body is None else hashlib.sha256(body.encode("utf-8")).hexdigest())+"\n").encode("utf-8"))
    return state.hexdigest()

def listed(files):
    inside=[path for path in files if any(path.startswith(root+"/") for root in POLICY["roots"]) and not SKIP.intersection(path.split("/")[:-1])]
    return order(inside+[path for path in POLICY["files"] if path in files])

def sources(paths):
    return [path for path in paths if path in POLICY["files"] or (any(path.startswith(root+"/") for root in POLICY["roots"]) and (path.split("/")[-1] in POLICY["names"] or any(path.endswith(suffix) for suffix in POLICY["suffixes"])))]

def valid(value):
    if not isinstance(value,dict) or set(value)!={"version","source","inputs","digest"}:
        return False
    if type(value["version"]) is not int or value["version"]!=1 or any(not isinstance(value[key],str) or not re.fullmatch(r"[a-f0-9]{64}",value[key]) for key in("source","digest")) or not isinstance(value["inputs"],list):
        return False
    previous=None
    for path in value["inputs"]:
        if not isinstance(path,str) or not re.fullmatch(r"[^/\\]([^\\]*[^/\\])?",path,re.S):
            return False
        try:
            if spell(path)!=path:
                return False
        except ValueError:
            return False
        if previous is not None and previous.encode("utf-8")>=path.encode("utf-8"):
            return False
        previous=path
    return True

LEXER=POLICY["lexer"]
SPACE=re.compile(LEXER["space"])
RAW=re.compile(r'(?:b|c)?r(#*)"')
QUOTED=re.compile(r'(?:b|c)?"((?:[^"\\]|\\[\s\S])*)"')
CHARACTER=re.compile(r"b?'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]{1,6}\}|.)|[^'\\\n])'")
WORD=re.compile(r"[A-Za-z_][A-Za-z0-9_]*")
ESCAPE=re.compile(r"\\(?:\n[ \t\n\r]*|u\{([0-9a-fA-F]+)\}|x([0-9a-fA-F]{2})|(.))",re.S)

def unescape(body):
    def one(match):
        code,hexa,other=match.groups()
        if code is not None:
            return chr(int(code,16))
        if hexa is not None:
            return chr(int(hexa,16))
        return "" if other is None else LEXER["escapes"].get(other,other)
    return ESCAPE.sub(one,body)

def tokens(text):
    found,index=[],0
    while index<len(text):
        match=SPACE.match(text,index)
        if match:
            index=match.end();continue
        if text.startswith("//",index):
            end=text.find("\n",index)
            index=len(text) if end<0 else end;continue
        if text.startswith("/*",index):
            depth=0
            while True:
                if text.startswith("/*",index):
                    depth+=1;index+=2
                elif text.startswith("*/",index):
                    depth-=1;index+=2
                else:
                    index+=1
                if depth<=0 or index>=len(text):
                    break
            continue
        match=RAW.match(text,index)
        if match:
            close=text.find('"'+match.group(1),match.end())
            end=len(text) if close<0 else close
            found.append(("text",text[match.end():end],index))
            index=len(text) if close<0 else end+1+len(match.group(1));continue
        match=QUOTED.match(text,index)
        if match:
            found.append(("text",unescape(match.group(1)),index));index=match.end();continue
        match=CHARACTER.match(text,index)
        if match:
            index=match.end();continue
        match=WORD.match(text,index)
        if match:
            found.append(("word",match.group(0),index));index=match.end();continue
        found.append(("mark",text[index],index));index+=1
    return found

def parent(path):
    return path.rsplit("/",1)[0] if "/" in path else ""

def under(path,directory):
    return directory=="" or path==directory or path.startswith(directory+"/")

def resolve_in(directory,relative):
    if relative=="" or re.match(r"^[\\/]|^[A-Za-z]:",relative):
        return None
    target=posixpath.normpath(posixpath.join(directory or ".",relative.replace("\\","/")))
    return None if target in("..",".") or target.startswith("../") else target

def packages(paths,files):
    have=set(paths);rows=[]
    for manifest in paths:
        if not(manifest==POLICY["cargo"]["manifest"] or manifest.endswith("/"+POLICY["cargo"]["manifest"])):
            continue
        directory=parent(manifest);anchors=[directory];section="";build=None;package=False
        for line in re.split(r"\r?\n",files.get(manifest) or ""):
            header=re.match(r"^\s*\[\[?\s*([^\]\s]+)\s*\]\]?",line)
            if header:
                section=header.group(1);package=package or section=="package";continue
            value=re.match(r'^\s*(path|build)\s*=\s*(?:"([^"]*)"|(false|true))',line)
            if not value:
                continue
            if value.group(1)=="path" and section in POLICY["cargo"]["targets"] and value.group(2) is not None:
                target=resolve_in(directory,value.group(2))
                if target is not None:
                    anchors.append(parent(target))
            if value.group(1)=="build" and section=="package":
                build=False if value.group(3)=="false" else value.group(2)
        if not package:
            continue
        fallback=resolve_in(directory,POLICY["cargo"]["buildScript"])
        script=None if build is False else (fallback if fallback in have else None) if build is None else resolve_in(directory,build)
        rows.append({"directory":directory,"anchors":list(dict.fromkeys(anchors)),"script":script})
    return rows

def group(items,start):
    pairs={"(":")","[":"]","{":"}"}
    opener=items[start][1] if start<len(items) else ""
    if opener not in pairs:
        return start
    depth=0
    for index in range(start,len(items)):
        kind,value,_=items[index]
        if kind!="mark":
            continue
        if value==opener:
            depth+=1
        elif value==pairs[opener]:
            depth-=1
            if depth==0:
                return index
    return len(items)

def modules(files,have,root):
    seen={root:True};queue=[root]
    while queue:
        file=queue.pop(0);items=tokens(files.get(file) or "");owned=seen[file];name=file.rsplit("/",1)[-1]
        folder=parent(file) if owned else (parent(file)+"/"+re.sub(r"\.rs$","",name)).lstrip("/")
        pending=None;index=0
        while index<len(items):
            kind,value,_=items[index]
            nxt=lambda k:items[index+k] if index+k<len(items) else ("","",0)
            if value=="#" and nxt(1)[1]=="[" and nxt(2)[1]=="path" and nxt(3)[1]=="=" and nxt(4)[0]=="text" and nxt(5)[1]=="]":
                pending=nxt(4)[1];index+=6;continue
            if kind=="word" and value=="mod" and nxt(1)[0]=="word" and nxt(2)[1]==";":
                ident=nxt(1)[1]
                candidates=[resolve_in(parent(file),pending)] if pending is not None else [resolve_in(folder,ident+".rs"),resolve_in(folder,ident+"/mod.rs")]
                child=next((path for path in candidates if path is not None and path in have),None)
                if child is not None and child not in seen:
                    seen[child]=pending is not None or child.endswith("/mod.rs");queue.append(child)
                pending=None;index+=3;continue
            if kind=="mark" and value in(";","{","}"):
                pending=None
            index+=1
    return order(seen)

def embedded(files,paths):
    have=set(paths);rows=packages(paths,files);targets=[];loose=set()
    def site(source,text,at):
        loose.add(source+":"+str(text.count("\n",0,at)+1))
    def add(path):
        if path is None or SKIP.intersection(path.split("/")):
            return False
        targets.append(path);return True
    def below(directory):
        return [path for path in paths if under(path,directory)]
    def present(path):
        if path is None:
            return False
        if path in have or path in files:
            return add(path)
        inside=below(path)
        for file in inside:
            add(file)
        return bool(inside)
    def expand(path):
        return present(path) or (path is not None and any(under(path,root) for root in POLICY["roots"]) and add(path))
    def owners(source):
        return [row for row in rows if any(under(parent(source),anchor) for anchor in row["anchors"])]
    def argument(items,source):
        if items and items[-1][0]=="mark" and items[-1][1]==",":
            items=items[:-1]
        if len(items)==1 and items[0][0]=="text":
            add(resolve_in(parent(source),items[0][1]));return True
        if len(items)<3 or items[0][1]!="concat" or items[1][1]!="!" or items[2][1]!="(":
            return False
        parts=[];end=group(items,2);index=3
        while index<end:
            kind,value,_=items[index]
            if kind=="mark" and value==",":
                index+=1;continue
            if kind=="text":
                parts.append(value);index+=1;continue
            if value=="env" and index+4<len(items) and items[index+1][1]=="!" and items[index+2][1]=="(" and items[index+3][0]=="text" and items[index+4][1]==")":
                parts.append({"variable":items[index+3][1]});index+=5;continue
            return False
        if not parts or not all(isinstance(part,str) for part in parts[1:]):
            return False
        head,tail=parts[0],"".join(parts[1:])
        if isinstance(head,str):
            add(resolve_in(parent(source),head+tail));return True
        if head["variable"]==LEXER["buildVariable"]:
            return True
        return head["variable"]==LEXER["packageVariable"] and True in [present(resolve_in(row["directory"],tail.lstrip("/"))) for row in owners(source)]
    for source in paths:
        if not any(source.endswith(suffix) for suffix in POLICY["suffixes"]):
            continue
        text=files.get(source)
        if text is None or not any(name in text for name in POLICY["embeddingMacros"]):
            continue
        items=tokens(text);index=0
        while index<len(items):
            kind,value,at=items[index]
            if kind!="word" or index+1>=len(items) or items[index+1][1]!="!":
                index+=1;continue
            if value in LEXER["templates"]:
                index=group(items,index+2)+1;continue
            if value not in POLICY["embeddingMacros"]:
                index+=1;continue
            end=group(items,index+2)
            if end==index+2 or not argument(items[index+3:end],source):
                site(source,text,at)
            index=end+1
    for row in rows:
        script,directory=row["script"],row["directory"]
        if script is None:
            continue
        if files.get(script) is None:
            site(script,"",0)
            for file in below(directory):
                add(file)
            continue
        program=[(file,files.get(file) or "") for file in modules(files,have,script)]
        for file,_ in program:
            add(file)
        strings=[(file,text,value,at) for file,text in program for kind,value,at in tokens(text) if kind=="text"]
        declared=[]
        for file,text,value,at in strings:
            head=next((prefix for prefix in LEXER["rerun"] if value.startswith(prefix)),None)
            if head is not None:
                declared.append((file,text,at,value[len(head):]))
        computed=[row for row in declared if row[3]=="" or re.search(r"[{}]",row[3])]
        for row in declared:
            if row not in computed and not expand(resolve_in(directory,row[3])):
                site(row[0],row[1],row[2])
        for row in computed:
            site(row[0],row[1],row[2])
        if not declared or computed:
            for file in below(directory):
                add(file)
        if computed:
            for _,_,value,_ in strings:
                for base in(directory,""):
                    file=resolve_in(base,value)
                    if file is not None and file in have:
                        add(file)
    return order(targets),sorted(loose,key=lambda row:row.encode("utf-8"))

def inputs(files):
    paths=listed(files)
    rust=sources(paths)
    text=files.get(RECORD)
    try:
        value=None if text is None else json.loads(text)
    except ValueError:
        value=None
    if valid(value):
        return {"state":"known","paths":order(rust+value["inputs"])}
    targets,loose=embedded(files,paths)
    return {"state":"unknown","reason":"absent" if text is None else "invalid","paths":order(rust+targets),"unfollowed":loose}

def depinfo(root,named):
    path=ntpath if re.match(r"^[A-Za-z]:[\\/]|^\\\\",root) else posixpath
    kept=[]
    for name in named:
        try:
            tail=path.relpath(path.normpath(path.join(root,name)),root)
        except ValueError:
            continue
        parts=tail.split(path.sep)
        if tail!="." and not path.isabs(tail) and parts[0]!=".." and not SKIP.intersection(parts):
            kept.append("/".join(parts))
    return order(kept)

def guarded(run):
    try:
        return run()
    except ValueError:
        return {"refused":True}

def case(row):
    seen=inputs(row["tree"])
    return {**seen,"digest":digest(row["tree"],seen["paths"])}

print(json.dumps({
    "cases":[case(row) for row in VECTORS["cases"]],
    "digests":[guarded(lambda row=row:{"digest":digest(row["files"],row["inputs"])}) for row in VECTORS["digests"]],
    "depInfo":[depinfo(row["root"],row["sources"]) for row in VECTORS["depInfo"]]
},ensure_ascii=False))
