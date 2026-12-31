import {existsSync,readFileSync,readdirSync,statSync,statfsSync} from "node:fs";
import {homedir} from "node:os";
import {dirname,isAbsolute,join,posix,relative,resolve} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {lockCheckV1} from "../../../🏗️build/🚧️limits/🔒️lock/🟦️.ts";
import {modulePathsPreflightV1} from "./module-paths.ts";
import {referenceCheckV1} from "../../../🏗️build/🚧️limits/🔗️references/🟦️.ts";
import {limitsMeasureCrateV1,limitsReadCrateV1} from "../../../🏗️build/🚧️limits/🦀️crates/🟦️.ts";
import limitsPolicy from "../../../🏗️build/🚧️limits/🔣️.json" with {type:"json"};
import policy from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {preflightTextV1} from "./📖️texts/🟦️.ts";

export type PreflightCheckV1="catalog"|"storage"|"graph"|"size"|"source"|"typescript"|"locks";
export type PreflightFindingV1=Readonly<{check:PreflightCheckV1;code:string;severity:"refuse"|"warn";subject:string;detail?:Readonly<Record<string,string>>}>;
export type PreflightReportV1=Readonly<{version:1;variant:string;findings:readonly PreflightFindingV1[];checks:readonly Readonly<{check:PreflightCheckV1;milliseconds:number}>[]}>;
export type PreflightRequestV1=Readonly<{variant:string;renderer:string;profile:"prototype"|"release";cut?:string}>;
/** 💽️ The compiler image the next run writes into and what earlier runs measured there. */
export type PreflightStorageV1=Readonly<{image:string;freeBytes:number;hostFreeBytes:number;stages:readonly Readonly<{stage:string;growthBytes:number}>[];batchBytes:readonly number[]}>;
type PreflightWithheldV1=Readonly<{pluginId:string;descriptor?:string|number;host?:number;reason?:string}>;
/** 🔌️ What a check asks of the repository; tests replace any of it. */
export type PreflightPortsV1=Readonly<{
 withheld(root:string,variant:string):Promise<readonly PreflightWithheldV1[]>;
 storage(root:string):Promise<PreflightStorageV1|undefined>;
 entries(root:string,request:PreflightRequestV1):Promise<readonly string[]>;
 pages(root:string,request:PreflightRequestV1):Promise<readonly Readonly<{entry:string;target:"browser"|"bun"}>[]>;
 link(entry:string,target:"browser"|"bun"):Promise<readonly Readonly<{file:string;reason:string}>[]>;
 lockStatus(manifest:string):Promise<Readonly<{status:"current"|"stale"|"unavailable";reason?:string}>>;
 lockStatic(root:string,manifest:string):boolean;
}>;

const text=(path:string):string|undefined=>{try{return readFileSync(path,"utf8");}catch{return undefined;}};
const toml=(value:string):any=>Bun.TOML.parse(value);
const short=(root:string,path:string):string=>relative(root,path).split("\\").join("/");

/** 🕸️ The manifests a build of `entries` reads: path dependencies and build dependencies, never development dependencies. */
export function preflightClosureV1(root:string,entries:readonly string[]):Readonly<{manifests:readonly string[];absent:readonly Readonly<{manifest:string;from:string}>[]}>{
 const seen=new Set<string>(),absent:{manifest:string;from:string}[]=[],spaces=new Map<string,any>(),todo=entries.map(manifest=>({manifest,from:"start"}));
 const read=(path:string):any=>{const value=text(join(root,path));if(value===undefined)return undefined;try{return toml(value);}catch{return undefined;}};
 const workspaceOf=(manifest:string,document:any):string=>{
  const directory=posix.dirname(manifest);
  if(typeof document.package?.workspace==="string")return posix.join(directory,document.package.workspace,"Cargo.toml");
  for(let folder=directory;;folder=posix.dirname(folder)){const path=posix.join(folder,"Cargo.toml");if(read(path)?.workspace!==undefined)return path;if(folder===".")return "Cargo.toml";}
 };
 while(todo.length){
  const {manifest,from}=todo.pop()!;
  if(seen.has(manifest))continue;
  const document=read(manifest);
  if(document===undefined){absent.push({manifest,from});continue;}
  seen.add(manifest);
  const space=workspaceOf(manifest,document);
  if(!spaces.has(space))spaces.set(space,read(space)?.workspace?.dependencies??{});
  for(const table of [document,...Object.values(document.target??{})] as any[])for(const section of ["dependencies","build-dependencies"])for(const [key,value] of Object.entries(table[section]??{}) as [string,any][]){
   const inherited=value?.workspace===true?spaces.get(space)[key]:undefined,path=value?.path??inherited?.path;
   if(typeof path==="string")todo.push({manifest:posix.join(posix.dirname(value?.path===undefined?space:manifest),path,"Cargo.toml"),from:manifest});
  }
 }
 return {manifests:[...seen].sort(),absent};
}

