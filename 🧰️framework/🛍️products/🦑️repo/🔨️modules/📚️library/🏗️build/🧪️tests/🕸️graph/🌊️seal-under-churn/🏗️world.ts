/** 🌍️ The model world of the seal contracts: the real `loadBuildGraphAttemptV1` and the real owner facts memo over a model tree whose files change on a logical clock; with `snapshot` the loader reads a held cut taken at the start (`retake` replaces the cut) while the live tree keeps changing. */
import{discoverOwnerOrderedV1}from"../../../🕸️graph/📥️inference/🔎️owner-discovery/🏭️farm/🟨️.mjs";
import{inertLoadPortsV1}from"../🧩️load-stubs/🟦️.ts";
import{idleChangeTextV1,idleChangeV1}from"../../../🕸️graph/📥️load/💤️idle-change/🟦️.ts";
import{createStringSharingV1}from"../../../🕸️graph/📥️load/🪢️string-sharing/🟦️.ts";
import{askOwnerHalvesV1,ownerQuestionSuffixV1}from"../../../🕸️graph/📥️load/🧩️owner-halves/🟦️.ts";
import{decodeAuthorityObservationsV1,distinctObservationRowsV1,encodeAuthorityObservationsV1}from"../../../👁️observation/🔢️row-table/🟨️.mjs";
import sliceReportSchema from "../../../🧠️memory/📋️slice-report/🧬️schema/🔣️.json" with {type:"json"};
import{createPathRowMatcherV1}from"../../../🕸️graph/📥️inference/📦️project-nodes/♻️taken-memo/🟨️.mjs";
import{readFileSync}from"node:fs";
import{fileURLToPath}from"node:url";
import{posix}from"node:path";
import ts from"typescript";
import{graphInventoryTextV1,graphRetryTextV1,graphSettleTextV1,graphDirtyTextV1,graphVolatileTextV1,membershipChangePathsV1,followedPathsV1,untoleratedFollowedPathsV1}from"../../../🕸️graph/📥️load/🧲️membership-follow/🟦️.ts";
import{followBoundV1,settleInventoryRoundsV1}from"../../../🕸️graph/📥️load/🔁️inventory-rounds/🟦️.ts";
import{createPlanPinV1,planPinDeferredTextV1,planPinRootsV1}from"../../../🕸️graph/📥️load/📌️plan-pin/🟦️.ts";
import{observeOwnerWithRetryV1,ownerWithheldTextV1}from"../../../🕸️graph/📥️load/🛟️owner-isolation/🟦️.ts";
import Ajv from"ajv";
import{createHash}from"node:crypto";
import authoritySchema from"../../../🧬️schema/📥️authority.json";
import retrySchema from"../../../🕸️graph/🔁retry/🧬️schema/🔣️.json";
const pagesV1={admit:()=>undefined,facts:(entry:{facts:unknown})=>entry.facts,release:()=>undefined};

const LOAD=process.env.R151_LOAD_SOURCE??fileURLToPath(new URL("../../../🕸️graph/📥️load/🟦️.ts",import.meta.url));
const RETRY=process.env.R156_RETRY??new URL("../../../🕸️graph/🔁retry/🟨️.mjs",import.meta.url).href,{sealVerdictV1,reportSealV1}=await import(RETRY);
const limits=JSON.parse(readFileSync(process.env.R151_SCHEMA??fileURLToPath(new URL("../../../🕸️graph/🧬️schema/🔣️.json",import.meta.url)),"utf8")) as {definitions:{Limits:{const:Record<string,number>}}};
export const ROUNDS=limits.definitions.Limits.const.repairRounds!;
const source=readFileSync(LOAD,"utf8"),tree=ts.createSourceFile("load.ts",source,ts.ScriptTarget.Latest,true);

