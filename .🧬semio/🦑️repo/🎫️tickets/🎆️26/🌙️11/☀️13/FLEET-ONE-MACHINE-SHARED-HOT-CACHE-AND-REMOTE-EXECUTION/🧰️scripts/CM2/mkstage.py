import hashlib,json,os,shutil,sys
S="/Users/ueli/semio-wave-sp"
F="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity"
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity"
BASES={
 f"{F}/⚖️law/🟦️.ts":f"{S}/1205/RS62/MM1g-a7/tree/{F}/⚖️law/🟦️.ts",
 f"{F}/🔭️backfill/🧬️schema/🔣️.json":f"{S}/1203/A1R/stage/tree/{F}/🔭️backfill/🧬️schema/🔣️.json",
 f"{L}/⌨️command/🟦️.ts":f"{S}/1205/RS62/JH2b8/tree/{L}/⌨️command/🟦️.ts",
}
root=sys.argv[1]; stage_id=sys.argv[2]; title=sys.argv[3]; AFTER=sys.argv[4].split(",")
assert len(title)<=200 and os.path.realpath(root).startswith(S+"/1205/CM2/")
tree=os.path.join(root,"tree"); bases={}
for dp,dn,fn in os.walk(tree):
    for f in fn:
        if f==".DS_Store": continue
        rel=os.path.relpath(os.path.join(dp,f),tree)
        src=BASES.get(rel)
        if src is None: bases[rel]=None; continue
        data=open(src,"rb").read(); h=hashlib.sha256(data).hexdigest(); bases[rel]=h
        os.makedirs(os.path.join(root,"base"),exist_ok=True)
        tmp=os.path.join(root,"base",h+".tmp"); open(tmp,"wb").write(data); os.replace(tmp,os.path.join(root,"base",h))
assert len(bases)<=20,len(bases)
tmp=os.path.join(root,"stage.json.tmp")
json.dump({"version":1,"id":stage_id,"lane":"CM2","title":title,"bases":dict(sorted(bases.items())),"deletes":[],"after":AFTER},open(tmp,"w"),ensure_ascii=False)
os.replace(tmp,os.path.join(root,"stage.json"))
print(len(bases),"files")