function graph(root:string):PreflightFindingV1[]{
 const found:PreflightFindingV1[]=[];
 for(const workspace of policy.workspaces){
  if(!existsSync(join(root,workspace)))continue;
  const stale=new Map<string,number>();
  for(const row of lockCheckV1(root,[workspace])){
   if(policy.refusedGraphCodes.includes(row.code))found.push({check:"graph",code:"refused",severity:"refuse",subject:row.file,detail:{reason:row.code,item:row.item}});
   else stale.set(row.code,(stale.get(row.code)??0)+1);
  }
  for(const [reason,count] of stale)found.push({check:"graph",code:"stale",severity:"warn",subject:workspace,detail:{reason,count:String(count)}});
 }
 return found;
}

async function size(root:string,manifests:readonly string[],progress:(line:string)=>void,signal?:AbortSignal):Promise<PreflightFindingV1[]>{
 const found:PreflightFindingV1[]=[];
 for(const [at,manifest] of manifests.entries()){
  signal?.throwIfAborted();
  if(at&&at%200===0)progress(`size ${at}/${manifests.length}`);
  const crate=limitsReadCrateV1(root,manifest);
  if(crate===undefined)continue;
  const closure=await limitsMeasureCrateV1(root,crate,{kinds:["lib","build"]});
  for(const axis of ["files","bytes","lines"] as const){
   const peak=closure?.source[axis];
   if(peak===undefined||peak.value*10000<peak.limit*policy.warnBasisPoints)continue;
   const over=peak.value>peak.limit;
   found.push({check:"size",code:over?"over":"near",severity:over?"refuse":"warn",subject:crate.name,detail:{axis,value:String(peak.value),limit:String(peak.limit)}});
  }
 }
 return found;
}

async function source(root:string,closure:ReturnType<typeof preflightClosureV1>,progress:(line:string)=>void,signal?:AbortSignal):Promise<PreflightFindingV1[]>{
 const found:PreflightFindingV1[]=closure.absent.map(row=>({check:"source",code:"manifest-absent",severity:"refuse",subject:row.manifest,detail:{from:row.from}}));
 const references=referenceCheckV1(root,closure.manifests,{},{...limitsPolicy,references:{...limitsPolicy.references,workspaces:policy.workspaces,maximumDependants:0}},new Map(),true);
 signal?.throwIfAborted();
 for(const row of await modulePathsPreflightV1(root,references.sources,progress,signal,{findings:references.modulePaths}))found.push({check:"source",code:"path-missing",severity:"refuse",subject:`${row.file}:${row.line}`,detail:{item:row.detail.module!}});
 for(const row of references.findings)found.push({check:"source",code:row.code,severity:"refuse",subject:`${row.file}:${row.line}`,detail:{item:row.item,crate:row.detail.crate!}});
 return found;
}

