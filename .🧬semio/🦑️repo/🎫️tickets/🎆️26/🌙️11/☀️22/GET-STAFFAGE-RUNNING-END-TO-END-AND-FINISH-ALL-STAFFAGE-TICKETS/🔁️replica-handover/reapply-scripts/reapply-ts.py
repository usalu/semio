p=__import__("os").environ.get("SEMIO_ROOT",__import__("os").environ.get("SEMIO_ROOT","/Users/ueli/Documents/semio")+"")+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts"
s=open(p,encoding="utf8").read()
a="   if(!revert&&entry.kind!==\"link\"&&item.sha256!==undefined&&current?.operation===\"put\"&&item.sha256!==current.sha256&&(echoRecords.get(replica)"
new='''   const headRow=replica.manifest.get(entry.path);
   if(!revert&&entry.kind!=="link"&&item.sha256!==undefined&&headRow?.operation==="put"&&!entry.path.startsWith(".git/")&&!entry.path.startsWith(".cache/f/")&&unprovenRevertIsStaleV1(headRow.sha256,item.sha256,item.published===true,current===undefined?null:{mtimeMs:current.mtimeMs??0,seenMs:current.seenMs??null},entry.mtimeMs)){
    updates.push([entry.path,{...plain(headRow),mtimeMs:entry.mtimeMs,bytes:item.bytes!,seenMs},false]);touched++;
    staleActs.push([entry.path,item.sha256,headRow.hlc]);return;
   }
'''
if "unprovenRevertIsStaleV1(headRow" in s: print("already")
else:
    assert s.count(a)==1
    s=s.replace(a,new+a)
    s=s.replace("import {breachAuthorityVerdictV1,","import {unprovenRevertIsStaleV1,breachAuthorityVerdictV1,",1)
    open(p,"w",encoding="utf8").write(s);print("applied")
