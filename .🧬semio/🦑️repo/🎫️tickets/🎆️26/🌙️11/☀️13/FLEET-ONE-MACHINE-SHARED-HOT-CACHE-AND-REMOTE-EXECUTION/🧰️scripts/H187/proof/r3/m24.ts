import{mkdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync}from"node:fs";
import{dirname,join}from"node:path";
import{validateJsonSchemaSubset}from"../../../../../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{nativeImageShardCapBytesV1}from"../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
import schema from"./m27.json"with{type:"json"};

const P=schema.definitions.Policy.const,GIB=2**30;
/** 🏦️ The authored policy of the host cache budget: reserve, share, headroom, shard fill, bucket ages and file names. @see ./🧬️schema/🔣️.json */
export const HOST_BUDGET_POLICY_V1=P;
/** 🗂️ The purposes of the machine (compiler `r`, dependencies `d`, graph `g`, products `p`, tools `t`, nx `n`, diagnostics `o`, leases `l` and the content-addressed store `cas`) with the floor, alignment and rebuild cost each declares. */
export const HOST_BUDGET_PURPOSES_V1=schema.definitions.Purposes.const as Readonly<Record<string,Readonly<{partition:string;floorBytes:number;alignBytes:number;costMillisecondsPerGibibyte:number;imageless?:true}>>>;

export type HostBudgetImageV1=Readonly<{id:string;capacityBytes:number;usedBytes:number;physicalBytes:number;unmappable:boolean}>;
export type HostBudgetPurposeInputV1=Readonly<{name:string;floorBytes:number;alignBytes:number;costMsPerGiB:number;peakBytes:number;imageless:boolean;buckets:readonly number[];images:readonly HostBudgetImageV1[]}>;
export type HostBudgetPolicyInputV1=Readonly<{reserveFloorBytes:number;reserveFractionPercent:number;maxSharePercent:number;headroomNum:number;headroomDen:number;imageCapBytes:number;shardFillNum:number;shardFillDen:number}>;
export type HostBudgetInputV1=Readonly<{host:Readonly<{totalBytes:number;freeBytes:number}>;policy:HostBudgetPolicyInputV1;purposes:readonly HostBudgetPurposeInputV1[]}>;
export type HostBudgetActionV1=Readonly<{kind:"keep"|"grow"|"shrink"|"birth"|"retire"|"quota";purpose:string;image:string;fromBytes:number;toBytes:number}>;
export type HostBudgetPurposePlanV1=Readonly<{name:string;usedBeforeBytes:number;usedAfterBytes:number;commitBytes:number;targetBytes:number;shards:readonly number[]}>;
export type HostBudgetPlanV1=Readonly<{budgetBytes:number;reserveBytes:number;physicalNowBytes:number;unmet:boolean;deficitBytes:number;evictions:readonly Readonly<{purpose:string;bucket:number;bytes:number}>[];purposes:readonly HostBudgetPurposePlanV1[];actions:readonly HostBudgetActionV1[]}>;
export type HostBudgetPlanFileV1=Readonly<{version:1;atMs:number;platform:string;plan:HostBudgetPlanV1}>;
export type HostBudgetLimitsV1=Readonly<{targetBytes:number;imageCapBytes:number;evictBytes:number;cleanupBytes:number}>;

/** 🪣️ The last-use bucket (0 in use, up to 10 minutes; 1 up to 1 hour; 2 up to 6 hours; 3 up to 24 hours; 4 up to 7 days; 5 older) of something last used `ageMilliseconds` ago. Pure and language-agnostic. @see ./🧬️schema/🔣️.json */
export function hostBudgetBucketOfV1(ageMilliseconds:number):number{
 const age=Math.max(0,ageMilliseconds),index=P.bucketBoundsMilliseconds.findIndex(bound=>age<=bound);
 return index<0?P.bucketBoundsMilliseconds.length:index;
}