function storage(facts:PreflightStorageV1|undefined):PreflightFindingV1[]{
 if(facts===undefined||!facts.stages.length&&!facts.batchBytes.length)return [{check:"storage",code:"unmeasured",severity:"warn",subject:"compiler image"}];
 const rules=policy.storage,need=Math.max(rules.floorBytes,Math.max(0,...facts.batchBytes)+facts.stages.reduce((sum,row)=>sum+Math.ceil(row.growthBytes*(10000+rules.stageMarginBasisPoints)/10000),0)+rules.floorBytes);
 if(facts.freeBytes>=need)return [];
 const grows=facts.hostFreeBytes-rules.hostReserveBytes>=need-facts.freeBytes,megabytes=(bytes:number)=>String(Math.round(bytes/1048576));
 return [{check:"storage",code:grows?"grows":"short",severity:grows?"warn":"refuse",subject:facts.image,detail:{free:megabytes(facts.freeBytes),need:megabytes(need)}}];
}

async function typescript(root:string,request:PreflightRequestV1,ports:PreflightPortsV1):Promise<PreflightFindingV1[]>{
 const found=new Map<string,PreflightFindingV1>();
 const entries=[...policy.startEntries.map(entry=>({entry,target:"bun" as const})),...await ports.pages(root,request)];
 for(const {entry,target} of entries){
  if(!existsSync(resolve(root,entry)))continue;
  for(const row of await ports.link(resolve(root,entry),target)){
   const subject=isAbsolute(row.file)?short(root,row.file):row.file||entry;
   found.set(subject+" "+row.reason,{check:"typescript",code:"unlinked",severity:"refuse",subject,detail:{reason:row.reason}});
  }
 }
 return [...found.values()];
}

/** 🛫️ Runs every check, each to its end whatever another finds, over the cut when one is named and over the live tree for what a start reads there. */
export async function preflightV1(root:string,request:PreflightRequestV1,ports:PreflightPortsV1=preflightPortsV1,progress:(line:string)=>void=()=>{},only?:readonly PreflightCheckV1[],signal?:AbortSignal):Promise<PreflightReportV1>{
 const tree=request.cut===undefined?root:resolve(request.cut),findings:PreflightFindingV1[]=[],checks:{check:PreflightCheckV1;milliseconds:number}[]=[];
 let closure:ReturnType<typeof preflightClosureV1>|undefined;
 const closed=async()=>closure??=preflightClosureV1(tree,await ports.entries(tree,request));
 const table:Readonly<Record<PreflightCheckV1,()=>Promise<readonly PreflightFindingV1[]>>>={
  catalog:async()=>(await ports.withheld(tree,request.variant)).map((row):PreflightFindingV1=>{
   const base={check:"catalog",severity:"refuse",subject:row.pluginId} as const;
   if(row.reason!==undefined)return {...base,code:"invalid",detail:{reason:row.reason}};
   return {...base,code:"withheld",detail:{descriptor:String(row.descriptor),host:String(row.host)}};
  }),
  storage:async()=>storage(await ports.storage(root)),
  graph:async()=>[...graph(tree),...tree===root?[]:graph(root).map(row=>({...row,subject:"live: "+row.subject}))],
  size:async()=>size(tree,(await closed()).manifests,progress,signal),
  source:async()=>source(tree,await closed(),progress,signal),
  typescript:async()=>typescript(tree,request,ports),
  locks:async()=>locks(tree,(await closed()).manifests,ports),
 };
 for(const check of only??(Object.keys(table) as PreflightCheckV1[])){
  signal?.throwIfAborted();
  progress(check);
  const started=performance.now();
  try{findings.push(...await table[check]());}
  catch(error){signal?.throwIfAborted();findings.push({check,code:"failed",severity:"refuse",subject:check,detail:{reason:String((error as Error)?.message??error).slice(0,400)}});}
  signal?.throwIfAborted();
  checks.push({check,milliseconds:Math.round(performance.now()-started)});
 }
 const report:PreflightReportV1={version:1,variant:request.variant,findings,checks};
 const errors=validateJsonSchemaSubset(schema.definitions.Report,report,schema);
 if(errors.length)throw Error("Closed preflight report required: "+errors.join("; "));
 return report;
}