const extract=(name:string):string=>{
 const node=tree.statements.find((each):each is ts.FunctionDeclaration=>ts.isFunctionDeclaration(each)&&each.name?.text===name);if(!node)throw Error("Actual function required: "+name);
 const moved=ts.transform(node,[context=>{const visit:ts.Visitor=each=>ts.isPropertyAccessExpression(each)&&ts.isMetaProperty(each.expression)?ts.factory.createStringLiteral("file:///owned/graph.ts"):ts.isMetaProperty(each)?ts.factory.createIdentifier("importMetaV1"):ts.isCallExpression(each)&&each.expression.kind===ts.SyntaxKind.ImportKeyword?ts.factory.createCallExpression(ts.factory.createIdentifier("importModuleV1"),undefined,ts.visitNodes(each.arguments,visit,ts.isExpression)):ts.visitEachChild(each,visit,context);return each=>ts.visitNode(each,visit)as ts.FunctionDeclaration;}]);
 const text=ts.transpileModule(ts.createPrinter().printNode(ts.EmitHint.Unspecified,moved.transformed[0]!,tree).replace("export ",""),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText;moved.dispose();return text;
};

const generator=(seed:number)=>()=>{seed|=0;seed=seed+0x6D2B79F5|0;let t=Math.imul(seed^seed>>>15,1|seed);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296;};
const PERIODS=[2,5,11,25,60,150,600],LOOK=1,INFER=12,OBSERVE=3,HOLD=1,INVENTORY=2;

type Row={kind:"file";path:string;fact:{version:number}};

export const FROZEN="/frozen";
export const world=(seed:number,registryChurn=false,idleModel=false,churnOnly?:readonly string[],snapshot=false,fastest=false)=>{
 const pick=generator(seed),churn=generator(seed*7919+1),owners=3+Math.floor(pick()*8),period=fastest?2:PERIODS[Math.floor(pick()*PERIODS.length)]!;
 const names=Array.from({length:owners},(_,index)=>"owner-"+index),files=[...names.flatMap(name=>[name+"/manifest",name+"/src"]),"tooling/shared.ts","elsewhere/unrelated.ts",...idleModel?["workspace/root.json"]:[]];
 const tree=new Map<string,number>(files.map(file=>[file,1])),changes:string[]=[],records=new Map<string,Row[]>(),store=new Map<string,string>();
 let frozen:Map<string,number>|undefined=snapshot?new Map(tree):undefined;const seen=(path:string)=>(frozen??tree).get(path);
 let clock=0,nextChange=period,churning=true;
 const advance=(milliseconds:number)=>{clock+=milliseconds;while(churning&&nextChange<=clock){const file=(churnOnly??files)[Math.floor(churn()*(churnOnly??files).length)]!;tree.set(file,tree.get(file)!+1);changes.push(file);nextChange+=period;}};
 const lines:string[]=[],stack:Map<string,Row>[]=[],inferred:Record<string,number>={},observed:Record<string,number>={},counts={discovered:0};
 for(const name of names){inferred[name]=0;observed[name]=0;}
 const record=(path:string):Row=>{const row:Row={kind:"file",path,fact:{version:seen(path)??0}};for(const each of stack)each.set(path,row);return row;};
 const observation={sourceAnalysisCountersV1:()=>({}),shareObservationRowsV1:(rows:unknown[])=>rows,
  observedFs:{readFileSync:(path:string|URL)=>{record(typeof path==="string"?path:path.pathname);return"";}},
  captureObservedSourceInputsV1:async(body:()=>Promise<unknown>,_failure?:unknown,authority=true)=>{const mine=new Map<string,Row>(),parent=stack.at(-1);stack.push(mine);try{const value=await body();return{value,observations:[...mine.values()],authorityObservations:authority?[]:[]};}finally{stack.pop();if(parent)for(const[path,row]of mine)parent.set(path,row);}},
  settleObservedComputationV1:async(body:()=>Promise<unknown>)=>body(),
  staleSourceFactsErrorV1:(rows:readonly Row[])=>Object.assign(new Error("stale "+rows.map(row=>row.path).join(",")),{code:"BUILD_AUTHORITY_CHANGED"}),
  retainObservedRowsV1:(rows:readonly Row[])=>{for(const row of rows)for(const each of stack)each.set(row.path,row);},
 };
 const roots={workspace:[] as string[],project:[] as string[]};let lateRows=0;const registry={version:1,owners:names.map(name=>({name}))},admitted=()=>({owners:names,files:[],targets:{},catalogProviders:[],inputs:{}});
 const producer={discoverOwnerOrderedV1,
  readBuildOwnerRegistrySourceV1:(root:string)=>(roots.project.push(root),JSON.stringify(registryChurn&&counts.discovered>0?{...registry,owners:[...registry.owners,{name:"late-"+(++lateRows)}]}:registry)),libraryBootstrap:Promise.resolve(),prepareSourceAnalysesV1:()=>{},
  mergeOwnerAdmissionFactsV1:(base:unknown)=>base,commandResourcesOfV1:()=>({resources:{},generated:{},closures:{}}),prepareOwnerRowsV1:async()=>undefined,EMPTY_OWNER_INPUT_EFFECTS_V1:{requested:false,names:[],carets:[],projects:[],entries:[]},discoverBuildOwnerAdmissionFactsV1:async(owner:{name:string},_targets:unknown,_registry:unknown,context:{workspaceRoot:string})=>{roots.project.push(context.workspaceRoot);advance(OBSERVE);observed[owner.name]!++;observation.observedFs.readFileSync(owner.name+"/manifest");observation.observedFs.readFileSync("tooling/shared.ts");return{project:{name:owner.name,targets:{}},files:[],dependencies:[]};},
 };
 const hold=async(rows:readonly Row[],_invocation?:unknown,onStale?:(row:Row)=>void)=>{advance(HOLD);const stale=rows.filter(row=>(seen(row.path)??0)!==row.fact.version);for(const row of stale)onStale?.(row);return stale.length===0;};
 const bindings={...inertLoadPortsV1(),distinctObservationRowsV1,decodeAuthorityObservationsV1,encodeAuthorityObservationsV1,sourceAuthoritySchema:authoritySchema,sliceReportSchema,
  importMetaV1:{url:"file:///owned/graph.ts"},graphSelfUrlsV1:()=>[],physicalSourceOriginV1:(url:string)=>new URL(url),observationV1:observation,
  importModuleV1:async(specifier:string)=>specifier==="../📥️inference/🟨️.mjs"?producer:specifier==="../📥️inference/🗄️workspace-store/🟨️.mjs"?{useWorkspaceAnalysisStoreV1:()=>undefined}:{},
  requireIssuedResourceControlInvocationV1:()=>{},checkResourceLeaseControl:()=>{},checkScriptInvocation:()=>{},
  process:{env:{},stderr:{write:(text:string)=>{lines.push(text);return true;}}},performance,JSON,Buffer,URL,join:posix.join,dirname:posix.dirname,
  buildGraphPathV1:(root:string)=>{roots.workspace.push(root);return "/owned/cache/canonical.json";},graphDeclarationV1:()=>({properties:{authority:{const:"authority.json"}}}),
  createRequire:()=>(()=>observation),readBuildOwnerRegistryV1:(value:unknown)=>value,buildGraphScopeKeyV1:()=>"scope",ownerRegistryDigestV1:()=>"registry",askOwnerRegistryV1:(root:string)=>{roots.project.push(root);return "registry";},
  ownerRegistryInvalidationV1:{kind:"invalidated",reason:"owner-registry"},isOwnerRegistryInvalidationV1:(value:unknown)=>value===undefined?false:(value as{kind?:string})?.kind==="invalidated",
  buildGraphErrorCodeV1:(error:unknown)=>(error as{code?:string})?.code,
  readForgottenPathsV1:()=>({paths:new Map(),listings:new Map()}),rowsForgottenV1:()=>false,forgetPersistedPathsV1:async()=>true,readAdmissionMemoV1:async()=>undefined,writeAdmissionMemoV1:async()=>{},
  buildGraphProducerAuthorityV1:()=>true,loadedGraphModuleAuthorityV1:{implementation:"same",publication:"same"},loadedGraphAdmissionFormatV1:"same",selectedAdmissionFactsV1:{entries:()=>[],suffixes:()=>[],seed:()=>{}},packAdmissionMemoV1:(value:unknown)=>value,sharedPackedRowStoreV1:()=>undefined,ownersOfAdmissionMemoV1:()=>[],
  closeBuildOwnerAdmissionV1:async(_selection:unknown,_registry:unknown,inspect:(owner:{name:string},targets:string[],inputs:string[])=>Promise<unknown>)=>{for(const name of names)await inspect({name},[],[]);return admitted();},
  buildGraphMembershipV1:async(root:string)=>{roots.project.push(root);advance(INVENTORY);return registryChurn&&counts.discovered>0?"membership-moved":"membership";},buildGraphMembersV1:(list:string[])=>list,workspaceBuildFilesV1:async(root:string)=>{roots.project.push(root);return [];},inventoryDirectoriesV1:new WeakMap(),
  readFile:async(path:string)=>{const text=store.get(path);if(text===undefined)throw Object.assign(Error("absent"),{code:"ENOENT"});return text;},
  openOwnerVouchV1:async()=>undefined,vouchedOwnerV1:(_vouch:unknown,_owner:string,probe:(rows:readonly unknown[],clean:undefined)=>Promise<boolean>)=>({hold:(rows:readonly unknown[])=>probe(rows,undefined),outcome:()=>undefined}),createStringSharingV1,askOwnerHalvesV1,ownerQuestionSuffixV1,ownerFactsMemoV1:new Map(),memoryReleaseV1:{between:()=>undefined,settled:()=>undefined},createPassReuseV1:()=>({memo:undefined,carried:{recycles:0,round:0,passes:0,owners:0,heapMegabytes:0},references:(paths:readonly string[])=>idleModel?[...records.values()].filter(rows=>rows.some(row=>paths.includes(row.path))).length:1,boundary:()=>{}}),discoverBuildGraphV1:async()=>{
   counts.discovered++;if(idleModel)observation.observedFs.readFileSync("workspace/root.json");
   for(const name of names){
    advance(LOOK);const held=records.get(name);
    if(held!==undefined&&held.every(row=>(seen(row.path)??0)===row.fact.version)){observation.retainObservedRowsV1(held);continue;}
    inferred[name]!++;records.set(name,[record(name+"/src")]);advance(INFER);
   }
   return{version:1,projects:Object.fromEntries(names.map(name=>[name,{root:name,version:records.get(name)![0]!.fact.version}])),dependencies:[],admission:{selection:{kind:"tasks",tasks:[{project:"owner-0",target:"build"}]}}};
  },
  buildGraphSourceFactsHoldV1:hold,
  mkdir:async()=>{},writeFile:async(path:string,text:string)=>{store.set(path,text);},rename:async(from:string,to:string)=>{store.set(to,store.get(from)!);store.delete(from);},rm:async(path:string)=>{store.delete(path);},
  createHash:()=>({update:()=>({digest:()=>"digest"})}),randomUUID:()=>"nonce",sealVerdictV1,reportSealV1,sliceReadStepV1:(_id:string,run:()=>unknown)=>run(),
  graphSnapshotPolicyV1:{maximumSnapshotBytes:1<<30},portableInputs:async(root:string,value:unknown)=>{roots.workspace.push(root);return value;},readBuildGraphV1:(value:unknown)=>value,
  GRAPH_LIMITS_V1:limits.definitions.Limits.const,observeOwnerFactsMemoizedV1:undefined as unknown,evictOwnerFactsReferencingV1:(_scope:string,_paths:readonly string[]):number=>0,forgetOwnerFactsReferencingV1:(_scope:string,_paths:readonly string[]):string[]=>[],graphInventoryTextV1,graphRetryTextV1,graphSettleTextV1,graphDirtyTextV1,graphVolatileTextV1,membershipChangePathsV1,followedPathsV1,untoleratedFollowedPathsV1,settleInventoryRoundsV1,followBoundV1,createPlanPinV1,planPinDeferredTextV1,PLAN_PIN_ROOTS_V1:planPinRootsV1("/planner/build/graph",2),awaitPlannerQuietV1:async()=>{},idleChangeV1,idleChangeTextV1,ownerWithheldTextV1,
 };
 const owned=new Map();bindings.observeOwnerFactsMemoizedV1=Function("ownerFactsMemoV1","GRAPH_LIMITS_V1","observeOwnerWithRetryV1","ownerFactsPagesV1",extract("rememberOwnerFactsV1")+";"+extract("forgetOwnerFactV1")+";"+extract("observeOwnerFactsMemoizedV1")+";return observeOwnerFactsMemoizedV1;")(owned,limits.definitions.Limits.const,observeOwnerWithRetryV1,pagesV1);const forget=Function("ownerFactsMemoV1","loadedGraphAdmissionFormatV1","ownerFactsPagesV1","movedRowRuleV1",extract("forgetOwnerFactV1")+";"+extract("forgetOwnerFactsReferencingV1")+";return forgetOwnerFactsReferencingV1;")(owned,"same",pagesV1,(paths:readonly string[])=>createPathRowMatcherV1(paths)) as(scope:string,paths:readonly string[])=>string[];bindings.forgetOwnerFactsReferencingV1=forget;bindings.evictOwnerFactsReferencingV1=(scope:string,paths:readonly string[])=>forget(scope,paths).length;
 const run=async(roundBudget?:{used:number})=>{const execute=Function(...Object.keys(bindings),extract("createGraphInventoryAwaitReportV1")+";"+extract("loadBuildGraphAttemptV1")+";return loadBuildGraphAttemptV1;")(...Object.values(bindings));return execute("/owned",{control:{signal:new AbortController().signal}},{},{selection:{kind:"tasks",tasks:[{project:"owner-0",target:"build"}]},roundBudget,...snapshot?{sourceRoot:FROZEN}:{}},registry,"scope");};
 const receipt=()=>{const packed:{observations:Parameters<typeof decodeAuthorityObservationsV1>[0];seal:unknown}=JSON.parse(store.get("/owned/cache/selected/scope.authority.json")!);return {...packed,observations:decodeAuthorityObservationsV1(packed.observations,authoritySchema.definitions.ObservationKind.enum) as Row[],seal:packed.seal as ReturnType<typeof sealVerdictV1>};};
 return{roots,run,lateRows:()=>lateRows,tree,names,counts,inferred,observed,changes,lines,receipt,quiesce:()=>{churning=false;},retake:(edit:(cut:Map<string,number>)=>void)=>{frozen=new Map(frozen??tree);edit(frozen);},frozen:()=>frozen,owners,period,records,clock:()=>clock};
};