const ceilDiv=(a:number,b:number):number=>Math.floor((a+b-1)/b),alignUp=(v:number,a:number):number=>ceilDiv(v,a)*a,alignDown=(v:number,a:number):number=>Math.floor(v/a)*a;

/** 🧮️ The one capacity decision of a host: a budget from disk total, free bytes and reserve; oldest-first eviction across purposes weighted by rebuild cost (never the bucket in use, never below a floor); spare room handed to the purposes by their gap to the measured peak; images per purpose sized equally below the fill share of the platform cap (sharding is automatic above it). Pure, deterministic and language-agnostic: the Python oracle beside the tests computes the same plan from the same words.
 * @see ./🧬️schema/🔣️.json */
export function allocateHostBudgetV1(input:HostBudgetInputV1):HostBudgetPlanV1{
 const{host,policy:p}=input,ps=input.purposes,ages=P.bucketAgesMilliseconds;
 const commit=(u:number,q:HostBudgetPurposeInputV1):number=>alignUp(Math.max(q.floorBytes,u+Math.floor(u*p.headroomNum/p.headroomDen)),q.alignBytes);
 const physicalNowBytes=ps.reduce((s,q)=>s+q.images.reduce((t,i)=>t+i.physicalBytes,0),0),reserveBytes=Math.max(p.reserveFloorBytes,Math.floor(host.totalBytes*p.reserveFractionPercent/100)),maxShare=Math.floor(host.totalBytes*p.maxSharePercent/100);
 const budgetBytes=Math.max(0,Math.min(maxShare,physicalNowBytes+host.freeBytes-reserveBytes));
 const used=ps.map(q=>q.buckets.reduce((s,b)=>s+b,0)),usedBefore=used.slice(),rem=ps.map(q=>q.buckets.slice()),total=():number=>ps.reduce((s,q,i)=>s+commit(used[i]!,q),0);
 const candidates:{pi:number;b:number}[]=[];
 ps.forEach((q,pi)=>q.buckets.forEach((_,b)=>{if(b>0)candidates.push({pi,b});}));
 candidates.sort((x,y)=>{
  const left=ages[x.b]!*ps[y.pi]!.costMsPerGiB,right=ages[y.b]!*ps[x.pi]!.costMsPerGiB;
  if(left!==right)return right-left;
  if(ps[x.pi]!.name!==ps[y.pi]!.name)return ps[x.pi]!.name<ps[y.pi]!.name?-1:1;
  return y.b-x.b;
 });
 const evictions:{purpose:string;bucket:number;bytes:number}[]=[];
 for(const c of candidates){
  while(total()>budgetBytes&&rem[c.pi]![c.b]!>0){
   const deficit=total()-budgetBytes,e=Math.min(rem[c.pi]![c.b]!,Math.max(ps[c.pi]!.alignBytes,ceilDiv(deficit*p.headroomDen,p.headroomDen+p.headroomNum)));
   rem[c.pi]![c.b]!-=e;used[c.pi]!-=e;
   const last=evictions[evictions.length-1];
   if(last&&last.purpose===ps[c.pi]!.name&&last.bucket===c.b)last.bytes+=e;else evictions.push({purpose:ps[c.pi]!.name,bucket:c.b,bytes:e});
  }
 }
 const after=total(),unmet=after>budgetBytes,deficitBytes=unmet?after-budgetBytes:0;
 const commits=ps.map((q,i)=>commit(used[i]!,q)),extra=ps.map((q,i)=>Math.max(0,commit(Math.max(q.peakBytes,used[i]!),q)-commits[i]!)),sumExtra=extra.reduce((s,v)=>s+v,0),spare=Math.max(0,budgetBytes-after);
 const targets=ps.map((q,i)=>{
  if(sumExtra===0||spare===0)return commits[i]!;
  const share=sumExtra<=spare?extra[i]!:Math.floor(spare*extra[i]!/sumExtra);
  return commits[i]!+alignDown(Math.min(share,extra[i]!),q.alignBytes);
 });
 const actions:HostBudgetActionV1[]=[],purposes:HostBudgetPurposePlanV1[]=[];
 ps.forEach((q,i)=>{
  if(q.imageless){
   actions.push({kind:"quota",purpose:q.name,image:"-",fromBytes:usedBefore[i]!,toBytes:targets[i]!});
   purposes.push({name:q.name,usedBeforeBytes:usedBefore[i]!,usedAfterBytes:used[i]!,commitBytes:commits[i]!,targetBytes:targets[i]!,shards:[]});
   return;
  }
  const shardCap=alignDown(Math.floor(p.imageCapBytes*p.shardFillNum/p.shardFillDen),q.alignBytes),n=Math.max(1,ceilDiv(targets[i]!,shardCap)),units=targets[i]!/q.alignBytes;
  const shards=Array.from({length:n},(_,k)=>(Math.floor(units/n)+(k<units%n?1:0))*q.alignBytes);
  purposes.push({name:q.name,usedBeforeBytes:usedBefore[i]!,usedAfterBytes:used[i]!,commitBytes:commits[i]!,targetBytes:targets[i]!,shards});
  const images=q.images.slice().sort((a,b)=>a.id<b.id?-1:1),fit=images.filter(image=>image.capacityBytes<=p.imageCapBytes);
  images.filter(image=>image.capacityBytes>p.imageCapBytes).forEach(image=>actions.push({kind:"retire",purpose:q.name,image:image.id,fromBytes:image.capacityBytes,toBytes:0}));
  shards.forEach((s,k)=>{
   const image=fit[k];
   if(!image){actions.push({kind:"birth",purpose:q.name,image:`${q.name}#${k}`,fromBytes:0,toBytes:s});return;}
   if(s>image.capacityBytes)actions.push({kind:"grow",purpose:q.name,image:image.id,fromBytes:image.capacityBytes,toBytes:s});
   else if(image.unmappable&&image.capacityBytes*2>s*3&&image.capacityBytes-s>=2*q.alignBytes)actions.push({kind:"shrink",purpose:q.name,image:image.id,fromBytes:image.capacityBytes,toBytes:s});
   else actions.push({kind:"keep",purpose:q.name,image:image.id,fromBytes:image.capacityBytes,toBytes:image.capacityBytes});
  });
  fit.slice(shards.length).forEach(image=>actions.push({kind:"retire",purpose:q.name,image:image.id,fromBytes:image.capacityBytes,toBytes:0}));
 });
 return{budgetBytes,reserveBytes,physicalNowBytes,unmet,deficitBytes,evictions,purposes,actions};
}