/** 🖨️ One head line and one line per finding, refusals first. */
export function preflightLinesV1(report:PreflightReportV1,language:"en"|"de"):readonly string[]{
 const refused=report.findings.filter(row=>row.severity==="refuse"),rows=[...refused,...report.findings.filter(row=>row.severity==="warn")];
 return [preflightTextV1(language,"head",{variant:report.variant,refused:refused.length,warned:rows.length-refused.length,seconds:Math.round(report.checks.reduce((sum,row)=>sum+row.milliseconds,0)/1000)}),
  ...rows.map(row=>`  ${preflightTextV1(language,row.severity==="refuse"?"severity.refuse":"severity.warn")} [${row.check}] ${preflightTextV1(language,(row.code==="failed"?"failed":`${row.check}.${row.code}`) as Parameters<typeof preflightTextV1>[1],{...row.detail,subject:row.subject,check:row.check})}`)];
}

/** 🔒️ Names every workspace lock at or above a manifest of the closure that Cargo would have to rewrite, four probes at a time. */
async function locks(root:string,manifests:readonly string[],ports:PreflightPortsV1):Promise<readonly PreflightFindingV1[]>{
 const folders=new Set<string>([""]);
 for(const manifest of manifests)for(let folder=dirname(manifest);folder!=="."&&!folders.has(folder);folder=dirname(folder))folders.add(folder);
 const queue=[...folders].sort().filter(folder=>existsSync(join(root,folder,"Cargo.lock"))&&existsSync(join(root,folder,"Cargo.toml"))),findings:PreflightFindingV1[]=[];
 await Promise.all(Array.from({length:4},async()=>{for(let folder=queue.shift();folder!==undefined;folder=queue.shift()){
  const subject=folder===""?"Cargo.lock":folder+"/Cargo.lock",manifest=join(root,folder,"Cargo.toml");
  const result=await ports.lockStatus(manifest);
  let staticStale=false;
  if(result.status==="unavailable")try{staticStale=ports.lockStatic(root,posix.join(folder,"Cargo.toml"));}catch{}
  if(result.status==="stale"||staticStale)findings.push({check:"locks",code:"stale",severity:"warn",subject});
  if(result.status==="unavailable")findings.push({check:"locks",code:"unavailable",severity:"warn",subject,detail:{reason:result.reason??"Cargo resolver unavailable"}});
 }}));
 return findings.sort((a,b)=>a.subject.localeCompare(b.subject)||a.code.localeCompare(b.code));
}

const ledger=(path:string):any[]=>(text(path)??"").split("\n").flatMap(line=>{try{return [JSON.parse(line)];}catch{return [];}});

/** 📇️ Names the generated plugin catalogue of a tree for the registry reads that need it, unless the caller already chose one. */
async function withCatalogV1(root:string):Promise<void>{
 if(process.env.SEMIO_PLUGIN_CATALOG)return;
 const {retainedPlaygroundCatalogRootV1}=await import("../🎮️playground/🟦️.ts");
 process.env.SEMIO_PLUGIN_CATALOG=await retainedPlaygroundCatalogRootV1(root);
}

