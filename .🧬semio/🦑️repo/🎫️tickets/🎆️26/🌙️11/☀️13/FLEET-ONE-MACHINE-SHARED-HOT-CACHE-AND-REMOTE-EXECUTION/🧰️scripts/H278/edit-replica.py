"""H278: the replica says a `claimed` event for published and applied paths another live agent claimed. usage: python3 edit-replica.py <replica/🟦️.ts> <replica/🧬️schema/🔣️.json>"""
import sys
code,schema=sys.argv[1:3]
s=open(code,encoding="utf8").read()
def once(text,old,new):
    assert text.count(old)==1,old
    return text.replace(old,new)
s=once(s,'|"blob-repaired"|"error";stage','|"blob-repaired"|"error"|"claimed";stage')
s=once(s,'import {readOthersWantsV1,wantsLimitV1,writeWantsV1} from "./🩹️blobs/🟦️.ts";','import {readOthersWantsV1,wantsLimitV1,writeWantsV1} from "./🩹️blobs/🟦️.ts";\nimport {createReplicaClaimNotifierV1,type ReplicaClaimNotifierV1} from "./🏷️claims/🟦️.ts";')
helper='''const claimNotifiers=new WeakMap<ReplicaV1,ReplicaClaimNotifierV1>();
/** 🏷️ Says a `claimed` event for every published or applied path that another live agent claimed (a published change meets the claims of other machines, an applied change the claims of this machine); the claims are read through a notifier that refreshes at most every few seconds, and nothing here can stop or delay a publication.
 * @see ./🏷️claims/🟦️.ts */
function noteClaimsV1(replica:ReplicaV1,direction:"applied"|"published",paths:readonly string[]):void{
 if(paths.length===0)return;
 try{
  let notifier=claimNotifiers.get(replica);
  if(notifier===undefined){notifier=createReplicaClaimNotifierV1({worktree:replica.settings.worktree,storeRoot:replica.settings.storeRoot,originId:replica.settings.originId,now:replica.settings.now,say:event=>{replica.say(event);}});claimNotifiers.set(replica,notifier);}
  notifier.note(direction,paths);
 }catch{}
}

'''
i=s.index("function noteOnce(replica:ReplicaV1")
doc=s.rfind("/**",0,i)
if doc>=0 and s[doc:i].count("\n")==1:i=doc
s=s[:i]+helper+s[i:]
s=once(s,'replica.hot.noteMany(noted,noted.length,replica.settings.now());','replica.hot.noteMany(noted,noted.length,replica.settings.now());\n noteClaimsV1(replica,"published",noted);')
s=once(s,'replica.hot.noteMany(appliedPaths,applied,replica.settings.now());','replica.hot.noteMany(appliedPaths,applied,replica.settings.now());noteClaimsV1(replica,"applied",appliedPaths);')
open(code,"w",encoding="utf8").write(s)
j=open(schema,encoding="utf8").read()
j=once(j,'"blob-repaired", "error"]','"blob-repaired", "error", "claimed"]')
open(schema,"w",encoding="utf8").write(j)