/** 🎚️ What a plan allows one purpose: its target bytes, the hard cap of one image (the largest planned shard; unbounded for a purpose without images or without a plan), the bytes to evict and the part of them one cleanup cycle frees (`evictFractionPercent`, at least one alignment step, at most all). */
export function hostBudgetLimitsV1(plan:HostBudgetPlanV1|undefined,purpose:string):HostBudgetLimitsV1|undefined{
 const row=plan?.purposes.find(entry=>entry.name===purpose);
 if(plan===undefined||row===undefined)return undefined;
 const evictBytes=plan.evictions.filter(entry=>entry.purpose===purpose).reduce((sum,entry)=>sum+entry.bytes,0),align=HOST_BUDGET_PURPOSES_V1[purpose]?.alignBytes??1;
 const cleanupBytes=evictBytes===0?0:Math.min(evictBytes,Math.max(align,alignUp(Math.floor(evictBytes*P.evictFractionPercent/100),align)));
 return Object.freeze({targetBytes:row.targetBytes,imageCapBytes:row.shards.length===0?Infinity:Math.max(...row.shards),evictBytes,cleanupBytes});
}
/** 🧩️ The purpose a partition id (`rust`) or a directory name (`r`) belongs to, `undefined` for any other. */
export function hostBudgetPurposeOfV1(name:string):string|undefined{
 if(name in HOST_BUDGET_PURPOSES_V1)return name;
 return Object.entries(HOST_BUDGET_PURPOSES_V1).find(([,row])=>row.partition===name)?.[0];
}

