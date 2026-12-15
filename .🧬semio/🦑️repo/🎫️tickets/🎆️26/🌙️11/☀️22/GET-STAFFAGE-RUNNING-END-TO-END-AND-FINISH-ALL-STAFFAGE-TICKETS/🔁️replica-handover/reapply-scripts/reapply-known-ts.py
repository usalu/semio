B=__import__("os").environ.get("SEMIO_ROOT","/Users/ueli/Documents/semio")+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/"
def ensure(path,items):
    s=open(B+path,encoding="utf8").read()
    for name,marker,old,new in items:
        if marker in s: print("already",name); continue
        assert s.count(old)==1,(name,s.count(old))
        s=s.replace(old,new,1); print("applied",name)
    open(B+path,"w",encoding="utf8").write(s)
helper='/** 🧬️ The content hash of every put some event of any origin in the store carries, per state of the cursors (twin of `stored_shas`): a blob without an event is the unpublished bytes of a daemon that died between staging and publishing, not content of others. */\nconst shaHistory=new WeakMap<ReplicaV1,{key:string;shas:Set<string>}>();\nexport async function storedShasV1(replica:ReplicaV1):Promise<Set<string>>{\n const key=JSON.stringify(replica.cursors),held=shaHistory.get(replica);\n if(held?.key===key)return held.shas;\n const {storeRoot}=replica.settings,shas=new Set<string>();\n for(const origin of await listOriginsV1(storeRoot)){\n  let from:{segment:number;bytes:number}={segment:0,bytes:0};\n  for(;;){\n   const spans=await readEventSpansV1(storeRoot,origin,from,undefined,undefined,5000).catch(()=>undefined);\n   if(spans===undefined||spans.events.length===0)break;\n   for(const event of spans.events)if(event.operation==="put"&&event.sha256!==undefined)shas.add(event.sha256);\n   if(spans.cursor.segment===from.segment&&spans.cursor.bytes===from.bytes)break;\n   from=spans.cursor;\n  }\n }\n shaHistory.set(replica,{key,shas});\n return shas;\n}\n\n'

MAT="🛬️materialise/🟦️.ts"
doc="/** 🛡️ Whether the local file at `target` may be replaced by the inbound put"
s=open(B+MAT,encoding="utf8").read()
if "export async function storedShasV1(" not in s:
    assert s.count(doc)==1
    s=s.replace(doc,helper+"\n"+doc,1);print("applied helper")
else:print("already helper")
open(B+MAT,"w",encoding="utf8").write(s)
tiers_old="baseGuardVerdictV1,type EchoRecordV1}"
tiers_new="baseGuardVerdictV1,incomingFateV1,type EchoRecordV1}"
jo2="largeBlobBytesV1,parseHlcV1,repairBlobV1"
jn2="largeBlobBytesV1,listOriginsV1,parseHlcV1,readEventSpansV1,repairBlobV1"
po="published=replacedByHeadV1(replica,path,local)||existsSync(blobPathV1(replica.settings.storeRoot,local));"
pn="published=(replacedByHeadV1(replica,path,local)||existsSync(blobPathV1(replica.settings.storeRoot,local)))&&(applied!==null||(await storedShasV1(replica)).has(local));"
fo="""   }else lose=await differs(target,here,known)&&!(known===undefined&&entry.operation==="put"&&here.isFile()&&replacedByHeadV1(replica,path,(await hashFileV1(target)).sha256));
   if(lose&&entry.operation==="put"&&here!==undefined&&looseObjectIdV1(path)!==undefined)lose=false;
   if(lose&&entry.operation==="put"&&here!==undefined&&await replacesLocalV1(replica,target,here,path,entry,known)){lose=false;older=true;}
"""
fn="""   }else{
    const differing=await differs(target,here,known),baseCopy=differing&&known===undefined&&entry.operation==="put"&&here.isFile()&&replacedByHeadV1(replica,path,(await hashFileV1(target)).sha256),object=entry.operation==="put"&&looseObjectIdV1(path)!==undefined;
    const aged=differing&&!baseCopy&&!object&&entry.operation==="put"&&here!==undefined&&await replacesLocalV1(replica,target,here,path,entry,known);
    const fate=incomingFateV1(differing,false,baseCopy||object,aged);
    lose=fate==="merge-or-hold";older=fate==="lost-apply"||(fate==="apply"&&differing&&known===undefined&&baseCopy===true&&!object);
   }
"""
import re
cur=open(B+MAT,encoding="utf8").read()
m=re.search(r"import \{([^}]*)\} from \"\.\./\.\./🎣️tiers/🟦️\.ts\";",cur)
assert m,"tiers import not found"
if "incomingFateV1" not in m.group(1):
    cur=cur[:m.start(1)]+"incomingFateV1,"+m.group(1)+cur[m.end(1):];open(B+MAT,"w",encoding="utf8").write(cur);print("applied tiers import incomingFateV1")
else:print("already tiers import incomingFateV1")
ensure(MAT,[("journal imports","listOriginsV1,parseHlcV1,readEventSpansV1",jo2,jn2),("published needs events","applied!==null||(await storedShasV1",po,pn),("fate wiring","const fate=incomingFateV1(",fo,fn)])
anchor='export {tendConflictsV1,tendBlobsV1} from "./🛬️materialise/🟦️.ts";\n'
ensure("🟦️.ts",[("import in replica","import {storedShasV1} from",anchor,anchor+'import {storedShasV1} from "./🛬️materialise/🟦️.ts";\n')])
proven='''/** 🧬️ Whether the bytes are content of others: they were in the store before this stage, this process did not stage them and an event of the store carries them. */
async function publishedProvenV1(replica:ReplicaV1,sha256:string,created:boolean):Promise<boolean>{
 return publishedByOthersV1(replica,sha256,created)&&(await storedShasV1(replica)).has(sha256);
}

'''
hist_doc_start="/** 📜️ Whether an event of any origin in the store put exactly"
ensure("🟦️.ts",[("fn publishedProvenV1","async function publishedProvenV1(",hist_doc_start,proven+hist_doc_start)])
