import json,re,sys
"""Independent recomputation of whether a dependant can observe a crate manifest edit, from the language-agnostic fixture: both texts are read line by line (a text with a line that is neither a header, a comment nor `key = value` is unreadable), the dependency tables are set aside, the rest must be equal, and every dependency entry that differs must be a plain path dependency (`path`, optionally `version`) that exists on one side only. The TypeScript code (the repository TOML parser and a canonical comparison) must give the same answers."""
KINDS=("dependencies","dev-dependencies","build-dependencies")
def value(text):
    text=text.strip()
    if text.startswith("{"):
        return {k:re.sub(r"\s+","",v) for k,v in re.findall(r'([\w-]+)\s*=\s*("(?:[^"\\]|\\.)*"|\[[^\]]*\]|[^,}\s]+)',text[1:])}
    return re.sub(r"\s+","",text) if text.startswith("[") else text
def read(text):
    if text is None: return None
    rest={};deps={};section=""
    for raw in text.split("\n"):
        line=raw.strip()
        if not line or line.startswith("#"): continue
        head=re.match(r"^\[+(.+?)\]+$",line)
        if head: section=head.group(1).strip();continue
        if "=" not in line or line.startswith("["): return None
        key,_,rhs=line.partition("=");key=key.strip()
        kind=re.match(r"^(?:target\..+\.)?(dependencies|dev-dependencies|build-dependencies)(?:\.(.+))?$",section)
        if kind and kind.group(2) is None: deps[(section,key)]=value(rhs)
        elif kind: deps.setdefault((section.rsplit("."+kind.group(2),1)[0],kind.group(2)),{})[key]=value(rhs)
        else: rest.setdefault(section,{})[key]=value(rhs)
    return {"rest":{s:r for s,r in rest.items() if r},"deps":deps}
def plain(entry):
    return isinstance(entry,dict) and entry.get("path","").startswith('"') and set(entry)<= {"path","version"}
def observable(before,after):
    one,two=read(before),read(after)
    if one is None or two is None: return True
    if one["rest"]!=two["rest"]: return True
    for key in set(one["deps"])|set(two["deps"]):
        a,b=one["deps"].get(key),two["deps"].get(key)
        if a==b: continue
        if a is not None and b is not None: return True
        if not plain(a if a is not None else b): return True
    return False
doc=json.load(open(sys.argv[1]))
print(json.dumps({row["id"]:observable(row["before"],row["after"]) for row in doc["rows"]}))