/** 📍️ The file of the plan: the control storage beside the images (`<images>/c/host-budget.json`), outside every image so a retired image never takes its own limit along. */
export function hostBudgetPlanFileV1(imagesDirectory:string):string{return join(imagesDirectory,...P.directory,P.planFile);}
/** 📍️ The file of the quota of the content-addressed store, beside its role record. */
export function hostBudgetCasFileV1(casRoot:string):string{return join(casRoot,...P.casDirectory,P.planFile);}

const atomic=(file:string,text:string):void=>{
 mkdirSync(dirname(file),{recursive:true});
 const temporary=`${file}.${process.pid}.tmp`;
 try{writeFileSync(temporary,text);renameSync(temporary,file);}finally{rmSync(temporary,{force:true});}
};
const memo=new Map<string,Readonly<{stamp:string;value:unknown}>>();
const readJson=(file:string):unknown=>{
 try{
  const stat=statSync(file),stamp=`${stat.mtimeMs}:${stat.size}`,known=memo.get(file);
  if(known?.stamp===stamp)return known.value;
  if(stat.size>P.maximumPlanBytes)return undefined;
  const value=JSON.parse(readFileSync(file,"utf8"));memo.set(file,{stamp,value});return value;
 }catch{return undefined;}
};

/** 📝️ Publishes the plan of a machine atomically (temporary file, rename). */
export function writeHostBudgetPlanV1(imagesDirectory:string,plan:HostBudgetPlanV1,platform:string,atMs:number):HostBudgetPlanFileV1{
 const file:HostBudgetPlanFileV1={version:1,atMs,platform,plan};
 atomic(hostBudgetPlanFileV1(imagesDirectory),JSON.stringify(file));return file;
}
/** 📖️ The plan the writers of an images directory consult: closed shape, not older than `maximumAgeMilliseconds`; anything else is no plan (a writer without a plan keeps its own bounds, a stale plan never limits). */
export function readHostBudgetPlanV1(imagesDirectory:string,nowMs:number=Date.now()):HostBudgetPlanV1|undefined{
 const value=readJson(hostBudgetPlanFileV1(imagesDirectory));
 if(value===undefined||validateJsonSchemaSubset(schema.definitions.PlanFile,value,schema).length)return undefined;
 const file=value as HostBudgetPlanFileV1;
 return nowMs-file.atMs>P.maximumAgeMilliseconds||file.atMs>nowMs+P.maximumAgeMilliseconds?undefined:file.plan;
}
/** 📝️ Publishes the quota and the reserve of the content-addressed store. */
export function writeHostBudgetCasQuotaV1(casRoot:string,quotaBytes:number,reserveBytes:number,atMs:number):void{
 atomic(hostBudgetCasFileV1(casRoot),JSON.stringify({version:1,atMs,quotaBytes,reserveBytes}));
}
/** 📖️ The quota and reserve the store of a root must keep (same freshness rule as the plan). */
export function readHostBudgetCasQuotaV1(casRoot:string,nowMs:number=Date.now()):Readonly<{quotaBytes:number;reserveBytes:number}>|undefined{
 const value=readJson(hostBudgetCasFileV1(casRoot));
 if(value===undefined||validateJsonSchemaSubset(schema.definitions.CasQuota,value,schema).length)return undefined;
 const row=value as{atMs:number;quotaBytes:number;reserveBytes:number};
 return Math.abs(nowMs-row.atMs)>P.maximumAgeMilliseconds?undefined:{quotaBytes:row.quotaBytes,reserveBytes:row.reserveBytes};
}

/** 🖼️ The largest one image of a purpose may be born or grown with under the plan of an images directory: the largest planned shard, `Infinity` without a (fresh) plan or for another purpose. */
export function hostBudgetImageCapBytesV1(imagesDirectory:string,name:string,nowMs:number=Date.now()):number{
 const purpose=hostBudgetPurposeOfV1(name);
 return purpose===undefined?Infinity:hostBudgetLimitsV1(readHostBudgetPlanV1(imagesDirectory,nowMs),purpose)?.imageCapBytes??Infinity;
}

