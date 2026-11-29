"""H212: restages H199/stage-2 on SP/H212/stage-H92 into SP/H212/stage-2 (three-way: old H92 file, stage-2 file, new H92 file). usage: restage2.py"""
import hashlib,json,os,shutil,subprocess
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad"
R="/Users/ueli/Documents/semio"
S=SP+"/H212/stage-2"
if os.path.exists(S): shutil.rmtree(S)
shutil.copytree(SP+"/H199/stage-2",S)
sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest()
d=json.load(open(S+"/stage.json",encoding="utf8"))
d["after"]=["h92-affected"]
bad=0
for p,old in d["bases"].items():
    new=SP+"/H212/stage-H92/tree/"+p; oldp=SP+"/H199/stage-H92/tree/"+p; cur=S+"/tree/"+p
    if os.path.exists(new):
        if old is not None and sha(oldp)!=old: print("base is not the old H92 file:",p)
        if sha(oldp)!=sha(new):
            if p.endswith("🎯️affected/🟦️.ts"):
                print("take stage-2's own affected module (it replaces the one of H92)");d["bases"][p]=sha(new);continue
            rc=subprocess.run(["git","merge-file",cur,oldp,new]).returncode
            print("merge",rc,p[-70:]); bad+=rc
        d["bases"][p]=sha(new)
    else:
        if old is not None and sha(R+"/"+p)!=old: print("live drift:",p)
        d["bases"][p]=sha(R+"/"+p) if os.path.exists(R+"/"+p) else None
door=S+"/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🟦️.ts"
a='alias=rules.aliases.find(row=>typedArgs[0]===row.command),args=alias===undefined?typedArgs:[alias.operation,...alias.insert.filter(flag=>!typedArgs.includes(flag)),...typedArgs.slice(1)]'
b='lead=typedArgs[0]==="repo"?1:0,alias=rules.aliases.find(row=>typedArgs[lead]===row.command),args=alias===undefined?typedArgs:[...typedArgs.slice(0,lead),alias.operation,...alias.insert.filter(flag=>!typedArgs.includes(flag)),...typedArgs.slice(lead+1)]'
x=open(door,encoding="utf8").read();assert x.count(a)==1;open(door,"w",encoding="utf8").write(x.replace(a,b))
d["title"]="File-first repo test and member arguments: door alias repo test <path>... = test-file --affected, MCP test takes files, directory arguments select declared tests; lands after H92 (H212)"
json.dump(d,open(S+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=2)
print("conflicts",bad)
