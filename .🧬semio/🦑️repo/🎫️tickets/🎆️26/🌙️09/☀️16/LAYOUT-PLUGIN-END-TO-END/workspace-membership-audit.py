import os,re,sys
R=os.getcwd();write="--write" in sys.argv
def lst(text,key):
    m=re.search(r"(?m)^"+key+r"\s*=\s*\[(.*?)\n\]",text,re.S)
    return (re.findall(r'"([^"]+)"',m.group(1)),m) if m else ([],None)
fw_p="🧰️framework/Cargo.toml";root_p="Cargo.toml"
fw=open(fw_p,encoding="utf-8").read();root=open(root_p,encoding="utf-8").read()
fwm,_=lst(fw,"members");fwx,_=lst(fw,"exclude");rm,_=lst(root,"members")
fwm_set=set(fwm);rm_set=set(rm);fix_fw=[];fix_root=[]
for rel in sorted(set(fwm)|set(fwx)|{p[len("🧰️framework/"):] for p in rm if p.startswith("🧰️framework/")}):
    if "*" in rel: continue
    man=os.path.join("🧰️framework",rel,"Cargo.toml")
    if not os.path.exists(man): 
        if rel in fwm_set: print("MISSING-MANIFEST fw member",rel)
        continue
    t=open(man,encoding="utf-8").read()
    m=re.search(r'(?m)^workspace\s*=\s*"([^"]+)"',t)
    target=os.path.normpath(os.path.join(os.path.dirname(man),m.group(1))) if m else "🧰️framework"
    full="🧰️framework/"+rel
    if target==".":
        if rel in fwm_set: fix_fw.append(rel)
        if full not in rm_set: fix_root.append(full)
    elif target=="🧰️framework":
        if rel not in fwm_set and rel in fwx: print("EXCLUDED-BUT-FW-OWNED",rel)
        if full in rm_set: print("ROOT-LISTS-FW-OWNED",full)
for p in rm:
    if not os.path.exists(os.path.join(p,"Cargo.toml")): print("MISSING-MANIFEST root member",p)
print("remove from framework members:",len(fix_fw));[print("  ",x) for x in fix_fw]
print("add to root members:",len(fix_root));[print("  ",x) for x in fix_root]
if write and (fix_fw or fix_root):
    fw=open(fw_p,encoding="utf-8").read();a=fw.index("members = [");b=fw.index("\n]",a);seg=fw[a:b]
    for x in fix_fw: seg=seg.replace('    "'+x+'",\n',"",1)
    open(fw_p,"w",encoding="utf-8").write(fw[:a]+seg+fw[b:])
    root=open(root_p,encoding="utf-8").read();a=root.index("members = [");b=root.index("\n]",a)
    root=root[:b]+"".join('\n    "'+x+'",' for x in fix_root)+root[b:]
    open(root_p,"w",encoding="utf-8").write(root);print("written")
