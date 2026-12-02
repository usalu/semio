import json,re,sys
"""Independent recomputation of the Rust gate family passes from the language-agnostic fixture: cfg expressions are classified by one scan over the characters with a stack of negation flags (the TypeScript code parses the expression into a tree), the passes follow from a breadth first search over the reverse dependencies and the workspace kinds, the groups come from slicing."""
def expressions(source):
    out=[]
    for hit in re.finditer(r"\bcfg(?:_attr)?\s*!?\s*\(",source):
        depth=1;at=hit.end();start=at;quote=False
        while at<len(source) and depth>0:
            letter=source[at]
            if letter=='"': quote=not quote
            elif not quote and letter=="(": depth+=1
            elif not quote and letter==")": depth-=1
            at+=1
        if depth==0: out.append(source[start:at-1])
    return out
def tokens(expression):
    stack=[False];word="";rows=[];at=0
    text=expression
    while at<len(text):
        letter=text[at]
        if letter=="(":
            stack.append(stack[-1]!=(word=="not")) if word else stack.append(stack[-1]);word=""
        elif letter==")": stack.pop();word=""
        elif letter==",": word=""
        elif letter.isspace(): pass
        elif letter=="=":
            rest=text[at+1:].lstrip();m=re.match(r'r?#*"([^"]*)"#*|[A-Za-z0-9_]+',rest)
            value=m.group(1) if m.group(1) is not None else m.group(0)
            rows.append((word+"="+value,stack[-1]));skipped=len(text[at+1:])-len(rest)+m.end();at+=skipped;word=""
        else:
            word+=letter
            if at+1>=len(text) or text[at+1] in ",) \t\n":
                if word not in ("not","all","any"): rows.append((word,stack[-1]))
        at+=1
    return rows
def cfg(source,policy):
    wasm=native=False
    for expression in expressions(source):
        for token,negated in tokens(expression):
            if token in policy["wasm"]:
                if negated: native=True
                else: wasm=True
            if token in policy["native"]:
                if negated: wasm=True
                else: native=True
    return {"wasm":wasm,"native":native}
def main():
    doc=json.load(open(sys.argv[1]));policy=json.load(open(sys.argv[2]))["families"]["cfg"]
    crates={c["name"]:c for c in doc["crates"]}
    def workspace(name):
        for manifest,prefix in doc["workspaces"].items():
            if crates[name]["dir"].startswith(prefix) and manifest!=doc["rootManifest"]: return manifest
        return doc["rootManifest"]
    result={"cfg":{row["id"]:cfg(row["source"],policy) for row in doc["cfg"]},"cases":{}}
    for case in doc["cases"]:
        touched=sorted(case["touched"])
        direct=sorted(n for n in crates if set(touched)&set(crates[n]["needs"]) and n not in touched)
        passes=[]
        if case["mode"]!="touched":
            plugin=lambda n: workspace(n)!=doc["rootManifest"]
            for family in ("tests","wasm"):
                keep=(lambda n: plugin(n)) if family=="tests" else (lambda n: plugin(n) or cfg(crates[n]["source"],policy)["wasm"])
                one=[n for n in touched if keep(n)];two=[n for n in direct if keep(n)]
                if one or two: passes.append({"family":family,"touched":one,"dependents":two})
        groups=[]
        for p in passes:
            for part in (p["touched"],p["dependents"]):
                for space in sorted({workspace(n) for n in part}):
                    members=[n for n in part if workspace(n)==space]
                    for at in range(0,len(members),doc["groupCrates"]):
                        groups.append({"family":p["family"],"workspace":space,"crates":members[at:at+doc["groupCrates"]]})
        result["cases"][case["id"]]={"passes":passes,"groups":groups}
    print(json.dumps(result))
main()
