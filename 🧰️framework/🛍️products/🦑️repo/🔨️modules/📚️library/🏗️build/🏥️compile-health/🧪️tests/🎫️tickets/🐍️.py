import json,re,sys
"""🩹 Independent recomputation of the compile health ticket rules from the language-agnostic fixture: the slug walks the title rune by rune with explicit word-boundary flags, the first errors are filtered with plain loops over parsed cargo messages, and the ticket plan is a lookup table from (status, ticket state) to action."""
def slug(title):
    out=[];runes=list(title);gap=False
    for i,c in enumerate(runes):
        if i>0 and "A"<=c<="Z":
            p=runes[i-1];n=runes[i+1] if i+1<len(runes) else ""
            if "a"<=p<="z" or ("A"<=p<="Z" and "a"<=n<="z"):
                if not gap:out.append("-")
                gap=True
        u=c.upper()
        u=u if len(u)==1 else c
        if "A"<=u<="Z" or "0"<=u<="9":out.append(u);gap=False
        elif not gap:out.append("-");gap=True
    return "".join(out).strip("-")
def key(crate,family,families):
    words=" ".join(w[0].upper()+w[1:] for w in re.split(r"[-_]+",crate) if w)
    title="Repair "+words+" "+families.get(family,family[0].upper()+family[1:]+" Build")
    return {"crate":crate,"family":family,"title":title,"slug":slug(title)}
def crate_of(package_id):
    head,_,tail=package_id.partition("#")
    if not _:return package_id.split(" ")[0]
    if "@" in tail and tail.index("@")>0:return tail[:tail.index("@")]
    return head.rstrip("/").rsplit("/",1)[-1]
def details(case):
    found={};first=None
    for line in case["lines"]:
        try:row=json.loads(line)
        except ValueError:continue
        message=row.get("message") or {}
        if row.get("reason")!="compiler-message" or message.get("level")!="error" or message.get("message","").startswith("aborting due to"):continue
        name=crate_of(row["package_id"]);items=found.setdefault(name,[])
        if len(items)>=case["errorsPerCrate"]:continue
        spans=message.get("spans") or [];primary=[s for s in spans if s.get("is_primary")] or spans
        item={"message":message["message"]}
        if message.get("code"):item["code"]=message["code"]["code"]
        if primary:
            path=primary[0]["file_name"]
            for prefix in case["strip"]:
                if path.startswith(prefix+"/"):path=path[len(prefix)+1:];break
            item["file"]=path;item["line"]=primary[0]["line_start"]
        target=row.get("target") or {}
        if target.get("kind"):item["target"]=target["kind"][0]+(":"+target["name"] if "name" in target else "")
        rendered=message.get("rendered") or message["message"]
        for prefix in case["strip"]:rendered=rendered.replace(prefix+"/","")
        if first is None:first=rendered.rstrip()
        items.append(item)
    return found,first
TABLE={("broken",None):"open",("broken",True):"update",("broken",False):"reopen",("ok",True):"close"}
def plan(case):
    actions=[]
    for crate,status in case["facts"]:
        s=crate.upper();state=case["tickets"].get(s)
        kind=TABLE.get((status,state))
        if kind and status!="blocked":actions.append([kind,s])
    return actions
def main():
    doc=json.load(open(sys.argv[1],encoding="utf-8"))
    found,first=details(doc["cargo"])
    print(json.dumps({"slugs":[slug(c["title"]) for c in doc["slugs"]],"keys":[key(c["crate"],c["family"],doc["families"]) for c in doc["keys"]],"details":found,"renderedFirst":first,"plans":{c["id"]:plan(c) for c in doc["plans"]}},ensure_ascii=False))
main()
