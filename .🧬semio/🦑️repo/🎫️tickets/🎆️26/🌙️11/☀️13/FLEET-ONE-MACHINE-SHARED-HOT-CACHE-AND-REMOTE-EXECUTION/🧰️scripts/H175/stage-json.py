"""H175: rewrites stage.json of SP/H175/stage: lane, id, title and the sha256 of the live base of every staged file that exists live (a file that is new has no base); the bases of the H173 stage are kept, the bases of files first copied by H175 are the live hash at copy time, checked against the live file now."""
import hashlib,json,os,sys
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad"
os.chdir("/Users/ueli/Documents/semio")
old=json.load(open(SP+"/H173/stage/stage.json"))
tree=SP+"/H175/stage/tree";bases={};created=[]
for d,_,fs in os.walk(tree):
    for f in fs:
        rel=os.path.relpath(os.path.join(d,f),tree)
        if os.path.exists(rel):
            live=hashlib.sha256(open(rel,"rb").read()).hexdigest()
            if rel in old["bases"] and old["bases"][rel]!=live: print("DRIFT",rel)
            bases[rel]=old["bases"].get(rel,live)
        else: created.append(rel)
doc={"version":1,"id":"stage-retention-handover","lane":"H175","title":"Retention law, consistency, ledger, seamless and failure-proof cache hand-over, restart scope (H80 rule for every role, longer wait only for what the cache imports), doctor check and numbers of the remote cache","bases":dict(sorted(bases.items())),"deletes":old.get("deletes",[])}
json.dump(doc,open(SP+"/H175/stage/stage.json","w"),ensure_ascii=False,indent=1)
print(len(bases),"bases",len(created),"new files")
for c in sorted(created):print(" new",c.split("🏗️build/")[-1])