/** 🌱️ The capacity a new image of a purpose is born with: the largest shard the plan of an images directory gives its purpose, never below `needBytes` (what its writers need) nor the floor of the purpose; without a (fresh) plan exactly that floor. Aligned up to whole MiB; the platform's image cap is the caller's. There is no declared capacity: this is the one place that decides it. */
export function hostBudgetBirthBytesV1(imagesDirectory:string,name:string,needBytes:number,nowMs:number=Date.now()):number{
 const purpose=hostBudgetPurposeOfV1(name),floor=purpose===undefined?0:HOST_BUDGET_PURPOSES_V1[purpose]!.floorBytes,limits=purpose===undefined?undefined:hostBudgetLimitsV1(readHostBudgetPlanV1(imagesDirectory,nowMs),purpose),planned=limits===undefined||limits.imageCapBytes===Infinity?0:limits.imageCapBytes;
 return alignUp(Math.max(needBytes,floor,planned),1048576);
}

export type HostBudgetCensusRowV1=Readonly<{name:string;bytes:number;allocatedBytes:number;capacityBytes?:number;ageBytes?:readonly number[];partial:boolean;top:readonly Readonly<{path:string;bytes:number;allocatedBytes:number}>[]}>;
export type HostBudgetInputOptionsV1=Readonly<{platform:string;totalBytes:number;freeBytes:number;cas?:Readonly<{usedBytes:number}>;shares?:Readonly<Record<string,readonly number[]>>}>;

/** 🧾️ The planner input of a census: per directory name the content (bytes without the backing file), the host allocation of the image (the backing file's allocated bytes, else a factor of the content), the peak (content times a factor, larger when the scan was partial) and the last-use buckets (the census's measured `ageBytes` scaled to the content; else `shares` per purpose, else the policy's unknown-age shares: then the plan names only how many bytes to free). */
export function hostBudgetInputFromCensusV1(rows:readonly HostBudgetCensusRowV1[],options:HostBudgetInputOptionsV1):HostBudgetInputV1{
 const cap=nativeImageShardCapBytesV1(options.platform)||P.fallbackImageCapBytes,purposes:HostBudgetPurposeInputV1[]=[];
 const split=(content:number,shares:readonly number[]):number[]=>{
  const total=shares.reduce((s,v)=>s+v,0),parts=shares.map(v=>Number(BigInt(content)*BigInt(v)/BigInt(total)));
  parts[0]=parts[0]!+content-parts.reduce((s,v)=>s+v,0);return parts;
 };
 const measured=(content:number,ages:readonly number[]|undefined):number[]|undefined=>ages!==undefined&&ages.length===P.bucketAgesMilliseconds.length&&ages.every(v=>Number.isSafeInteger(v)&&v>=0)&&ages.some(v=>v>0)?(ages.reduce((s,v)=>s+v,0)===content?ages.slice():split(content,ages)):undefined;
 for(const row of rows){
  const purpose=HOST_BUDGET_PURPOSES_V1[row.name];
  if(purpose===undefined||purpose.imageless)continue;
  const backing=row.top.find(entry=>entry.path==="fixed.dmg"),content=Math.max(0,row.bytes-(backing?.bytes??0)),capacity=row.capacityBytes??0,oversize=capacity>cap;
  const physical=backing?.allocatedBytes??Math.floor(content*P.physicalFactorPercent/100),peak=Math.floor(content*(row.partial?P.peakPartialFactorPercent:P.peakFactorPercent)/100);
  purposes.push({name:row.name,floorBytes:purpose.floorBytes,alignBytes:purpose.alignBytes,costMsPerGiB:purpose.costMillisecondsPerGibibyte,peakBytes:peak,imageless:false,buckets:measured(content,row.ageBytes)??split(content,options.shares?.[row.name]??P.unknownAgeSharePercents),images:capacity>0?[{id:row.name,capacityBytes:capacity,usedBytes:content,physicalBytes:physical,unmappable:!oversize}]:[]});
 }
 if(options.cas!==undefined){
  const purpose=HOST_BUDGET_PURPOSES_V1.cas!,used=options.cas.usedBytes;
  purposes.push({name:"cas",floorBytes:purpose.floorBytes,alignBytes:purpose.alignBytes,costMsPerGiB:purpose.costMillisecondsPerGibibyte,peakBytes:used,imageless:true,buckets:split(used,(options.shares?.cas??P.unknownAgeSharePercents)),images:[]});
 }
 purposes.sort((a,b)=>a.name<b.name?-1:1);
 return{host:{totalBytes:options.totalBytes,freeBytes:options.freeBytes},policy:{reserveFloorBytes:P.reserveFloorBytes,reserveFractionPercent:P.reserveFractionPercent,maxSharePercent:P.maxSharePercent,headroomNum:P.headroomNumerator,headroomDen:P.headroomDenominator,imageCapBytes:cap,shardFillNum:P.shardFillNumerator,shardFillDen:P.shardFillDenominator},purposes};
}

