import{test,expect}from"bun:test";
import{createRequire}from"node:module";
import{mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import{withBuildTestInvocationV1}from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/📥️invocation/🟦️.ts";
import{declareLibraryBuildTestEnvelopeV1}from"../../../../../../🧪️testing/🪪️native-birth/🟦️.ts";
import*as issued from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import*as leases from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{javascriptDependencySourceOwnerWalksV1,readJavascriptDependencySourceOwnerExecutionV1}from"../../🟦️.ts";
import corpus from"./shared-read.json";

declareLibraryBuildTestEnvelopeV1(corpus.birth);

const semver=createRequire(import.meta.url)("semver")as{satisfies:(version:string,range:string)=>boolean};
const link=(target:string,path:string)=>symlinkSync(target,path,process.platform==="win32"?"junction":"dir");
const put=(path:string,value:unknown)=>{mkdirSync(path,{recursive:true});writeFileSync(join(path,"package.json"),JSON.stringify(value));};
const artifacts=()=>{const root=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!root)throw Error("Original shared read test artifact root required");return root;};
const sleep=(milliseconds:number)=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds));
type Result=Awaited<ReturnType<typeof readJavascriptDependencySourceOwnerExecutionV1>>;
const summary=(result:Result)=>result.relations.flatMap(relation=>relation.edges.map(edge=>({source:relation.source,memberScope:relation.memberScope,name:edge.name,range:edge.range,version:edge.provider?.version??null}))).sort((a,b)=>JSON.stringify(a).localeCompare(JSON.stringify(b)));
const identity=(result:Result)=>JSON.stringify([result.sha256,result.scopes,result.relations]);

const build=()=>{
 const root=mkdtempSync(join(artifacts(),"sr-")),workspace=join(root,"s"),cache=join(root,"n"),ga=join(cache,"j","a".repeat(20)),gb=join(cache,"j","b".repeat(20));
 for(const[folder,name,range]of[[workspace,"scope-a",null],[join(workspace,"b"),"scope-b",null],[join(workspace,"p"),"member-a","^1.0.0"],[join(workspace,"b/q"),"member-b","^2.0.0"]]as const)put(folder,{name,version:"1.0.0",...(range?{dependencies:{dep:range}}:{})});
 put(join(ga,"node_modules/dep"),{name:"dep",version:"1.2.3"});put(join(gb,"node_modules/dep"),{name:"dep",version:"2.4.0"});
 put(join(ga,"w/0"),{name:"member-a",version:"1.0.0",dependencies:{dep:"^1.0.0"}});put(join(gb,"w/0"),{name:"member-b",version:"1.0.0",dependencies:{dep:"^2.0.0"}});
 for(const stage of[ga,gb])mkdirSync(join(stage,"w/0/node_modules"));
 for(const stage of[ga,gb])link(join(stage,"node_modules/dep"),join(stage,"w/0/node_modules/dep"));
 for(const[folder,target]of[[workspace,join(ga,"node_modules")],[join(workspace,"p"),join(ga,"w/0/node_modules")],[join(workspace,"b"),join(gb,"node_modules")],[join(workspace,"b/q"),join(gb,"w/0/node_modules")]]as const)link(target,join(folder,"node_modules"));
 return{root,workspace,cache,manifest:join(ga,"node_modules/dep")};
};
const ask=(fixture:ReturnType<typeof build>,original:Parameters<Parameters<typeof withBuildTestInvocationV1>[0]>[0],control:ReturnType<typeof issued.createIssuedResourceControlV1>,requested:readonly string[])=>{
 const context=Object.freeze({root:fixture.cache,invocation:original,control,check:()=>leases.checkResourceLeaseControl(control),recheck:async()=>{leases.checkResourceLeaseControl(control);}}),input={version:1,requested,owners:{version:1,scopes:[{manifest:"package.json",packages:["p"]},{manifest:"b/package.json",packages:["b/q"]}]},generations:[{scope:".",generation:"a".repeat(64)},{scope:"b",generation:"b".repeat(64)}]};
 return readJavascriptDependencySourceOwnerExecutionV1(fixture.workspace,context as never,control,input);
};
const expectedFor=(requested:readonly string[])=>[...new Set(requested.flatMap(scope=>(corpus.closure as Record<string,string[]>)[scope]!))].flatMap(scope=>(corpus.expected as Record<string,unknown[]>)[scope]!).sort((a,b)=>JSON.stringify(a).localeCompare(JSON.stringify(b)));
const fresh=(fixture:ReturnType<typeof build>,requested:readonly string[])=>withBuildTestInvocationV1(original=>ask(fixture,original,issued.createIssuedResourceControlV1(original,"dependencies:shared-read-oracle",0),requested));

test("one shared provider walk answers every reader with the exact result of a walk of its own",async()=>{
 const fixture=build();
 try{
  await sleep(corpus.settleMilliseconds);
  const oracle=new Map<string,Result>();
  for(const requested of[["."],["b"],[".","b"]])oracle.set(JSON.stringify(requested),await fresh(fixture,requested));
  for(const[key,result]of oracle){const requested=JSON.parse(key)as string[];expect(summary(result),key).toEqual(expectedFor(requested));for(const row of summary(result))expect(semver.satisfies(row.version!,row.range)).toBe(true);}
  for(const row of corpus.cases)await withBuildTestInvocationV1(async original=>{
   const control=issued.createIssuedResourceControlV1(original,"dependencies:shared-read:"+row.name,0),before=javascriptDependencySourceOwnerWalksV1();
   for(const requested of row.requests){const result=await ask(fixture,original,control,requested),expected=oracle.get(JSON.stringify(requested))!;expect(identity(result),row.name+" "+requested).toBe(identity(expected));expect(summary(result)).toEqual(expectedFor(requested));const held=new Set(result.observations.map(entry=>entry.path.replaceAll("\\","/")));for(const entry of expected.observations)expect(held.has(entry.path.replaceAll("\\","/"))).toBe(true);}
   expect(javascriptDependencySourceOwnerWalksV1()-before,row.name).toBe(row.walks);
  });
 }finally{rmSync(fixture.root,{recursive:true,force:true});}
},120000);

test("a changed provider forces one new walk and the new answer",async()=>{
 const fixture=build();
 try{
  await sleep(corpus.settleMilliseconds);
  await withBuildTestInvocationV1(async original=>{
   const control=issued.createIssuedResourceControlV1(original,"dependencies:shared-read:mutation",0),requested=[corpus.mutation.scope];
   await ask(fixture,original,control,requested);const before=javascriptDependencySourceOwnerWalksV1();
   writeFileSync(join(fixture.manifest,"package.json"),JSON.stringify({name:"dep",version:corpus.mutation.version}));
   const result=await ask(fixture,original,control,requested);
   expect(javascriptDependencySourceOwnerWalksV1()-before).toBe(corpus.mutation.walksAfter);
   expect(summary(result).map(row=>row.version)).toEqual([corpus.mutation.version]);expect(semver.satisfies(corpus.mutation.version,"^1.0.0")).toBe(true);
  });
 }finally{rmSync(fixture.root,{recursive:true,force:true});}
},120000);
