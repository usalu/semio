/** 🔬️ H151 slice driver: reads a bounded set of owners through the production owner loop (`discoverBuildProjectsV1`, the options of `discoverBuildGraphPartV1`) on the checkout of the machine it runs on, samples memory, snapshots the heap and prints one summary. */
import{cloneNodeModulesV1}from"../../../../../../🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/🧰️scripts/clone-node-modules/🟦️.ts";
import{existsSync,readFileSync,mkdirSync,readdirSync,lstatSync,readlinkSync,unlinkSync,symlinkSync}from"node:fs";
import{spawnSync}from"node:child_process";
import{homedir}from"node:os";
import{dirname,join}from"node:path";
import{cpus,totalmem,hostname}from"node:os";

export type SliceParamsV1={owners:number;offset:number;width:number;seconds:number;snapshots:readonly number[];label:string;staged?:string};

const rootOf=()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;};
const B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";
const mb=(bytes:number)=>Math.round(bytes/1048576);
const heapOf=()=>{try{const jsc=process.getBuiltinModule?.("bun:jsc") as {heapSize?:()=>number}|undefined;return jsc?.heapSize?.()??0;}catch{return 0;}};

export async function runSliceV1(params:SliceParamsV1):Promise<void>{
 const code=rootOf(),started=performance.now(),say=(text:string)=>process.stdout.write("[DEBUG] H151 "+text+"\n");
 process.env.SEMIO_GRAPH_COMPONENT_EDGES="1";process.env.SEMIO_GRAPH_TAKE="off";delete process.env.SEMIO_FLEET_STORE_ROOT;
 const root=join(homedir(),".l","h"+params.label),cloneStarted=performance.now();mkdirSync(root,{recursive:true});
 const excludes=[".git",".cache",".nx",".tmp*",".test-scratch",".venv",".pytest_cache","node_modules","target*",".🧬semio/🦑️repo/🎫️tickets",".claude",".codex","🗑️generated","📤️dist*"].flatMap(pattern=>["--exclude",pattern]);
 const copy=spawnSync("rsync",["-a","--max-size=3m",...excludes,code+"/",root+"/"],{encoding:"utf8",maxBuffer:1<<26});say("v5 clone "+root+" status "+copy.status+" "+Math.round(performance.now()-cloneStarted)+" ms "+String(copy.stderr).slice(0,300));
 const relinked=cloneNodeModulesV1(code,root);
 process.env.SEMIO_WORKSPACE_ROOT=root;
 const load=(path:string)=>import(join(root,path));
 const[routing,admission,workspace,observation,inference,scripts,rowLogs,prefetch,heap,slice]=await Promise.all([
  load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),load(B+"🕸️graph/🚪️admission/🟦️.ts"),load(B+"🕸️graph/📁️workspace/🟦️.ts"),load(B+"👁️observation/🟨️.mjs"),
  load(params.staged??(B+"🕸️graph/📥️inference/🟨️.mjs")),load(B+"🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs"),load(B+"🕸️graph/🕰️generations/🗃️row-log/🟨️.mjs"),load(B+"🕸️graph/🤝️prefetch/🟦️.ts"),
  load(B+"🧠️memory/🧽️settle/🔭️heap-profile/🟨️.mjs"),load(B+"🧠️memory/📋️slice-report/🟨️.mjs")]);
 await inference.libraryBootstrap;
 const registry=admission.readBuildOwnerRegistryV1(JSON.parse(readFileSync(join(root,"📋️build-owners.json"),"utf8")));
 const cargo=registry.owners.filter((owner:{root:string})=>existsSync(join(root,owner.root,"Cargo.toml"))).sort((a:{name:string},b:{name:string})=>a.name<b.name?-1:1);
 const stride=Math.max(1,Math.floor(cargo.length/params.owners)),chosen=Array.from({length:params.owners},(_,at)=>cargo[(at*stride+params.offset)%cargo.length]);
 const roots=new Set<string>(chosen.map((owner:{root:string})=>owner.root));
 say(JSON.stringify({label:params.label,host:hostname(),cores:cpus().length,totalMB:mb(totalmem()),registry:registry.owners.length,cargo:cargo.length,chosen:roots.size,width:params.width,seconds:params.seconds}));
 const series:{t:number;done:number;running:number;heapMB:number;rssMB:number;externalMB:number}[]=[];let done=0,running=0,peak=0;const stop=new AbortController(),deadline=setTimeout(()=>stop.abort(Error("slice deadline")),params.seconds*1000);
 const sample=()=>{const usage=process.memoryUsage(),heapMB=mb(heapOf()||usage.heapUsed+usage.external);peak=Math.max(peak,heapMB);series.push({t:Math.round((performance.now()-started)/1000),done,running,heapMB,rssMB:mb(usage.rss),externalMB:mb(usage.external)});};
 const timer=setInterval(sample,10000);
 const profiles:unknown[]=[],wanted=[...params.snapshots],snapshot=(reason:string)=>{const at=performance.now(),summary=heap.profileHeapV1({directory:join(root,".cache","h151-heap"),managedMegabytes:mb(heapOf()),minimum:0,step:1e9,limit:1,budget:1e9,state:heap.createHeapProfileStateV1(),name:()=>"h151-"+params.label+"-"+reason+".json"});say("snapshot "+reason+" "+Math.round(performance.now()-at)+" ms "+(summary===undefined?"none":""));if(summary!==undefined)profiles.push({reason,done,summary});};
 mkdirSync(join(root,".cache","h151-heap"),{recursive:true});
 const caller=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts"),bootstrap=await caller.createBuildBootstrapCapabilitiesV1(root,["show","projects"],{...process.env,SEMIO_WORKSPACE_ROOT:root,SEMIO_BUILD_TOOL:"nx"}),entries=await load(B+"📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts"),start=process.cwd();process.chdir(root);
 await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"h151-slice",maximumElapsedMilliseconds:(params.seconds+600)*1000},bootstrap,Date.now()),async(invocation:any)=>entries.withRepositoryCompilerRuntimeEntriesV1(root,invocation,routing.createIssuedResourceControlV1(invocation,"h151:runtime",0),async()=>{
  const phaseControl=routing.createIssuedResourceControlV1(invocation,"graph:h151-slice",0);
  const files=workspace.buildGraphMembersV1(await workspace.workspaceBuildFilesV1(root,invocation));say("files "+files.length+" at "+Math.round((performance.now()-started)/1000)+" s");
  const rowLog=rowLogs.createRowLogV1({path:join(root,".cache","h151-heap","rl-"+params.label+"-"+process.pid)}),nodeRows:Record<string,unknown>={},derivedFacts=new Map<string,unknown>();
  const options={analyzeLockfile:true,catalogProviders:registry.catalogProviders.map(({ownerRoot,sourcePath}:{ownerRoot:string;sourcePath:string})=>({ownerRoot,sourcePath})),snapshot:true,ownerRoots:roots,projectConcurrency:params.width,rowLog,
   onOwnerRunning:(list:readonly unknown[])=>{running=list.length;},
   onOwnerObservations:(name:string,rows:any,derived?:any[])=>{nodeRows[name]=Array.isArray(rows)?rowLog.append(rows):rows;for(const fact of derived??[])derivedFacts.set(fact.row.path+"\0"+fact.row.fact,{row:fact.row,support:Array.isArray(fact.support)?rowLog.append(fact.support):fact.support});done++;if(done%25===0)sample();if(wanted.length&&done>=wanted[0]!){snapshot("owners"+wanted.shift());}if(done>=params.owners)stop.abort(Error("slice complete"));}};
  const context={workspaceRoot:root,invocation,phaseControl,registry,setupShare:prefetch.setupShareV1(invocation),ownerSignal:stop.signal};
  let failure:unknown;
  try{await scripts.withClosurePassV1(()=>observation.captureObservedSourceInputsV1(async()=>inference.discoverBuildProjectsV1(files.filter((file:string)=>file.endsWith("📋️project.json")||file.endsWith("Cargo.toml")||file.endsWith(".patch")||/(^|\/)(bun\.lock|package-lock\.json|yarn\.lock|pnpm-lock\.yaml)$/u.test(file)),options,context),undefined,false,rowLog));}
  catch(error){failure=error;}
  sample();
  if(wanted.length===0||failure!==undefined)say("end "+String((failure as Error|undefined)?.stack??"ok").slice(0,3500));
  say("collections "+JSON.stringify(slice.collectSliceCollectionsV1?.()??null).slice(0,6000));
 }));process.chdir(start);
 clearTimeout(deadline);clearInterval(timer);
 const seconds=(performance.now()-started)/1000,last=series[series.length-1];
 say("result "+JSON.stringify({label:params.label,done,seconds:Math.round(seconds),ownersPerMinute:Math.round(done/(seconds/60)*10)/10,peakHeapMB:peak,series}));
 for(const profile of profiles)say("profile "+JSON.stringify(profile).slice(0,40000));
 void last;
}
