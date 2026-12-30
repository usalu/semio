# ⚖️ Lists the flags, short spellings and aliases that the hand-written command tree and the declaration do not share. Run before the rewrite.
import json,re,pathlib
here=pathlib.Path(__file__).resolve().parent
src=pathlib.Path("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🌳️command-tree/🦀️.rs").read_text()
tree=json.load(open(here/"staged/root.json")); sets=json.load(open(here/"staged/flags.json"))
decl={}
def walk(n,p):
    for x in n:
        q=p+[x["usage"].split()[0]]; decl[" ".join(q)]=x; walk(x.get("children",[]),q)
walk(tree,[])
body=lambda name: src[src.index("{",src.index(f"fn {name}(")):src.index("\n}\n",src.index(f"fn {name}("))]
def flags_in(s):
    out=set(re.findall(r'(?:Flag::\w+|\btext|\bvocabulary)\("([a-z][a-z-]*)"',s))
    for name in re.findall(r'\("([a-z]+)", "Only show',s) if "only_no" in s else []: out|={"only-"+name,"no-"+name}
    if "tree_flags()" in s: out|=flags_in(body("tree_flags"))
    if "stream_flags()" in s: out|=flags_in(body("stream_flags"))
    if "status_flags()" in s: out|=flags_in(body("status_flags"))
    return out
starts=[m for m in re.finditer(r'(root_command\("([^"]+)"\)|child_command\("([^"]+)",\s*"([^"]+)"\)|single_ticket_command\("([^"]+)"|list_command\("([^"]+)")',src)]
for i,m in enumerate(starts):
    path=m[2] or (m[3]+" "+m[4] if m[3] else "ticket "+m[5] if m[5] else m[6]+" list")
    rest=src[m.end():]; end=rest.find(".run(")
    stmt=rest[:end] if end>=0 else ""
    if m[5]: stmt=body("single_ticket_command")
    if i+1<len(starts) and end> starts[i+1].start()-m.end(): stmt=""
    old=flags_in(stmt)
    voc=re.search(r'vocabulary_flags\((\w+), (\w+), (\w+)\)',stmt)
    old_voc=[n for n,v in zip(("llm","effort","client"),voc.groups()) if v=="true"] if voc else []
    if path.startswith("blocker") and "identity(" in stmt: old|={"client","llm","agent","ticket"}; old_voc=["llm","client"]
    node=decl.get(path)
    if node is None: print("undeclared",path); continue
    new={f["name"] for f in node.get("flags",[])}|{f["name"] for s in node.get("flagSets",[]) for f in sets[s]}
    if old!=new: print(path,"missing",sorted(old-new),"extra",sorted(new-old))
    if old_voc!=node.get("vocabulary",[]): print(path,"vocabulary",old_voc,node.get("vocabulary"))
    al=re.findall(r'\.alias\("(\w+)"\)',stmt)
    if al!=node.get("aliases",[]): print(path,"alias",al,node.get("aliases"))
