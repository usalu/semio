"""H170: builds the stage tree from the live files by exact-anchor replacement (every anchor must occur exactly once). Usage: python3 patch.py"""
import os,shutil,sys
ROOT="/Users/ueli/Documents/semio"
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H170/stage/tree"
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
R=B+"/🌐️remote-cache"
def edit(rel,pairs,live=True):
    src=os.path.join(ROOT,rel);dst=os.path.join(SP,rel);os.makedirs(os.path.dirname(dst),exist_ok=True)
    text=open(src,encoding="utf8").read()
    for old,new in pairs:
        n=text.count(old)
        if n!=1:sys.exit(f"anchor x{n} in {rel}: {old[:90]}")
        text=text.replace(old,new)
    open(dst,"w",encoding="utf8").write(text)
edit(R+"/🧹️collector/🟦️.ts",[
("now:number;need?:number;reserved?:number}>;","now:number;need?:number;reserved?:number;minimumAgeMilliseconds?:number}>;"),
("if(claimed||young)guarded.add(row.key);","if(claimed||young||(stored!==undefined&&bounds.minimumAgeMilliseconds!==undefined&&bounds.now-stored<bounds.minimumAgeMilliseconds))guarded.add(row.key);"),
("keys:readonly string[];protectedKeys:readonly string[];protectedBytes:number}>;","keys:readonly string[];protectedKeys:readonly string[];protectedBytes:number;blocked:boolean}>;"),
("if(before<=bound)return {before,after:before,keys:[],protectedKeys,protectedBytes};","if(before<=bound)return {before,after:before,keys:[],protectedKeys,protectedBytes,blocked:false};"),
("return {before,after,keys,protectedKeys,protectedBytes};","return {before,after,keys,protectedKeys,protectedBytes,blocked:after>bound};"),
])
edit(R+"/💾️store/🟦️.ts",[
('import {parseRemoteCacheActionResultV1} from "../🔬️action-result/🟦️.ts";','import {parseRemoteCacheActionResultV1} from "../🔬️action-result/🟦️.ts";\nimport {RemoteCacheLedgerV1,type RemoteCacheRetentionStatusV1} from "../🧾️ledger/🟦️.ts";\nimport {readCasPinsV1} from "../../🗄️cas/📌️pins/🟦️.ts";'),
('"too-large"|"capacity"|"unavailable"|"aborted";','"too-large"|"capacity"|"unavailable"|"aborted"|"retention-full";\n\n/** 🛡️ The retention law of one store: no entry younger than `minimumAgeMilliseconds` is ever dropped for the budget (a put is refused with the typed outcome `retention-full` when only young entries remain), the budget is derived from the measured put volume over `targetHours`, `consistencyBatch` entries per collection are checked for blobs that left the host store and every drop is logged until the drop log reaches `dropLogBytes`.\n * @see ../🧾️ledger/🟦️.ts */\nexport type RemoteCacheRetentionOptionsV1=Readonly<{minimumAgeMilliseconds:number;targetHours:number;consistencyBatch:number;dropLogBytes:number}>;'),
("graceMilliseconds?:number;claimed?:(namespace:string","graceMilliseconds?:number;retention?:RemoteCacheRetentionOptionsV1;claimed?:(namespace:string"),
("slotted:number;evictedEntries:number;","slotted:number;retention?:RemoteCacheRetentionStatusV1;evictedEntries:number;"),
(" private clock=0;"," private clock=0;\n private readonly ledger:RemoteCacheLedgerV1|undefined;\n private scanned=false;\n private blockedYoung=false;\n private cursor=0;\n private adopted:ReadonlySet<string>=new Set();\n private readonly fresh=new Set<string>();\n private pinTimer:ReturnType<typeof setTimeout>|undefined;\n private originOf:((namespace:string,kind:string,key:string)=>string|undefined)|undefined;"),
("private constructor(options:RemoteCacheStoreOptionsV1){this.options=options;}","private constructor(options:RemoteCacheStoreOptionsV1){this.options=options;this.ledger=options.retention===undefined?undefined:new RemoteCacheLedgerV1({clock:()=>Date.now()});}"),
("  await mkdir(store.temporary,{recursive:true});\n","  await mkdir(store.temporary,{recursive:true});\n  if(store.ledger)try{store.ledger.restore(JSON.parse(await readFile(join(store.root,\".retention\",\"ledger.json\"),\"utf8\")));}catch{}\n  if(options.host&&options.retention)try{const mine=`remote-cache-live-${process.pid}`,held=[...(await readCasPinsV1(options.host.root,Date.now())).entries()].filter(([,holder])=>holder.startsWith(\"remote-cache-live-\")&&holder!==mine).map(([hash])=>hash);store.adopted=new Set(held);if(held.length>0)await options.host.pin(mine,held,3600000);}catch{}\n"),
("if(!this.index.has(key))this.born.delete(key);\n  await this.collect();","if(!this.index.has(key))this.born.delete(key);\n  this.scanned=true;\n  await this.collect();"),
("slotted:this.slots.size,evictedEntries","slotted:this.slots.size,...this.retentionStatus(),evictedEntries"),
(" /** 📊️ Reports the current fill. */",
""" /** 🔌️ Names where the origin of an entry comes from (the provenance of the server), so a drop row says who put what was dropped. */
 useOrigins(originOf:(namespace:string,kind:string,key:string)=>string|undefined):void{this.originOf=originOf;}

 /** 📐️ The bytes the retention target needs: the measured put volume of the window per hour times the target hours (0 without a retention law or measurement). */
 retentionNeedBytes():number{const retention=this.options.retention;return retention===undefined||this.ledger===undefined?0:this.ledger.status({present:0,minimumAgeSeconds:0,targetHours:retention.targetHours,boundBytes:null}).needBytes;}
 private retentionStatus():{retention?:RemoteCacheRetentionStatusV1}{
  const retention=this.options.retention;if(retention===undefined||this.ledger===undefined)return {};
  const since=Date.now()-86400000;let present=0;for(const meta of this.slots.values())if(meta.storedAt>=since)present++;
  return {retention:this.ledger.status({present,minimumAgeSeconds:Math.floor(retention.minimumAgeMilliseconds/1000),targetHours:retention.targetHours,boundBytes:this.lastBound})};
 }

 /** 🔎️ Checks every action result for blobs that left the host store and, with `repair`, drops each one (nothing but the entry goes: its blobs are gone already); answers how many results were checked and which were dangling. */
 async verifyConsistency(repair:boolean,signal?:AbortSignal):Promise<Readonly<{checked:number;dangling:readonly string[];repaired:number}>>{
  const host=this.options.host,dangling:string[]=[];let checked=0,repaired=0;
  if(host===undefined)return {checked,dangling,repaired};
  for(const key of [...this.index.keys()]){
   if(key.split("/")[1]!=="ac")continue;
   signal?.throwIfAborted();checked++;
   const refs=await this.entryRefs(key);
   if(refs.length>0&&!(await host.has([...refs])).every(Boolean))dangling.push(key);
  }
  if(repair)for(const key of dangling){const[namespace,,,name]=key.split("/");await this.remove(namespace!,"ac",name!);repaired++;}
  return {checked,dangling,repaired};
 }

 /** 📊️ Reports the current fill. */"""),
("const now=Date.now(),judged=await this.judge(now),staleness=this.options.staleness;","const now=Date.now(),judged=await this.judge(now),staleness=this.options.staleness,dangling=await this.findDangling();"),
("now,need,reserved:this.reserved},new Set(),{metas:this.slots","now,need,reserved:this.reserved,...this.options.retention===undefined?{}:{minimumAgeMilliseconds:this.options.retention.minimumAgeMilliseconds}},dangling,{metas:this.slots"),
("graphRows:Record<string,unknown>[]=[],reasons:Record<string,number>={};","graphRows:Record<string,unknown>[]=[],dropRows:Record<string,unknown>[]=[],reasons:Record<string,number>={};"),
("reasons[drop.reason]=(reasons[drop.reason]??0)+1;","reasons[drop.reason]=(reasons[drop.reason]??0)+1;\n    if(this.ledger){const[namespace,kind,,name]=drop.key.split(\"/\");dropRows.push(this.ledger.drop({key:drop.key,reason:drop.reason,origin:this.originOf?.(namespace!,kind!,name!),storedAt:meta?.storedAt,accessed:row?.accessed,bytes:drop.size}));}"),
("boundBytes:this.lastBound},...graphRows]);","boundBytes:this.lastBound},...graphRows,...dropRows]);"),
("   if(removedEntries){this.evictedEntries+=removedEntries;","   await this.saveLedger();\n   if(removedEntries){this.evictedEntries+=removedEntries;"),
("if((await stat(log).catch(()=>undefined))?.size!>5*1048576)await rename(log,log+\".1\");\n   await appendFile(log,rows.map","if((await stat(log).catch(()=>undefined))?.size!>(this.options.retention?.dropLogBytes??5*1048576))await rename(log,log+\".1\");\n   await appendFile(log,rows.map"),
("this.referencedBlobBytes=null;return [];}","this.referencedBlobBytes=null;this.blockedYoung=false;return [];}"),
("<this.grace,...slotted?","<Math.max(this.grace,this.options.retention?.minimumAgeMilliseconds??0),...slotted?"),
("  this.referencedBlobBytes=result.after;\n","  this.referencedBlobBytes=result.after;this.blockedYoung=this.options.retention!==undefined&&result.blocked;\n"),
("  const declared=input.declaredLength;\n  if(kind===\"cas\"&&this.options.host){","  const declared=input.declaredLength;\n  if(this.blockedYoung&&kind!==REMOTE_CACHE_KINDS_V1.nx&&!(await this.has(namespace,kind,key))){this.relieve();return \"retention-full\";}\n  if(kind===\"cas\"&&this.options.host){"),
("{this.admitted+=result.digest?.size??declared??0;this.sizeTrigger();}","{this.admitted+=result.digest?.size??declared??0;this.ledger?.volume(result.digest?.size??declared??0);this.sizeTrigger();}"),
("slotted=input.slot!==undefined&&kind!==\"cas\";","slotted=kind!==\"cas\"&&(input.slot!==undefined||kind===\"ac\"&&this.options.retention!==undefined);"),
("if(outcome===\"created\"||outcome===\"replaced\")this.born.set(relative,Date.now());","if(outcome===\"created\"||outcome===\"replaced\"){this.born.set(relative,Date.now());if(kind===\"ac\")this.ledger?.put();}"),
("await this.publish(relative,input.slot!,kind,","await this.publish(relative,input.slot??{slot:key},kind,"),
("try{await writeRemoteCacheMetaV1(this.root,this.temporary,relative,meta);this.slots.set(relative,meta);}","try{await writeRemoteCacheMetaV1(this.root,this.temporary,relative,meta);this.slots.set(relative,meta);for(const hash of meta.refs)this.fresh.add(hash);this.pinSoon();}"),
("const hashes=new Set<string>(),now=Date.now(),declared=this.options.pinBudgetBytes?.()","const hashes=new Set<string>(this.scanned?[]:this.adopted),now=Date.now(),minimum=this.options.retention?.minimumAgeMilliseconds??0,declared=this.options.pinBudgetBytes?.()"),
("live=[...this.slots].filter(([key])=>{const state=this.verdicts?.get(key)?.state;return state!==\"stale\"&&state!==\"unreached\";}).sort((left,right)=>right[1].storedAt-left[1].storedAt);","live=await this.pinCandidates();"),
("   if(budget!==undefined&&pinned>=budget)break;","   if(budget!==undefined&&pinned>=budget&&now-meta.storedAt>=minimum)break;"),
("  await host.pin(`remote-cache-live-${process.pid}`,[...hashes],3600000);return hashes.size;","  for(const hash of this.fresh)hashes.add(hash);\n  await host.pin(`remote-cache-live-${process.pid}`,[...hashes],3600000);if(this.scanned)this.fresh.clear();return hashes.size;"),
(" private async judge(now:number)",""" private async pinCandidates():Promise<readonly (readonly [string,Readonly<{storedAt:number;refs:readonly string[]}>])[]>{
  const rows:(readonly [string,Readonly<{storedAt:number;refs:readonly string[]}>])[]=[...this.slots].filter(([key])=>{const state=this.verdicts?.get(key)?.state;return state!=="stale"&&state!=="unreached";});
  if(this.options.retention!==undefined&&this.scanned)for(const[key,row]of this.index){if(this.slots.has(key)||key.split("/")[1]!=="ac")continue;rows.push([key,{storedAt:row.accessed,refs:await this.entryRefs(key)}]);}
  return rows.sort((left,right)=>right[1].storedAt-left[1].storedAt);
 }
 private pinSoon():void{if(this.pinTimer!==undefined||this.options.host===undefined)return;this.pinTimer=setTimeout(()=>{this.pinTimer=undefined;void this.pinLive().catch(()=>undefined);},15000);this.pinTimer.unref?.();}
 private async findDangling():Promise<ReadonlySet<string>>{
  const host=this.options.host,retention=this.options.retention,found=new Set<string>();
  if(host===undefined||retention===undefined||!this.scanned)return found;
  const keys=[...this.index.keys()].filter(key=>key.split("/")[1]==="ac"),batch=Math.min(keys.length,retention.consistencyBatch);
  for(let at=0;at<batch;at++){
   const key=keys[(this.cursor+at)%keys.length]!,refs=await this.entryRefs(key);
   if(refs.length>0&&!(await host.has([...refs])).every(Boolean))found.add(key);
  }
  this.cursor=keys.length===0?0:(this.cursor+batch)%keys.length;return found;
 }
 private async saveLedger():Promise<void>{
  if(this.ledger===undefined)return;
  try{const directory=join(this.root,".retention");await mkdir(directory,{recursive:true});const temporary=join(directory,`ledger-${process.pid}.tmp`);await writeFile(temporary,JSON.stringify(this.ledger.snapshot()));await rename(temporary,join(directory,"ledger.json"));}catch{}
 }

 private async judge(now:number)"""),
("async close():Promise<void>{await this.collecting.catch(()=>{});","async close():Promise<void>{if(this.pinTimer!==undefined)clearTimeout(this.pinTimer);await this.collecting.catch(()=>{});"),
])
edit(R+"/🖥️server/🟦️.ts",[
('import {RemoteCacheStoreV1,REMOTE_CACHE_KINDS_V1,type RemoteCacheKindV1,','import {RemoteCacheStoreV1,REMOTE_CACHE_KINDS_V1,type RemoteCacheRetentionOptionsV1,type RemoteCacheKindV1,'),
("evicted?:Readonly<{entries:number;bytes:number}>;blobs?:","evicted?:Readonly<{entries:number;bytes:number}>;retention?:import(\"../🧾️ledger/🟦️.ts\").RemoteCacheRetentionStatusV1;blobs?:"),
("evicted:{entries:usage.evictedEntries,bytes:usage.evictedBytes},","evicted:{entries:usage.evictedEntries,bytes:usage.evictedBytes},...usage.retention===undefined?{}:{retention:usage.retention},"),
("    case \"aborted\":return text(499,\"Client closed request\");","    case \"retention-full\":{counter.rejected++;options.onRefusal?.(\"capacity\",\"retention-full\");return text(507,\"Retention full: every stored entry is younger than the minimum age and the budget is used / Aufbewahrung voll: jeder gespeicherte Eintrag ist jünger als das Mindestalter und das Budget ist ausgeschöpft\",{\"retry-after\":\"60\"});}\n    case \"aborted\":return text(499,\"Client closed request\");"),
(" const readResult=async(namespace:string,key:string,method:string,request:Request):Promise<Response>=>{"," if(options.provenance!==undefined)options.store.useOrigins((namespace,kind,key)=>options.provenance!.of(namespace,kind as never,key)?.origin);\n const readResult=async(namespace:string,key:string,method:string,request:Request):Promise<Response>=>{"),
("blobRoom?:RemoteCacheBlobRoomV1;graph?:","blobRoom?:RemoteCacheBlobRoomV1;retention?:RemoteCacheRetentionOptionsV1;graph?:"),
("room?:RemoteCacheBlobRoomV1):Promise<number|undefined>{","room?:RemoteCacheBlobRoomV1,need?:number):Promise<number|undefined>{"),
("share=Math.floor(cap*sharePercent/100);","share=Math.min(cap,Math.max(Math.floor(cap*sharePercent/100),need??0));"),
("options.blobSharePercent,undefined,options.blobRoom),","options.blobSharePercent,undefined,options.blobRoom,(store as RemoteCacheStoreV1|undefined)?.retentionNeedBytes()),"),
("}:{}),maximumBytes:options.maximumBytes,maximumEntryBytes:options.maximumEntryBytes,","}:{}),...options.retention===undefined?{}:{retention:options.retention},maximumBytes:options.maximumBytes,maximumEntryBytes:options.maximumEntryBytes,"),
])
RET="retention:{minimumAgeMilliseconds:policy.retention.minimumAgeSeconds*1000,targetHours:policy.retention.targetHours,consistencyBatch:policy.retention.consistencyBatch,dropLogBytes:policy.retention.dropLogBytes},"
edit(R+"/🏠️hosted/🟦️.ts",[("blobRoom:policy.blobRoom,graph:policy.graph,","blobRoom:policy.blobRoom,"+RET+"graph:policy.graph,")])
edit(B+"/🌐️remote-execution/🛰️sidecar/🗄️cache/🟦️.ts",[("blobRoom:policy.blobRoom,graph:policy.graph,","blobRoom:policy.blobRoom,"+RET+"graph:policy.graph,")])
edit(B+"/🔣️policy.json",[('      "graph": { "sharePercent": 10, "supersedeGraceSeconds": 1800 },','      "retention": { "minimumAgeSeconds": 86400, "targetHours": 48, "consistencyBatch": 4096, "dropLogBytes": 67108864 },\n      "graph": { "sharePercent": 10, "supersedeGraceSeconds": 1800 },')])
SC=B+"/🏃️execution/🧬️schema/🌐️remote-cache.json"
edit(SC,[
('"blobRoom", "graph",','"blobRoom", "retention", "graph",'),
('\n        "graph": {\n','\n        "retention": {\n          "description": "The retention law of the cache server: no entry younger than minimumAgeSeconds is dropped for the budget (a put is refused with 507 retention-full when only young entries remain), the blob bound is raised to the measured put volume of the window times targetHours (never beyond the room the host store can give), consistencyBatch action results per collection are checked for blobs that left the host store (and dropped when they did), and every drop is logged until the drop log has dropLogBytes. / Das Aufbewahrungsgesetz des Cache-Servers: kein Eintrag, der jünger als minimumAgeSeconds ist, wird für das Budget verworfen (ein Put wird mit 507 retention-full abgewiesen, wenn nur junge Einträge bleiben), die Blob-Grenze steigt auf das gemessene Put-Volumen des Fensters mal targetHours (nie über den Raum, den der Host-Speicher geben kann), je Sammlung werden consistencyBatch Aktionsergebnisse auf Blobs geprüft, die den Host-Speicher verlassen haben (und verworfen), und jeder Abwurf wird protokolliert, bis das Abwurfprotokoll dropLogBytes hat.",\n          "type": "object",\n          "additionalProperties": false,\n          "required": ["minimumAgeSeconds", "targetHours", "consistencyBatch", "dropLogBytes"],\n          "properties": {\n            "minimumAgeSeconds": { "type": "integer", "minimum": 0 },\n            "targetHours": { "type": "integer", "minimum": 1 },\n            "consistencyBatch": { "type": "integer", "minimum": 0 },\n            "dropLogBytes": { "type": "integer", "minimum": 1048576 }\n          }\n        },\n        "graph": {\n'),
('        "blobs": {\n          "description": "The bytes of host store blobs','        "retention": { "description": "Puts of the last window, how many of those entries are still stored, drops by reason, median age at drop, measured put volume and the bytes the retention target needs. / Puts des letzten Fensters, wie viele dieser Einträge noch gespeichert sind, Abwürfe je Grund, mittleres Alter beim Abwurf, gemessenes Put-Volumen und die Bytes, die das Aufbewahrungsziel braucht.", "type": "object" },\n        "blobs": {\n          "description": "The bytes of host store blobs'),
])
print("ok")