/** 🔌️ The ports over the repository of this machine. */
export const preflightPortsV1:PreflightPortsV1={
 async lockStatus(manifest){
  const {spawn}=await import("node:child_process"),{cargoLockStaleOutputV1}=await import("../../../../../../../🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🟦️.ts");
  return new Promise(resolve=>{let output="";const child=spawn("cargo",["update","--workspace","--locked","--offline","--manifest-path",manifest],{stdio:["ignore","pipe","pipe"],env:{...process.env,RUSTC_WRAPPER:""}});for(const stream of [child.stdout,child.stderr])stream.on("data",chunk=>{if(output.length<65536)output+=String(chunk);});child.on("error",error=>resolve({status:"unavailable",reason:error.message.slice(0,400)}));child.on("close",status=>{if(status===0){resolve({status:"current"});return;}if(cargoLockStaleOutputV1(output)){resolve({status:"stale"});return;}const reason=output.split(/\r?\n/u).map(line=>line.trim()).find(line=>/^error(?:\[|:)/u.test(line))??`Cargo exited with status ${status}`;resolve({status:"unavailable",reason:reason.slice(0,400)});});});
 },
 lockStatic(root,manifest){
  return lockCheckV1(root,[manifest]).some(row=>["member","version","dependency","stale","requirement","workspace-dependency"].includes(row.code));
 },
 async withheld(root,variant){
  const {generatePluginRegistryReport}=await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts");
  return generatePluginRegistryReport(root,{staleChannel:"exclude",filterPlaygroundPlugin:variant}).diagnostics.map<PreflightWithheldV1>(row=>{
   if(row.code==="stale-channel")return {pluginId:row.pluginId,descriptor:String(row.descriptorChannel),host:row.hostChannel};
   return {pluginId:row.pluginId,reason:row.code==="invalid-descriptor"?row.detail:`depends on ${row.dependency}`};
  });
 },
 async storage(){
  const lanes=join(homedir(),".l");
  const images=(existsSync(lanes)?readdirSync(lanes):[]).flatMap(checkout=>{const folder=join(lanes,checkout,"x");return (existsSync(folder)?readdirSync(folder):[]).map(name=>join(folder,name,"m"));}).filter(image=>existsSync(join(image,"components","stage-growth.jsonl")));
  const image=images.sort((a,b)=>statSync(join(b,"components","stage-growth.jsonl")).mtimeMs-statSync(join(a,"components","stage-growth.jsonl")).mtimeMs)[0];
  if(image===undefined)return undefined;
  const stages=new Map<string,number>(),batches=new Map<string,number>();
  for(const row of ledger(join(image,"components","stage-growth.jsonl")))stages.set(row.stage,Math.max(stages.get(row.stage)??0,row.growthBytes));
  for(const row of ledger(join(image,"components","storage-growth.jsonl")))batches.set(row.key,row.bytes);
  const free=(path:string)=>{const facts=statfsSync(path);return Number(facts.bavail)*Number(facts.bsize);};
  return {image,freeBytes:free(image),hostFreeBytes:free(homedir()),stages:[...stages].map(([stage,growthBytes])=>({stage,growthBytes})),batchBytes:[...batches.values()]};
 },
 async entries(root,request){
  await withCatalogV1(root);
  const [{preparedRendererRowsV1},{DESCRIPTOR_EMITTER_MANIFEST_V1},{findPluginCargoPathsForIds,resolveRegistryPluginIdsForFilter}]=await Promise.all([
   import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/📋️contract/🟦️.ts"),
   import("../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/📋️contract/🟦️.ts"),
   import("../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts"),
 ]);
  const local=(path:string)=>isAbsolute(path)?short(root,path):path;
  return [...preparedRendererRowsV1(request.variant).map(row=>local(row.manifest)),local(DESCRIPTOR_EMITTER_MANIFEST_V1),...findPluginCargoPathsForIds(root,[...resolveRegistryPluginIdsForFilter(request.variant)]).map(local)];
 },
 async pages(root,request){
  await withCatalogV1(root);
  const [{loadDevContribution},{resolvePlaygroundFilter}]=await Promise.all([import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/📥️loading/🟦️.ts") as Promise<any>,import("../../../../../../💻️os/🔨️modules/🔌️plugin/📦️packages/🦀️rust/🏗️build/📋️plan/🟦️.ts") as Promise<any>]);
  const entry=loadDevContribution?.(root,resolvePlaygroundFilter(request.variant))?.browserEntry;
  return typeof entry==="string"?[{entry,target:"browser" as const}]:[];
 },
 async link(entry,target){
  const result=await Bun.build({entrypoints:[entry],target,throw:false,external:["playwright","playwright-core","chromium-bidi","virtual:*"]});
  return result.success?[]:result.logs.filter(log=>log.level==="error"&&!/node_modules|\.css$/u.test(String(log.position?.file??""))&&!/"[^"]*\?[a-z&=]+"/u.test(log.message)).map(log=>({file:log.position?.file??"",reason:log.message}));
 },
};
