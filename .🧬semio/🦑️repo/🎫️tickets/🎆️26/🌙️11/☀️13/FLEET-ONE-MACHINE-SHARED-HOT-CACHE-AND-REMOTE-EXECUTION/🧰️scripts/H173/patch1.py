"""H173 patch 1 on SP/H173/stage: status key `retained` (the key `retention` is the staleness sweep), held blobs count once, zero-relief entries are not taken, successor opens with a complete index, continuous pin adoption."""
import json,re,sys
S="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H173/stage/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/"
def edit(rel,pairs):
    p=S+rel;s=open(p,encoding="utf8").read()
    for a,b in pairs:
        if s.count(a)!=1:sys.exit(f"anchor x{s.count(a)} in {rel}: {a[:70]}")
        s=s.replace(a,b)
    open(p,"w",encoding="utf8").write(s)
SV="🌐️remote-cache/🖥️server/🟦️.ts";ST="🌐️remote-cache/💾️store/🟦️.ts";CO="🌐️remote-cache/🧹️collector/🟦️.ts"
edit(SV,[
 ('retention?:import("../🧾️ledger/🟦️.ts").RemoteCacheRetentionStatusV1;','retained?:import("../🧾️ledger/🟦️.ts").RemoteCacheRetentionStatusV1;'),
 ('...usage.retention===undefined?{}:{retention:usage.retention}','...usage.retained===undefined?{}:{retained:usage.retained}'),
])
edit(ST,[
 ('slotted:number;retention?:RemoteCacheRetentionStatusV1;','slotted:number;retained?:RemoteCacheRetentionStatusV1;'),
 ('blobs:Readonly<{referencedBytes:number|null;boundBytes:number|null;evictedBytes:number;graph:','blobs:Readonly<{referencedBytes:number|null;boundBytes:number|null;evictedBytes:number;heldSharedBytes:number;graph:'),
 ('private retentionStatus():{retention?:RemoteCacheRetentionStatusV1}{','private retentionStatus():{retained?:RemoteCacheRetentionStatusV1}{'),
 ('return {retention:this.ledger.status(','return {retained:this.ledger.status('),
 ('boundBytes:this.lastBound,evictedBytes:this.evictedBlobBytes,graph:{protectedEntries','boundBytes:this.lastBound,evictedBytes:this.evictedBlobBytes,heldSharedBytes:this.heldSharedBytes,graph:{protectedEntries'),
 (' private graphEvicted=0;',' private graphEvicted=0;\n private heldSharedBytes=0;'),
 ('for(const hash of refs)if(!sizes.has(hash))sizes.set(hash,await this.blobSize(hash));','for(const hash of refs)if(!sizes.has(hash)){const size=await this.blobSize(hash);if(held.has(hash)){sizes.set(hash,0);shared+=size;}else sizes.set(hash,size);}'),
 ('const leaving=new Set(plan.map(drop=>drop.key)),enforcing=','const held=await readCasHeldCachedV1(host.root,host.policy,Date.now()).then(row=>row.digests,()=>new Map<string,string>()),leaving=new Set(plan.map(drop=>drop.key)),enforcing='),
 ('rows:RemoteCacheBlobRowV1[]=[],sizes=new Map<string,number>();\n','rows:RemoteCacheBlobRowV1[]=[],sizes=new Map<string,number>();let shared=0;\n'),
 ('this.graphProtected={keys:new Set(result.protectedKeys)','this.heldSharedBytes=shared;this.graphProtected={keys:new Set(result.protectedKeys)'),
 ('import {readCasPinsV1} from "../../🗄️cas/📌️pins/🟦️.ts";','import {readCasPinsV1} from "../../🗄️cas/📌️pins/🟦️.ts";\nimport {readCasHeldCachedV1} from "../../🗄️cas/🫂️holders/🟦️.ts";'),
])
edit(CO,[
 ('for(const row of order){\n  if(after<=target)break;\n','for(const row of order){\n  if(after<=target)break;\n  if(row.refs.every(hash=>sizeOf(hash)===0))continue;\n'),
])
p=S+"🏃️execution/🧬️schema/🌐️remote-cache.json";s=open(p,encoding="utf8").read()
a='"retention": { "description": "Puts of the last window,'
assert s.count(a)==1
s=s.replace(a,'"retained": { "description": "Puts of the last window,')
open(p,"w",encoding="utf8").write(s)