/** 🔁️ One refresh of the machine's plan from a census: plans, publishes the plan beside the images and the quota beside the store (when one is named), and returns the plan. A census without total bytes plans nothing. */
export function refreshHostBudgetV1(input:Readonly<{imagesDirectory:string;casRoot?:string;rows:readonly HostBudgetCensusRowV1[];platform:string;totalBytes:number|null;freeBytes:number|null;casUsedBytes?:number;nowMs:number}>):HostBudgetPlanV1|undefined{
 if(input.totalBytes===null||input.freeBytes===null||!(input.totalBytes>0))return undefined;
 const plan=allocateHostBudgetV1(hostBudgetInputFromCensusV1(input.rows,{platform:input.platform,totalBytes:input.totalBytes,freeBytes:input.freeBytes,...input.casUsedBytes===undefined?{}:{cas:{usedBytes:input.casUsedBytes}}}));
 writeHostBudgetPlanV1(input.imagesDirectory,plan,input.platform,input.nowMs);
 const cas=plan.purposes.find(row=>row.name==="cas");
 if(input.casRoot!==undefined&&cas!==undefined)writeHostBudgetCasQuotaV1(input.casRoot,cas.targetBytes,plan.reserveBytes,input.nowMs);
 return plan;
}

const gib=(bytes:number):string=>(bytes/GIB).toFixed(1);
/** 💬️ The bilingual line of a plan (`plan`) and, when the budget cannot be met, the typed refusal (`short`): one line per language, English first. */
export function hostBudgetLinesV1(plan:HostBudgetPlanV1):readonly string[]{
 const count=(kind:string):number=>plan.actions.filter(action=>action.kind===kind).length,fill=(text:string,values:Readonly<Record<string,string|number>>):string=>text.replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??""));
 const values={budget:gib(plan.budgetBytes),images:plan.purposes.reduce((sum,row)=>sum+row.shards.length,0),evict:gib(plan.evictions.reduce((sum,row)=>sum+row.bytes,0)),grow:count("grow"),shrink:count("shrink"),births:count("birth"),gibibytes:gib(plan.deficitBytes)},texts=schema.definitions.Texts.const;
 const lines=(["en","de"] as const).map(language=>fill(texts.plan[language],values));
 return plan.unmet?[...lines,...(["en","de"] as const).map(language=>fill(texts.short[language],values))]:lines;
}

/** 💬️ The bilingual line that says there is no fresh plan (the census of the machine has not published one yet, or it is older than the plan may be) and that nothing was changed. */
export function hostBudgetNoPlanLinesV1():readonly string[]{
 const texts=schema.definitions.Texts.const;return(["en","de"] as const).map(language=>texts.noPlan[language]);
}
