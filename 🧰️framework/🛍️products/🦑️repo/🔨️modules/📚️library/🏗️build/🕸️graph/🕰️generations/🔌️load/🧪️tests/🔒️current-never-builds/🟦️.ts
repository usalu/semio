/** 🔒️ Contract: a question about every project under the graph policy `current` is answered from the sealed generation of the whole workspace with its age stated, and never starts, queues for or joins a build; without a sealed generation it refuses with a typed bilingual text that names how far the whole read of this machine is. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import queryCases from "./🧾️query-cases.json";
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import ts from "typescript";
import {writeJsonStreamV1} from "../../../🌊️json-stream/🟨️.mjs";
import {boundGenerationPinV1} from "../../../../📍️pin/🟦️.ts";
import {buildInvocationGraphSelectionV1,readBuildOwnerRegistryV1} from "../../../../🚪️admission/🟦️.ts";
import {selectLiteralBuildProjectsV1} from "../../../../../🧭️selection/📥️options/🟦️.ts";
import {canonicalJsonV1,createGenerationStoreV1,createNodeFilePortV1,GENERATION_POLICY_V1} from "../../../🟨️.mjs";
import {extractGraphPolicyV1,generationAgeSecondsV1,generationAgeTextV1,loadGenerationGraphV1,renderGenerationMessageV1,renderWholeReadProgressV1} from "../../🟨️.mjs";
import {applyOps,createMockHost,ringFiles,seed} from "../../../🧪️tests/🏃️world/🟦️.ts";
import {reportBoundaryErrorV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📣️progress/🟦️.ts";

const here=dirname(fileURLToPath(import.meta.url)),oracle=join(here,"../../../🧪️tests/🐍️.py"),python=Bun.which("python3")??Bun.which("python");
const scratch=()=>mkdtempSync(join(realpathSync(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"graph-current-never-builds-")),clean=(dir:string)=>rmSync(dir,{recursive:true,force:true});
const normalized=(value:unknown)=>JSON.parse(canonicalJsonV1(value));
const shape=(graph:any)=>normalized({projects:graph.projects,dependencies:graph.dependencies,externalNodes:graph.externalNodes,unavailable:graph.unavailable??[]});
const pythonGraph=(dir:string)=>JSON.parse(Bun.spawnSync([python!,"-I",oracle,"graph",dir]).stdout.toString());

test("without a sealed generation the policy current refuses with the typed text, builds nothing and names the progress of the whole read",async()=>{
 for(const language of ["en","de"] as const){
  const dir=scratch();
  try{
   await seed(dir,ringFiles(6));
   const mock=createMockHost(dir,{language}),host=mock.host as Record<string,unknown>;
   host.wholeReadProgress=async()=>renderWholeReadProgressV1({phase:"owners",done:89,total:4785,heldSeconds:1200},language);
   const failure=await loadGenerationGraphV1(mock.host,{policy:"current"}).then(()=>undefined,error=>error as Error&{code?:string});
   expect(failure?.code).toBe("GENERATION_NONE_SEALED");
   expect(failure!.message).toContain(language==="en"?"89 of 4785":"89 von 4785");
   expect(failure!.message).toContain(language==="en"?"never starts":"startet nie");
   expect(failure!.message).toContain("repo show project");
   expect(failure!.message).toContain("--graph-policy fresh");
   expect(mock.events).toEqual(["shared"]);
   expect(mock.log).toEqual([]);
  }finally{clean(dir);}
 }
});

test("the refusal is a typed refusal: the CLI boundary renders it as itself in both languages, with exit status 1 and without the internal-error text",async()=>{
 for(const language of ["en","de"] as const){
  const dir=scratch();
  try{
   await seed(dir,ringFiles(6));
   const mock=createMockHost(dir,{language});
   const failure=await loadGenerationGraphV1(mock.host,{policy:"current"}).then(()=>undefined,error=>error as Error);
   const lines:string[]=[];let status=-1;
   reportBoundaryErrorV1(failure,{environment:{SEMIO_LANGUAGE:language},osLanguages:()=>[],write:line=>lines.push(line),setExitCode:code=>{status=code;}});
   expect(lines).toEqual([failure!.message]);expect(status).toBe(1);expect(lines.join("\n")).not.toMatch(/Internal error|Interner Fehler/u);
  }finally{clean(dir);}
 }
});

test("a sealed generation answers under the policy current without inference or custody, states its age, and equals the Python model",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(6));
  const built=createMockHost(dir);
  await loadGenerationGraphV1(built.host);
  await applyOps(dir,[{op:"write",path:"pkg/p2/src/index.ts",content:'import "@syn/p4";\nexport const v=2;\n'}]);
  for(const language of ["en","de"] as const){
   const mock=createMockHost(dir,{language}),before=mock.log.length;
   const{graph}=await loadGenerationGraphV1(mock.host,{policy:"current"});
   expect(mock.events).toEqual(["shared"]);
   expect(mock.log.length).toBe(before);
   const age=mock.said.find(row=>row.key==="sealedAge");
   expect(age).toBeDefined();
   expect(age!.text).toMatch(language==="en"?/6 projects\), \d+ s old/u:/6 Projekte\), \d+ s alt/u);
   expect(Object.keys((graph as any).projects).sort()).toEqual(Object.keys(pythonGraph(dir).projects).sort());
  }
 }finally{clean(dir);}
});

test("a closure read under the policy current keeps its way: no whole-workspace refusal and no age line",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(6));
  await loadGenerationGraphV1(createMockHost(dir).host);
  const mock=createMockHost(dir);
  const{graph}=await loadGenerationGraphV1(mock.host,{policy:"current",closure:["p1"]});
  expect(Object.keys((graph as any).projects)).toContain("p1");
  expect(mock.said.some(row=>row.key==="sealedAge")).toBe(false);
 }finally{clean(dir);}
});

test("a current project keeps the admitted manifest while the next generation is published",async()=>{
 const dir=scratch(),fixture=queryCases.replacement,root=join(dir,".gen"),file=join(root,GENERATION_POLICY_V1.pointer),disk=createNodeFilePortV1();
 try{
  await seed(dir,ringFiles(6));
  const first=pythonGraph(dir).projects[fixture.project];
  await loadGenerationGraphV1(createMockHost(dir).host);
  const old=(await disk.read(file))!;
  await applyOps(dir,[{op:"write",path:fixture.path,content:fixture.body}]);
  const next=pythonGraph(dir).projects[fixture.project];
  await loadGenerationGraphV1(createMockHost(dir).host);
  const published=(await disk.read(file))!;
  expect(old).not.toEqual(published);
  expect(first).not.toEqual(next);
  await disk.write(file,old);

  const reader=createMockHost(dir),storeOptions=reader.host.storeOptions;
  let pointerReads=0,manifestReads=0;
  Object.assign(reader.host,{storeOptions:(store:Parameters<typeof storeOptions>[0])=>({...storeOptions(store),fs:{...disk,async read(path:string){
   const held=await disk.read(path);
   if(path===file&&++pointerReads===1)await disk.write(file,published);
   if(dirname(path)===join(root,GENERATION_POLICY_V1.manifests))manifestReads++;
   return held;
  }}})});
  const select={policy:"current" as const,closure:[fixture.project],sealedOnly:true,project:async(graph:any)=>graph.projects[fixture.project]};
  const result=await loadGenerationGraphV1(reader.host,select);
  expect({pointerReads,manifestReads}).toEqual({pointerReads:fixture.pointerReads,manifestReads:fixture.manifestReads});
  expect(result.graph).toEqual(first);
  expect(await disk.read(file)).toEqual(published);
  expect((await loadGenerationGraphV1(createMockHost(dir).host,select)).graph).toEqual(next);
  expect(reader.events).toEqual(["shared"]);
  expect(reader.log).toEqual([]);
 }finally{clean(dir);}
});

test("a single-project question under the policy current without a sealed generation refuses at once with a message that names the project, not every project, and builds nothing",async()=>{
 for(const language of ["en","de"] as const){
  const dir=scratch();
  try{
   await seed(dir,ringFiles(6));
   const mock=createMockHost(dir,{language});
   const failure=await loadGenerationGraphV1(mock.host,{policy:"current",closure:["p1"],sealedOnly:true}).then(()=>undefined,error=>error as Error&{code?:string});
   expect(failure?.code).toBe("GENERATION_NONE_SEALED");
   expect(failure!.message).toContain("p1");
   expect(failure!.message).toContain("--graph-policy fresh");
   expect(failure!.message).not.toContain(language==="en"?"every project":"alle Projekte");
   expect(mock.events).toEqual(["shared"]);
   expect(mock.log).toEqual([]);
  }finally{clean(dir);}
 }
});

test("explicit current queries use normal sealed readers without task preparation",async()=>{
 const dir=scratch(),name="@semio-tech/framework-os-dev",files=ringFiles(6),manifest="pkg/p2/project.json";
 try{
  files[manifest]=JSON.stringify({...JSON.parse(files[manifest]!),name});
  await seed(dir,files);
  const runtime=new URL("../../../../../⌨️command/⚙️runtime/🟦️.ts",import.meta.url),source=await Bun.file(runtime).text(),tree=ts.createSourceFile(runtime.pathname,source,ts.ScriptTarget.Latest,true);
  const queryRoot=new URL("../../../../../⌨️command/🔎️graph-query/",import.meta.url),querySources=await Promise.all(["🟦️.ts","🧷️pinned/📥️query/🟦️.ts","🎯️owners/🟦️.ts","🎨️result/🟦️.ts"].map(async path=>{const file=new URL(path,queryRoot);return ts.createSourceFile(file.pathname,await Bun.file(file).text(),ts.ScriptTarget.Latest,true);}));
  const names=["runOwnedBuildInLeasesV1","runBuildGraphQueryV1","writeCurrentWholeBuildGraphV1","runPinnedBuildGraphQueryV1","requireSelectedGraphQueryOwnersV1","renderAdmittedBuildGraphQueryV1","describeWithheldV1","writeGraphQueryResultV1","writeProjectDocumentV1"],functions=names.map(name=>[tree,...querySources].flatMap(file=>[...file.statements]).find(node=>ts.isFunctionDeclaration(node)&&node.name?.text===name));
  const program=ts.transpileModule(functions.map(node=>node?.getText().replace(/^export\s+/u,"")??"").join("\n"),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText.replace(/\bimport\(/gu,"load(").replaceAll("import.meta.dirname","''").replace(/\bexport \{\};\s*$/u,"");
  const projectArgs=["show","project",name,"--graph-policy=current","--json"],invocation={control:{signal:new AbortController().signal}},phase=invocation.control,packets:string[]=[],preGraph:string[]=[],graphReaders:string[]=[];
  const refuse=()=>{throw Error("Current graph query attempted writer admission");};
  type GraphOptions=Parameters<typeof loadGenerationGraphV1>[1];
  async function query(mock:ReturnType<typeof createMockHost>,args:readonly string[]=projectArgs,environment:Readonly<Record<string,string|undefined>>={},pinned=false,observe?:(graph:GraphOptions,reuse:boolean)=>unknown){
   const selected=extractGraphPolicyV1(args,environment);
   Object.assign(mock.host,{withBuilder:refuse,membership:refuse,settleClosure:refuse});
   if(args[1]==="project")Object.assign(mock.host,{exchange:{ahead:refuse,upload:true,publish:refuse},sealed:refuse});
   const load=async(specifier:string)=>{
    if(specifier.endsWith("/🚀️bootstrap/⌨️cli/🟦️.ts"))return {runNativeRepoRecoveryV1:async()=>false};
    if(specifier.endsWith("/🚀️bootstrap/⌨️cli/🔌️ports/🟦️.ts"))return {};
    if(specifier.endsWith("/🕸️graph/📍️pin/🟦️.ts"))return {boundGenerationPinV1:pinned?()=>({generation:1}):boundGenerationPinV1};
    if(specifier.endsWith("/📥️opening/🏪️store/🟦️.ts"))return {withRepositoryCacheStoreV1:async(_root:string,partition:string,_invocation:unknown,_control:unknown,body:(store:unknown,phase:unknown)=>unknown)=>{(partition==="graph"?graphReaders:preGraph).push("store");return body({},phase);}};
    if(specifier.endsWith("/🕸️graph/🚪️admission/🟦️.ts"))return {buildInvocationGraphSelectionV1,readBuildOwnerRegistryV1,requireBuildGraphAdmissionV1:(graph:any,selection:unknown)=>expect(graph.admission.selection).toEqual(selection)};
    if(specifier.endsWith("/📥️options/🟦️.ts"))return {selectLiteralBuildProjectsV1,buildOptionV1:()=>undefined};
    if(specifier.endsWith("/📥️inference/📍️coordinates/📖️physical/🟨️.mjs"))return {readBuildOwnerRegistrySourceV1:()=>JSON.stringify({version:1,owners:[{name,root:"pkg/p2",manifest:"pkg/p2/📋️project.json",packages:[]}],catalogProviders:[]})};
    if(specifier.endsWith("/🕸️graph/📌️retained/🟦️.ts"))return {
     withRepositoryBuildGraphPublicationV1:async(_root:string,_control:unknown,body:(value:unknown,digest:string,actual:unknown)=>Promise<unknown>)=>{
      const graph=await observe?.({policy:selected.policy,...args[0]==="show"?{lean:true}:{}},true);
      return body({...graph as object,admission:{selection:buildInvocationGraphSelectionV1(selected.args)}},"digest",phase);
     },
    };
    if(specifier.endsWith("/🕸️graph/📥️load/🟦️.ts"))return {
     projectCurrentBuildGraphV1:async(_root:string,_original:unknown,_control:unknown,body:(graph:unknown,control:unknown)=>Promise<unknown>)=>{
      const options={policy:"current" as const};
      observe?.(options,false);
      return (await loadGenerationGraphV1(mock.host,{...options,project:body})).graph;
     },
     readCurrentBuildProjectV1:async(_root:string,_original:unknown,_control:unknown,name:string)=>{
      return (await loadGenerationGraphV1(mock.host,{policy:"current",closure:[name],sealedOnly:true,project:async graph=>({record:graph.projects[name],unavailable:graph.unavailable??[]})})).graph;
     },
    };
    if(specifier.endsWith("/🕸️graph/🔎️queries/🟦️.ts"))return {
     readCurrentBuildCatalogueV1:async(_root:string,_original:unknown,_control:unknown,subject:"projects"|"targets")=>{
      const options={policy:"current" as const,lean:true as const};
      observe?.(options,false);
      return (await loadGenerationGraphV1(mock.host,{...options,catalogue:async listing=>({
       names:(subject==="projects"?listing.projects.map(row=>row.name):[...new Set(listing.projects.flatMap(row=>row.targets))]).sort(),
       unavailable:listing.unavailable,
      })})).graph;
     },
    };
    if(specifier.endsWith("/🕸️graph/🟦️.ts"))return {loadBuildGraphV1:async(_root:string,_original:unknown,_control:unknown,options:{selection:unknown;graph:GraphOptions;reuse:boolean})=>{
     if(JSON.stringify(options.selection)!=='{"kind":"all"}')throw Error("Current graph query requested selected graph facts");
     return observe?observe(options.graph,options.reuse):(await loadGenerationGraphV1(mock.host,options.graph)).graph;
    }};
    if(["📡️worker","👓️reader"].some(name=>specifier.endsWith("/🔍️projection/"+name+"/🟦️.ts")))return {streamNativeBuildGraphV1:async()=>false,nativeBuildGraphAssemblyV1:async()=>undefined,nativeCatalogueNamesV1:async()=>undefined};
    if(specifier.endsWith("/🧭️selection/🟦️.ts"))return {buildOptionV1:()=>undefined,repositoryTaskPlanOnlyV1:()=>false};
    if(specifier.endsWith("/🌊️json-stream/🟨️.mjs"))return {writeJsonStreamV1};
    throw Error("Unexpected current query import "+specifier);
   };
   const ports={load,process:{env:environment},profilePhaseV1:(_name:string,fn:()=>unknown)=>fn(),profileMarkV1:()=>{},markBuildCapacityPhaseV1:async()=>{},ensureTaskDependenciesV1:async()=>{preGraph.push("dependencies");},maintainTaskStoresV1:async()=>{preGraph.push("maintenance");},withRepositoryCommandEnvironmentV1:(_root:string,_args:unknown,_original:unknown,_phase:unknown,body:(context:unknown)=>unknown)=>body({selected:{graphPolicy:selected.explicit?selected.policy:undefined},resolved:{args:selected.args},invocation}),machineOutputV1:{write:(text:string,callback?:(error?:Error)=>void)=>{packets.push(text);callback?.();}}};
   const run=new Function(...Object.keys(ports),program+";return runOwnedBuildInLeasesV1")(...Object.values(ports));
   await run(dir,args,invocation,phase);
  }
  const empty=createMockHost(dir);
  await expect(query(empty)).rejects.toMatchObject({code:"GENERATION_NONE_SEALED"});
  expect(empty.events).toEqual(["shared"]);expect(empty.holdsLog).toEqual([]);expect(empty.log).toEqual([]);expect(packets).toEqual([]);
  const producer=createMockHost(dir),discover=producer.host.discoverPart,targets=Object.fromEntries(queryCases.targets.map(name=>[name,{}]));
  producer.host.discoverPart=async(...args)=>{
   const part=await discover(...args);
   return {...part,owners:part.owners.map(owner=>owner.node?{...owner,node:{...(owner.node as object),targets}}:owner)};
  };
  await loadGenerationGraphV1(producer.host);
  const originalProject=pythonGraph(dir).projects[name],expected={...originalProject,targets},pointer=join(dir,".gen","current.json"),before=await Bun.file(pointer).text();
  await applyOps(dir,[{op:"write",path:"pkg/p2/src/index.ts",content:'import "@syn/p4";\nexport const changed=2;\n'}]);
  expect(pythonGraph(dir).projects[name]).not.toEqual(originalProject);
  const current=createMockHost(dir);
  await query(current);
  expect(JSON.parse(packets.join(""))).toEqual(expected);
  expect(current.events).toEqual(["shared"]);expect(current.holdsLog).toEqual([]);expect(current.log).toEqual([]);
  const broken=createMockHost(dir),key="a".repeat(64);
  broken.host.expand=async()=>{throw Object.assign(Error("ENOENT: lstat 'build-input-closures/"+key+".json'"),{code:"ENOENT"});};
  await expect(query(broken)).rejects.toMatchObject({code:"closure-missing",missingClosure:key});
  expect(broken.events).toEqual(["shared"]);expect(broken.holdsLog).toEqual([]);expect(broken.log).toEqual([]);
  expect(await Bun.file(pointer).text()).toBe(before);expect(preGraph).toEqual([]);

  using oracle=new Database(":memory:");
  const route=oracle.query(`SELECT
   $current AND NOT $pinned AND NOT $reuse AND ($command='show' OR NOT $verify) AS direct,
   $command='show' AS lean`);
  const expectedGraph=pythonGraph(dir);
  const guardedGraph={...expectedGraph,projects:Object.fromEntries(Object.entries(expectedGraph.projects).map(([name,project])=>[name,{...(project as object),targets}]))};
  for(const row of queryCases.cases){
   const {args,environment,pinned}=row,current=(args.find(arg=>arg.startsWith("--graph-policy="))?.split("=")[1]??environment.SEMIO_BUILD_GRAPH_POLICY??"current")==="current";
   const read=route.get({$current:+current,$pinned:+pinned,$reuse:+(environment.SEMIO_BUILD_REUSE_GRAPH==="true"),$command:args[0]!, $verify:+(environment.SEMIO_BUILD_GRAPH_VERIFY==="1")}) as {direct:number;lean:number};
   packets.length=0;preGraph.length=0;graphReaders.length=0;
   const checked=createMockHost(dir);
   await query(checked,args,environment,pinned,(graph,reuse)=>{
    expect(graph?.sealedOnly,row.name).toBeUndefined();
    expect(graph?.closure,row.name).toBeUndefined();
    expect(Boolean(graph?.lean),row.name).toBe(Boolean(read.lean));
    expect(reuse,row.name).toBe(environment.SEMIO_BUILD_REUSE_GRAPH==="true");
    if(read.direct){
     expect(graph?.policy,row.name).toBe("current");
     return loadGenerationGraphV1(checked.host,graph).then(value=>value.graph);
    }
    return guardedGraph;
   });
   expect(preGraph,row.name).toEqual(read.direct?[]:["dependencies","store","maintenance"]);
   expect(graphReaders,row.name).toEqual(environment.SEMIO_BUILD_REUSE_GRAPH==="true"?["store"]:[]);
   const output=JSON.parse(packets.join(""));
   if(args[1]==="projects")expect(output,row.name).toEqual(Object.keys(expectedGraph.projects).sort());
   else if(args[1]==="targets")expect(output,row.name).toEqual(queryCases.targets);
   else expect(Object.keys(output.projects).sort(),row.name).toEqual(Object.keys(expectedGraph.projects).sort());

   if(read.direct){
    const noSeal=scratch();
    try{
     await seed(noSeal,ringFiles(3));
     const emptyWhole=createMockHost(noSeal);
     Object.assign(emptyWhole.host,{wholeReadProgress:async()=>"Current whole-read progress from the runtime fixture."});
     preGraph.length=0;
     await expect(query(emptyWhole,args,environment,pinned)).rejects.toMatchObject({code:"GENERATION_NONE_SEALED",message:expect.stringContaining("Current whole-read progress from the runtime fixture.")});
     expect(preGraph,row.name).toEqual([]);
     expect(emptyWhole.events,row.name).toEqual(["shared"]);
    }finally{clean(noSeal);}
   }
  }
 }finally{clean(dir);}
});

test("whole-current head check authenticates once and releases its reader before funded assembly",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(6));
  const empty=createMockHost(dir);
  const refuse=()=>{throw Error("Whole graph assembly capacity requested without a seal");};
  await expect(loadGenerationGraphV1(empty.host,{policy:"current",headOnly:true})).rejects.toMatchObject({code:"GENERATION_NONE_SEALED"});
  await loadGenerationGraphV1(createMockHost(dir).host);
  const sealed=createMockHost(dir),expand=sealed.host.expand,options=sealed.host.storeOptions,files=createNodeFilePortV1();
  let admitted=false,manifests=0;
  Object.assign(sealed.host,{exchange:{upload:true,publish:refuse},storeOptions:(store:Parameters<typeof options>[0])=>({...options(store),fs:{...files,async read(path:string){
   if(path.replaceAll("\\","/").includes("/"+GENERATION_POLICY_V1.manifests+"/")&&path.endsWith(".json"))manifests++;
   return files.read(path);
  }}})});
  sealed.host.expand=async projects=>{expect(admitted).toBe(true);return expand(projects);};
  expect(await loadGenerationGraphV1(sealed.host,{policy:"current",headOnly:true})).toEqual({graph:true});
  expect(manifests).toBe(1);
  expect(sealed.events).toEqual(["shared"]);
  admitted=true;
  const result=await loadGenerationGraphV1(sealed.host,{policy:"current",async project(graph){expect(admitted).toBe(true);return Object.keys(graph.projects).length;}});
  expect(result.graph).toBe(6);
  expect(manifests).toBe(2);
  expect(sealed.events).toEqual(["shared","shared"]);
 }finally{clean(dir);}
});

test("a whole current assembly with a missing closure neither joins inference nor modifies the sealed generation",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(6));
  await loadGenerationGraphV1(createMockHost(dir).host);
  const mock=createMockHost(dir),pointer=join(dir,".gen","current.json"),before=await Bun.file(pointer).text(),key="a".repeat(64),effects:string[]=[];
  mock.host.expand=async()=>{throw Object.assign(Error("ENOENT: lstat 'build-input-closures/"+key+".json'"),{code:"ENOENT"});};
  Object.assign(mock.host,{fleetRead:async()=>{effects.push("fleet");throw Error("unexpected fleet inference");},settleClosure:async()=>{effects.push("settle");return"re-derived";}});
  const failure=await loadGenerationGraphV1(mock.host,{policy:"current"}).catch(error=>error);
  expect({code:failure.code,key:failure.missingClosure}).toEqual({code:"closure-missing",key});
  expect(mock.events).toEqual(["shared"]);expect(effects).toEqual([]);expect(mock.log).toEqual([]);
  expect(await Bun.file(pointer).text()).toBe(before);
 }finally{clean(dir);}
});

test("ages are worded in days, hours and minutes and the progress of the whole read in both languages",()=>{
 expect(generationAgeTextV1(0)).toBe("0 s");
 expect(generationAgeTextV1(59)).toBe("59 s");
 expect(generationAgeTextV1(60)).toBe("1 min");
 expect(generationAgeTextV1(3600)).toBe("1 h 0 min");
 expect(generationAgeTextV1(86400+3600*4+60*12+7)).toBe("1 d 4 h 12 min");
 expect(generationAgeTextV1(86400)).toBe("1 d 0 h 0 min");
 expect(renderWholeReadProgressV1(null,"en")).toBe("No whole read is running on this machine.");
 expect(renderWholeReadProgressV1(null,"de")).toBe("Auf dieser Maschine läuft kein ganzes Lesen.");
 expect(renderWholeReadProgressV1({phase:"owners",done:3,total:9,heldSeconds:125},"en")).toBe("The whole read of this machine is at owners, 3 of 9, running for 2 min.");
 expect(renderWholeReadProgressV1({phase:"owners",done:3,total:9,heldSeconds:125},"de")).toBe("Das ganze Lesen dieser Maschine steht bei owners, 3 von 9, seit 2 min.");
 expect(renderGenerationMessageV1("fleetHolds",{},"en")).toContain("fleet cache");
 expect(renderGenerationMessageV1("fleetHolds",{},"de")).toContain("Flotten-Cache");
});

test("the retained current manifest age requires exactly one file metadata read",async()=>{
 const root=scratch(),digest="a".repeat(64),path=join(root,GENERATION_POLICY_V1.manifests,digest+".json"),seen:string[]=[];
 try{
  const file={modifiedAt:async(path:string)=>{seen.push(path);return 123500;},list:async()=>{throw Error("Current generation age listed other manifests");}};
  expect(await generationAgeSecondsV1(file,root,digest,130000)).toBe(7);
  expect(seen).toEqual([path]);
  expect(await generationAgeSecondsV1(file,root,"../unissued",130000)).toBeUndefined();
  expect(seen).toEqual([path]);
  expect(await generationAgeSecondsV1({...file,modifiedAt:async()=>undefined},root,digest,130000)).toBeUndefined();
 }finally{clean(root);}
});

test("the sealed catalogue witness retains the original bytes and refuses corrupt content",async()=>{
 const dir=scratch();
 try{
  await seed(dir,ringFiles(6));
  const setup=createMockHost(dir);
  await loadGenerationGraphV1(setup.host);
  const root=join(dir,".gen"),port=createNodeFilePortV1(),store=createGenerationStoreV1({...setup.host.storeOptions({root}),fs:port});
  const current=(await store.read())!;
  const manifest=current.manifest!;
  const catalogue=await store.catalog(current);
  const witness=catalogue.sealed!;
  expect(witness.document).toBe(Buffer.from((await port.read(join(root,GENERATION_POLICY_V1.manifests,current.pointer.manifest!+".json")))! ).toString("utf8"));
  expect(witness.sha256).toBe(current.pointer.manifest!);
  expect(witness.identity).toBe(manifest.identity);
  expect(witness.generation).toBe(manifest.generation);
  expect(catalogue.projects.map(row=>row.name).sort()).toEqual(Object.keys(pythonGraph(dir).projects).sort());
  expect(catalogue.unavailable).toEqual(pythonGraph(dir).unavailable??[]);
  for(const [language,notice,implementationFiles] of [["en","current",[]],["de","stale",["pkg/p2/src/index.ts"]]] as const){
   const reader=createMockHost(dir,{language,implementationFiles:[...implementationFiles]});
   const result=await loadGenerationGraphV1(reader.host,{policy:"current",lean:true,catalogue:async listing=>listing.sealed});
   expect(result.graph).toEqual(witness);
   expect(reader.said.map(row=>row.key)).toEqual([notice,"sealedAge"]);
   expect(reader.events).toEqual(["shared"]);
   expect(reader.log).toEqual([]);
  }
  const {catalogueUnavailable:_,...older}=manifest;
  const legacy=await store.catalog({...current,manifest:older});
  expect(legacy.sealed).toBeUndefined();
  expect(legacy.projects).toEqual(catalogue.projects);
  expect(legacy.unavailable).toEqual(catalogue.unavailable);
  const global=join(root,GENERATION_POLICY_V1.fragments,manifest.global+".json.br");
  await port.write(global,Buffer.from("corrupt"));
  await expect(store.catalog(current)).rejects.toMatchObject({code:"GENERATION_INCOMPLETE"});
  await expect(store.catalog({...current,manifest:older})).rejects.toMatchObject({code:"GENERATION_INCOMPLETE"});
 }finally{clean(dir);}
});

test("a whole current assembly with several missing closures names every leaf once and the repair in both languages as a typed refusal, and builds, settles and changes nothing",async()=>{
 for(const language of ["en","de"] as const){
  const dir=scratch();
  try{
   await seed(dir,ringFiles(6));
   await loadGenerationGraphV1(createMockHost(dir).host);
   const mock=createMockHost(dir,{language}),pointer=join(dir,".gen","current.json"),before=await Bun.file(pointer).text(),effects:string[]=[];
   const rows=["p1","p2","p3"].map((name,at)=>({namespace:"build-input-closures",key:(at+1).toString(16).padStart(64,"0"),projects:[name]}));
   mock.host.expand=async()=>{throw Object.assign(Error("closure-missing:"+rows[0]!.key+" build-input-closures leaf is not on this machine"),{code:"closure-missing",missingClosure:rows[0]!.key,missingNamespace:rows[0]!.namespace,missingProjects:rows[0]!.projects,missingClosures:rows});};
   Object.assign(mock.host,{fleetRead:async()=>{effects.push("fleet");},settleClosure:async()=>{effects.push("settle");return"re-derived";},refetchClosure:async()=>{effects.push("refetch");return false;}});
   const failure=await loadGenerationGraphV1(mock.host,{policy:"current"}).catch(error=>error);
   expect(failure.code).toBe("closure-missing");expect(failure.missingClosures).toEqual(rows);
   expect(failure.texts.en).toContain("names 3 build input closure leaves");expect(failure.texts.de).toContain("nennt 3 Quellabschluss-Blätter");
   for(const text of [failure.texts.en,failure.texts.de]){expect(text).toContain("repo graph --graph-policy fresh");expect(text).toContain(rows[0]!.key.slice(0,12));}
   const lines:string[]=[];let status=-1;
   reportBoundaryErrorV1(failure,{environment:{SEMIO_LANGUAGE:language},osLanguages:()=>[],write:line=>lines.push(line),setExitCode:code=>{status=code;}});
   expect(lines).toEqual([failure.texts[language]]);expect(status).toBe(1);expect(lines.join("\n")).not.toMatch(/Internal error|Interner Fehler/u);
   expect(mock.events).toEqual(["shared"]);expect(effects).toEqual([]);expect(mock.log).toEqual([]);
   expect(await Bun.file(pointer).text()).toBe(before);
  }finally{clean(dir);}
 }
});
