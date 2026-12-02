import json,os,re,sys
"""Independent recomputation of the debug probe scan: strips comments and literals with its own state machine, then matches with regular expressions. Reads cases [{path,text,root}] and the policy from argv[1] and argv[2], prints one JSON array of [line,rule,item] lists."""
policy=json.load(open(sys.argv[2],encoding="utf8"))["probes"]
def strip(text):
    out=[];i=0;n=len(text)
    def blank(chunk):return "".join("\n" if c=="\n" else " " for c in chunk)
    while i<n:
        c=text[i]
        if text.startswith("//",i):
            j=text.find("\n",i);j=n if j<0 else j;out.append(blank(text[i:j]));i=j
        elif text.startswith("/*",i):
            depth=1;j=i+2
            while j<n and depth:
                if text.startswith("/*",j):depth+=1;j+=2
                elif text.startswith("*/",j):depth-=1;j+=2
                else:j+=1
            out.append(blank(text[i:j]));i=j
        else:
            m=re.compile(r'b?r(#*)"').match(text,i) if c in "rb" and (i==0 or not re.match(r"[\w]",text[i-1])) else None
            if m:
                close='"'+m.group(1);j=text.find(close,m.end());j=n if j<0 else j+len(close);out.append(blank(text[i:j]));i=j
            elif c=='"' or text.startswith('b"',i):
                j=i+(1 if c=='"' else 2)
                while j<n and text[j]!='"':j+=2 if text[j]=="\\" else 1
                j=min(j+1,n);out.append(blank(text[i:j]));i=j
            elif c=="'":
                m=re.compile(r"'(\\.[^']*|[^\\'])'").match(text,i)
                if m:out.append(blank(m.group(0)));i=m.end()
                else:out.append(c);i+=1
            else:out.append(c);i+=1
    return "".join(out)
def markers_re():
    return re.compile("|".join(("(?<![A-Za-z0-9_])" if re.match(r"[A-Za-z0-9_]",m) else "")+re.escape(m) for m in policy["markers"]))
def binary(path,text,root):
    seg=path.split("/")
    if any(path.startswith(a) for a in policy["allowPaths"]):return True
    if seg[-1]==policy["buildFile"] or any(s in policy["binarySegments"] for s in seg):return True
    if policy["testSegment"] in seg and not any(s in policy["supportSegments"] for s in seg):return True
    if re.search(policy["entry"],text):return True
    if root is None:return False
    d=os.path.dirname(path)
    while d:
        m=os.path.join(root,d,*policy["manifest"])
        if os.path.exists(m):
            src=open(m,encoding="utf8").read()
            return any(re.search(p,src,re.M) for p in policy["binaryManifest"])
        d=os.path.dirname(d)
    return False
def test_spans(code):
    spans=[]
    for m in re.finditer(r"#\s*\[\s*(?:cfg\s*\(\s*test\s*\)|test)\s*\]",code):
        i=m.end();depth=0;n=len(code)
        while i<n:
            c=code[i]
            if c=="{" and depth==0:
                d=0
                while i<n:
                    if code[i] in "([{":d+=1
                    elif code[i] in ")]}":
                        d-=1
                        if d==0:break
                    i+=1
                break
            if c in "([{":depth+=1
            elif c in ")]}":depth-=1
            elif c==";" and depth==0:break
            i+=1
        spans.append((m.end(),i+1))
    return spans
def scan(case):
    path,text,root=case["path"],case["text"],case.get("root")
    rust=any(path.endswith(e) for e in policy["rustExtensions"]);script=any(path.endswith(e) for e in policy["scriptExtensions"])
    if not(rust or script):return []
    if any(s in policy["exemptSegments"] for s in path.split("/")) or any(path.startswith(p) for p in policy["exemptPrefixes"]):return []
    hits=[];mk=markers_re();st=re.compile(r"^\s*("+"|".join(map(re.escape,policy["statements"]))+r")\s*;?\s*(?://.*)?$")
    for no,line in enumerate(text.split("\n"),1):
        for m in mk.finditer(line):hits.append([no,"marker",m.group(0)])
        if script:
            m=st.match(line)
            if m:hits.append([no,"statement",m.group(1)])
    if rust:
        code=strip(text);names="|".join(policy["macros"]+policy["alwaysMacros"]);isbin=None;spans=test_spans(code);lines=text.split("\n")
        for m in re.finditer(r"(?<![\w])("+names+r")\s*!\s*[(\[{]",code):
            name=m.group(1);no=code.count("\n",0,m.start())+1
            if name not in policy["alwaysMacros"]:
                if any(a<=m.start()<b for a,b in spans):continue
                if any(g in l for l in lines[max(0,no-1-policy["gateLines"]):no] for g in policy["gates"]):continue
                if isbin is None:isbin=binary(path,text,root)
                if isbin:continue
            hits.append([no,"macro",name])
    return sorted(hits,key=lambda h:(h[0],h[1]))
print(json.dumps([scan(c) for c in json.load(open(sys.argv[1],encoding="utf8"))]))
